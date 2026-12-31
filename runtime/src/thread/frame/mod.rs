use crate::objects::method::Method;
use crate::objects::monitor::{Monitor, MonitorMap};
use crate::objects::reference::Reference;
use crate::thread::JavaThread;
use crate::thread::exceptions::{Throws, throw};

pub mod java;
pub mod native;
pub mod stack;

enum FrameKind {
	/// A frame executing Java code
	Java(java::JavaFrame),
	/// A frame executing native code
	Native(native::NativeFrame),
}

pub struct Frame {
	thread: *const JavaThread,
	// for `synchronized` methods
	monitor: Option<&'static Monitor>,
	kind: FrameKind,
}

impl Frame {
	/// Create a new stack frame for the given `method`
	///
	/// # Exceptions
	///
	/// * If `method` is synchronized, this will throw a NPE for null receivers
	/// * See [`java::JavaFrame::new()`]
	pub fn new(thread: &'static JavaThread, method: &'static Method) -> Throws<Self> {
		let mut sync_receiver = None;
		if method.is_synchronized() {
			let receiver;

			if method.is_static() {
				receiver = Reference::mirror(method.class().mirror());
			} else {
				receiver = thread
					.stack()
					.at((method.parameter_stack_size() - 1) as isize)
					.expect_reference();
			}

			if receiver.is_null() {
				throw!(@DEFER NullPointerException);
			}

			sync_receiver = Some(receiver);
		}

		let kind;
		if method.is_native() {
			kind = FrameKind::Native(native::NativeFrame::new(method));
		} else {
			kind = FrameKind::Java(java::JavaFrame::new(thread, method)?);
		}

		let sync_monitor = sync_receiver.map(|receiver| {
			let monitor = MonitorMap::find_or_add(&receiver);
			monitor.enter(thread);
			monitor
		});

		Throws::Ok(Self {
			thread: &raw const *thread,
			monitor: sync_monitor,
			kind,
		})
	}

	/// The thread holding this frame
	pub fn thread(&self) -> &'static JavaThread {
		unsafe { &*self.thread }
	}

	pub fn as_java(&self) -> Option<&java::JavaFrame> {
		match &self.kind {
			FrameKind::Java(frame) => Some(frame),
			FrameKind::Native(_) => None,
		}
	}

	pub fn expect_java(&mut self) -> &mut java::JavaFrame {
		match &mut self.kind {
			FrameKind::Java(frame) => frame,
			FrameKind::Native(_) => unreachable!(),
		}
	}

	pub fn expect_native(&self) -> native::NativeFrame {
		match &self.kind {
			FrameKind::Java(_) => unreachable!(),
			FrameKind::Native(frame) => *frame,
		}
	}

	pub fn kind(&self) -> &FrameKind {
		&self.kind
	}

	/// Whether this frame represents a Java method
	pub fn is_java(&self) -> bool {
		matches!(self.kind, FrameKind::Java(_))
	}

	/// Whether this frame represents a native method
	pub fn is_native(&self) -> bool {
		matches!(self.kind, FrameKind::Native(_))
	}
}

impl Drop for Frame {
	fn drop(&mut self) {
		if let Some(monitor) = self.monitor {
			monitor.exit(self.thread());
		}
	}
}
