use crate::classes::java::lang::Thread::ThreadStatus;
use crate::objects::instance::object::Object;
use crate::thread::JavaThread;
use crate::thread::exceptions::{Throws, throw};

use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::{Condvar, LazyLock, Mutex, MutexGuard};
use std::time::Duration;

/// A map of all currently alive monitors
pub struct MonitorMap {
	// Object hashcode -> `Monitor`
	map: Mutex<HashMap<usize, &'static Monitor>>,
}

static MONITOR_MAP: LazyLock<MonitorMap> = LazyLock::new(|| MonitorMap {
	map: Mutex::new(HashMap::new()),
});

impl MonitorMap {
	/// Find a monitor for the given object
	///
	/// See also: [`MonitorMap::find_or_add()`]
	pub fn find<O: Object>(obj: &O, _thread: &'static JavaThread) -> Option<&'static Monitor> {
		let addr = obj.raw().addr();
		let map = MONITOR_MAP.map.lock().unwrap();
		map.get(&addr).copied()
	}

	/// Find a monitor for the given object or create one if it doesn't exist
	///
	/// See also: [`MonitorMap::find()`]
	pub fn find_or_add<O: Object>(obj: &O, _thread: &'static JavaThread) -> &'static Monitor {
		let addr = obj.raw().addr();
		let mut map = MONITOR_MAP.map.lock().unwrap();
		map.entry(addr)
			.or_insert_with(|| Box::leak(Box::new(Monitor::new())))
	}
}

struct MonitorState {
	/// The current owner of the monitor (if any)
	owner: Option<&'static JavaThread>,
	/// The number of time the monitor was entered by the owner
	count: usize,
}

/// An object instance monitor, used for synchronization
///
/// The rules for this are simple:
///
/// * If the monitor has an owner (thread), it is locked.
///   * Otherwise, it is unclaimed
///
/// When a thread tries to take ownership:
///
/// * Does this thread already own this monitor?
///   * Yes - Increment the count
///   * No - Is there another owner?:
///     * Yes - This thread blocks, waiting for the count to be zero
///     * No - This thread becomes the owner, and the count is 1
pub struct Monitor {
	state: Mutex<MonitorState>,
	enter_cond: Condvar,
	wait_cond: Condvar,
}

// SAFETY: The `Monitor` handles locking internally
unsafe impl Send for Monitor {}
unsafe impl Sync for Monitor {}

impl Debug for Monitor {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let count = self.state.try_lock().ok().map(|s| s.count);
		f.debug_struct("Monitor")
			.field("count", &count)
			.finish_non_exhaustive()
	}
}

impl Monitor {
	/// Create a new `Monitor`
	pub fn new() -> Monitor {
		Self {
			state: Mutex::new(MonitorState {
				owner: None,
				count: 0,
			}),
			enter_cond: Condvar::new(),
			wait_cond: Condvar::new(),
		}
	}

	/// Get the current owner of this monitor, if there is one
	pub fn owner(&self) -> Option<&'static JavaThread> {
		self.state.lock().unwrap().owner
	}

	/// Enter a monitor
	///
	/// This will block if another thread owns this monitor.
	pub fn enter(&self, thread: &'static JavaThread) {
		let mut state = self.state.lock().unwrap();

		while let Some(owner) = state.owner {
			if owner == thread {
				state.count += 1;
				return;
			}

			state = thread.with_status(ThreadStatus::BlockedOnMonitorEnter, |_| {
				while state.owner.is_some() {
					state = self.enter_cond.wait(state).unwrap();
				}

				state
			});
		}

		self.do_enter(thread, 1, &mut state);
	}

	fn do_enter(
		&self,
		thread: &'static JavaThread,
		count: usize,
		state: &mut MutexGuard<'_, MonitorState>,
	) {
		state.owner = Some(thread);
		state.count = count;
	}

	/// Exit a monitor
	///
	/// NOTE: This will do nothing if `thread` is not the owner.
	///
	/// This will decrement the count for the owner thread, dropping the lock if it is the last entry.
	pub fn exit(&self, thread: &'static JavaThread) {
		let mut state = self.state.lock().unwrap();
		if state.owner != Some(thread) {
			return;
		}

		debug_assert!(state.count > 0);
		state.count -= 1;
		if state.count == 0 {
			state.owner = None;
			self.enter_cond.notify_one();
		}
	}

	/// Notify one of the blocked threads that the `Monitor` is available
	pub fn notify(&self, thread: &'static JavaThread) -> Throws<()> {
		let state = self.state.lock().unwrap();
		self.verify_current_thread_owner(thread, &state)?;

		self.wait_cond.notify_one();
		Throws::Ok(())
	}

	/// Notify all blocked threads that the `Monitor` is available
	pub fn notify_all(&self, thread: &'static JavaThread) -> Throws<()> {
		let state = self.state.lock().unwrap();
		self.verify_current_thread_owner(thread, &state)?;

		self.wait_cond.notify_all();
		Throws::Ok(())
	}

	/// Wait `timeout` millis for the `Monitor` to become available
	pub fn wait(&self, thread: &'static JavaThread, timeout: Option<Duration>) -> Throws<()> {
		// Docs from `java.lang.Object#wait`:

		let mut state = self.state.lock().unwrap();

		// The current thread must own this object's monitor lock
		self.verify_current_thread_owner(thread, &state)?;

		// This method causes the current thread (referred to here as `T`) to place itself in the
		// wait set for this object and then to relinquish any and all synchronization claims on
		// this object.
		let original_count = state.count;
		state.owner = None;
		state.count = 0;
		self.enter_cond.notify_one();

		// Thread `T` then becomes disabled for thread scheduling purposes and lies dormant until
		// one of the following occurs:
		state = match timeout {
			// * The specified amount of real time has elapsed, more or less
			Some(timeout) => thread.with_status(ThreadStatus::InObjectWaitTimed, |_| {
				self.wait_cond.wait_timeout(state, timeout).unwrap().0
			}),
			// * Some other thread invokes the `notify` method for this object and thread `T` happens
			//   to be arbitrarily chosen as the thread to be awakened.
			// * Some other thread invokes the `notifyAll` method for this object.
			None => thread.with_status(ThreadStatus::InObjectWait, |_| {
				self.wait_cond.wait(state).unwrap()
			}),
		};

		// The thread `T` is then removed from the wait set for this object and re-enabled for thread
		// scheduling. It competes in the usual manner with other threads for the right to synchronize
		// on the object
		while state.owner.is_some() {
			state = self.enter_cond.wait(state).unwrap();
		}

		// once it has regained control of the object, all its synchronization claims on the object
		// are restored to the status quo ante - that is, to the situation as of the time that the
		// `wait` method was invoked.
		self.do_enter(thread, original_count, &mut state);

		Throws::Ok(())
	}

	fn verify_current_thread_owner(
		&self,
		thread: &'static JavaThread,
		state: &MutexGuard<'_, MonitorState>,
	) -> Throws<()> {
		if state.owner != Some(thread) {
			throw!(@DEFER IllegalMonitorStateException, "current thread is not owner");
		}

		Throws::Ok(())
	}
}
