use crate::thread::JavaThread;

use std::sync::OnceLock;
use std::sync::atomic::Ordering;

static CURRENT_JAVA_THREAD: OnceLock<&'static JavaThread> = OnceLock::new();

impl JavaThread {
	pub fn seal(&self) {
		self.sealed.store(true, Ordering::SeqCst);
	}

	pub fn is_sealed(&self) -> bool {
		self.sealed.load(Ordering::SeqCst)
	}

	pub fn assert_not_sealed(&self) {
		assert!(
			!self.is_sealed(),
			"Attempting to run Java code on a sealed thread!"
		);
	}

	pub fn set_shared_thread(thread: &'static Self) {
		assert!(
			CURRENT_JAVA_THREAD.set(thread).is_ok(),
			"attempting to overwrite an existing JavaThread"
		);
	}

	pub fn shared() -> &'static Self {
		CURRENT_JAVA_THREAD
			.get()
			.expect("Shared JavaThread should be available")
	}

	pub fn current() -> &'static JavaThread {
		Self::current_opt().unwrap_or_else(|| {
			let shared_thread = Self::shared();
			JavaThread::set_current_thread(shared_thread);
			shared_thread
		})
	}
}
