#[derive(Copy, Clone, PartialEq, Eq)]
#[repr(u32)]
pub enum ThreadState {
	Alive = crate::sys::JVMTI_THREAD_STATE_ALIVE as u32,
	Terminated = crate::sys::JVMTI_THREAD_STATE_TERMINATED as u32,
	Runnable = crate::sys::JVMTI_THREAD_STATE_RUNNABLE as u32,
	BlockedOnMonitorEnter = crate::sys::JVMTI_THREAD_STATE_BLOCKED_ON_MONITOR_ENTER as u32,
	Waiting = crate::sys::JVMTI_THREAD_STATE_WAITING as u32,
	WaitingIndefinitely = crate::sys::JVMTI_THREAD_STATE_WAITING_INDEFINITELY as u32,
	WaitingWithTimeout = crate::sys::JVMTI_THREAD_STATE_WAITING_WITH_TIMEOUT as u32,
	Sleeping = crate::sys::JVMTI_THREAD_STATE_SLEEPING as u32,
	InObjectWait = crate::sys::JVMTI_THREAD_STATE_IN_OBJECT_WAIT as u32,
	Parked = crate::sys::JVMTI_THREAD_STATE_PARKED as u32,
	Suspended = crate::sys::JVMTI_THREAD_STATE_SUSPENDED as u32,
	Interrupted = crate::sys::JVMTI_THREAD_STATE_INTERRUPTED as u32,
	InNative = crate::sys::JVMTI_THREAD_STATE_IN_NATIVE as u32,
	Vendor1 = crate::sys::JVMTI_THREAD_STATE_VENDOR_1 as u32,
	Vendor2 = crate::sys::JVMTI_THREAD_STATE_VENDOR_2 as u32,
	Vendor3 = crate::sys::JVMTI_THREAD_STATE_VENDOR_3 as u32,
}

#[derive(Copy, Clone, PartialEq, Eq)]
#[repr(transparent)]
pub struct ThreadStateSet(u32);

impl ThreadStateSet {
	pub const RUNNABLE: Self = Self(crate::sys::JVMTI_JAVA_LANG_THREAD_STATE_RUNNABLE as u32);
	pub const BLOCKED: Self = Self(crate::sys::JVMTI_JAVA_LANG_THREAD_STATE_BLOCKED as u32);
	pub const WAITING: Self = Self(crate::sys::JVMTI_JAVA_LANG_THREAD_STATE_WAITING as u32);
	pub const TIMED_WAITING: Self =
		Self(crate::sys::JVMTI_JAVA_LANG_THREAD_STATE_TIMED_WAITING as u32);

	pub const fn new(bits: u32) -> Self {
		Self(bits & crate::sys::JVMTI_JAVA_LANG_THREAD_STATE_MASK as u32)
	}

	pub const fn bits(self) -> u32 {
		self.0
	}

	/// Whether the set contains the given `state`
	pub const fn contains(self, state: ThreadState) -> bool {
		self.0 & state as u32 != 0
	}
}
