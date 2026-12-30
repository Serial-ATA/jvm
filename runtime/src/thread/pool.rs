use super::{JavaThread, JavaThreadState};
use crate::classes;
use crate::objects::reference::Reference;

use std::cell::SyncUnsafeCell;
use std::collections::LinkedList;
use std::sync::{Condvar, LazyLock, Mutex, MutexGuard};

static VM_THREAD_POOL: LazyLock<ThreadPool> = LazyLock::new(|| ThreadPool {
	list: SyncUnsafeCell::new(LinkedList::new()),
	write_mutex: Mutex::new(()),
	exit_condvar: Condvar::new(),
});

pub struct ThreadPool {
	// A list of all currently alive threads.
	//
	// This is a `LinkedList`, as reads will do a lifetime-extension, and are not guarded. We cannot
	// risk a realloc invalidating a reference.
	list: SyncUnsafeCell<LinkedList<JavaThread>>,
	write_mutex: Mutex<()>,
	// Used for `DestroyJavaVm`:
	//
	// "waits until the current thread is the only non-daemon user-level thread"
	exit_condvar: Condvar,
}

impl ThreadPool {
	/// Add a thread to the pool
	pub fn push(thread: JavaThread) -> &'static JavaThread {
		let _guard = VM_THREAD_POOL.write_mutex.lock().unwrap();

		let list = unsafe { &mut *VM_THREAD_POOL.list.get() };
		list.push_back(thread);

		list.back().unwrap()
	}

	/// Mark a thread as terminated
	pub fn terminate(thread: &'static JavaThread) {
		let _guard = VM_THREAD_POOL.write_mutex.lock().unwrap();
		classes::java::lang::Thread::terminate(thread);

		thread.set_state(JavaThreadState::Terminated);
		VM_THREAD_POOL.exit_condvar.notify_all();
	}

	/// Block until `current` is the only non-terminated, non-daemon thread remaining in the VM
	pub fn wait_for_non_daemon_threads(current: &'static JavaThread) {
		let mut guard = VM_THREAD_POOL.write_mutex.lock().unwrap();

		loop {
			let list = unsafe { &*VM_THREAD_POOL.list.get() };
			let has_other_non_daemon = list
				.iter()
				.any(|t| !std::ptr::eq(t, current) && !t.is_terminated() && !t.is_daemon());

			if !has_other_non_daemon {
				break;
			}

			guard = VM_THREAD_POOL.exit_condvar.wait(guard).unwrap();
		}
	}

	/// Whether `thread` is both in the pool and alive
	pub fn contains(thread: &'static JavaThread) -> bool {
		let _guard = VM_THREAD_POOL.write_mutex.lock().unwrap();
		let list = unsafe { &*VM_THREAD_POOL.list.get() };
		list.iter()
			.any(|t| t.env == thread.env && !t.is_terminated())
	}

	/// Get an iterator over all threads in the pool
    ///
    /// NOTE: The returned iterator will hold a lock on the pool until it is dropped
	pub fn iter() -> impl Iterator<Item = &'static JavaThread> {
		struct ThreadPoolIter {
			_guard: MutexGuard<'static, ()>,
			iter: std::collections::linked_list::Iter<'static, JavaThread>,
		}

		impl Iterator for ThreadPoolIter {
			type Item = &'static JavaThread;

			fn next(&mut self) -> Option<Self::Item> {
				self.iter.next()
			}
		}

		let _guard = VM_THREAD_POOL.write_mutex.lock().unwrap();
		let list = unsafe { &*VM_THREAD_POOL.list.get() };

		ThreadPoolIter {
			_guard,
			iter: list.iter(),
		}
	}

	/// Find the [`JavaThread`] associated with `obj`
	///
	/// This is the only safe way to relate `java.lang.Thread` objects to their internal [`JavaThread`]
	/// counterparts. However, if the associated [`JavaThread`] is *not* in this pool, this method will
	/// not be able to find it.
	pub fn find_from_obj(obj: Reference) -> Option<&'static JavaThread> {
		let eetop = classes::java::lang::Thread::eetop(obj.extract_class());
		if eetop == 0 {
			// Thread is not alive
			return None;
		}

		// SAFETY: This isn't really safe, but we have to assume that the pointer at `eetop` is a valid
		//         one that we set.
		let java_thread = unsafe { &*(eetop as *mut JavaThread) };

		let current = JavaThread::current();
		if java_thread == current {
			return Some(current);
		}

		if ThreadPool::contains(java_thread) {
			return Some(java_thread);
		}

		None
	}
}
