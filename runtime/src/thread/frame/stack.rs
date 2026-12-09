use super::Frame;
use super::native::NativeFrame;
use crate::objects::method::Method;

use std::cell::UnsafeCell;
use std::fmt::Debug;

pub enum StackFrame {
	Real(Frame),
	Native(NativeFrame),
	Fake,
}

impl Debug for StackFrame {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			StackFrame::Real(frame) => write!(
				f,
				"(Real) {:?} (code len: {}, cached pc: {})",
				frame.method(),
				frame.method().code.code.len(),
				frame.stash.pc.load(std::sync::atomic::Ordering::Acquire)
			),
			StackFrame::Native(frame) => write!(f, "(Native) {:?}", frame.method()),
			StackFrame::Fake => write!(f, "Fake"),
		}
	}
}

#[derive(Copy, Clone, Debug)]
pub enum VisibleStackFrame<'a> {
	Regular(&'a Frame),
	Native(&'a NativeFrame),
}

impl VisibleStackFrame<'_> {
	pub fn method(&self) -> &'static Method {
		match self {
			VisibleStackFrame::Regular(frame) => frame.method(),
			VisibleStackFrame::Native(frame) => frame.method(),
		}
	}

	pub fn bci(&self) -> Option<isize> {
		match self {
			VisibleStackFrame::Regular(frame) => Some(frame.stashed_pc()),
			VisibleStackFrame::Native(_) => None,
		}
	}
}

impl<'a> From<&'a Frame> for VisibleStackFrame<'a> {
	fn from(frame: &'a Frame) -> Self {
		VisibleStackFrame::Regular(frame)
	}
}

impl<'a> From<&'a NativeFrame> for VisibleStackFrame<'a> {
	fn from(frame: &'a NativeFrame) -> Self {
		VisibleStackFrame::Native(frame)
	}
}

pub struct FrameStack {
	inner: UnsafeCell<Vec<StackFrame>>,
}

impl Debug for FrameStack {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.debug_list().entries(self.__inner().iter()).finish()
	}
}

impl FrameStack {
	// TODO: Actually allow custom capacity
	pub fn new() -> Self {
		FrameStack {
			inner: UnsafeCell::new(Vec::with_capacity(1024)),
		}
	}

	pub fn current(&self) -> Option<&mut Frame> {
		let current_frame = self.__inner_mut().last_mut();
		match current_frame {
			Some(StackFrame::Real(r)) => Some(r),
			_ => None,
		}
	}

	/// The total number of frames in the stack *including* fake frames
	pub fn depth(&self) -> usize {
		self.__inner().len()
	}

	pub fn is_empty(&self) -> bool {
		self.__inner().is_empty()
	}

	/// The number of frames in the stack *excluding* fake frames
	pub fn visible_depth(&self) -> usize {
		self.iter().count()
	}

	pub fn iter(&self) -> impl DoubleEndedIterator<Item = VisibleStackFrame<'_>> {
		self.__inner().iter().rev().filter_map(|frame| match frame {
			StackFrame::Real(frame) => Some(VisibleStackFrame::Regular(frame)),
			StackFrame::Native(frame) => Some(VisibleStackFrame::Native(frame)),
			StackFrame::Fake => None,
		})
	}

	pub fn get(&self, position: usize) -> Option<VisibleStackFrame<'_>> {
		match self.__inner().get(position) {
			Some(StackFrame::Real(frame)) => Some(VisibleStackFrame::from(frame)),
			Some(StackFrame::Native(frame)) => Some(VisibleStackFrame::from(frame)),
			Some(StackFrame::Fake) => self.get(position - 1), // TODO: HACK!!!
			None => None,
		}
	}

	pub fn push(&self, frame: StackFrame) {
		self.__inner_mut().push(frame);
	}

	pub fn pop(&self) -> Option<StackFrame> {
		self.__inner_mut().pop()
	}

	pub fn pop_real(&self) -> Option<Frame> {
		match self.__inner_mut().pop() {
			Some(StackFrame::Real(r)) => Some(r),
			_ => None,
		}
	}

	pub fn pop_native(&self) -> Option<NativeFrame> {
		match self.__inner_mut().pop() {
			Some(StackFrame::Native(r)) => Some(r),
			_ => None,
		}
	}

	/// Try to pop a dummy frame if one exists
	///
	/// # Panics
	///
	/// This will panic if a non-dummy frame was popped.
	pub fn pop_dummy(&self) {
		match self.__inner_mut().pop() {
			Some(StackFrame::Fake) | None => return,
			_ => panic!("Expected a dummy frame!"),
		}
	}

	pub fn clear(&self) {
		self.__inner_mut().clear();
	}

	fn __inner(&self) -> &mut Vec<StackFrame> {
		unsafe { &mut *self.inner.get() }
	}

	fn __inner_mut(&self) -> &mut Vec<StackFrame> {
		unsafe { &mut *self.inner.get() }
	}
}
