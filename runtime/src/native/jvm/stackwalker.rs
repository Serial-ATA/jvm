use crate::native::jni::JniEnvExt;
use crate::native::jni::references::JObjectExt;
use crate::objects::instance::array::{Array, ObjectArrayInstanceRef};
use crate::objects::reference::Reference;
use crate::symbols::sym;
use crate::thread::exceptions::{Throws, handle_exception, throw, throw_with_ret};
use crate::thread::frame::stack::VisibleStackFrame;
use crate::{classes, globals, java_call};

use std::iter::Peekable;
use std::mem::DropGuard;
use std::ops::BitAnd;

use ::jni::env::JniEnv;
use ::jni::objects::{JObject, JObjectArray};
use ::jni::sys::{jint, jlong};
use instructions::Operand;
use native_macros::jni_call;

type StackFramesIter<'a> = Peekable<Box<dyn Iterator<Item = VisibleStackFrame<'a>> + 'a>>;

#[derive(Copy, Clone)]
struct Mode(jint);

impl Mode {
	const CLASS_INFO_ONLY: Self = Self(0x2);
	const SHOW_HIDDEN_FRAMES: Self = Self(0x20);
	const FILL_LIVE_STACK_FRAMES: Self = Self(0x100);

	const ALL: jint =
		Self::CLASS_INFO_ONLY.0 | Self::SHOW_HIDDEN_FRAMES.0 | Self::FILL_LIVE_STACK_FRAMES.0;
}

impl BitAnd for Mode {
	type Output = jint;

	fn bitand(self, rhs: Self) -> Self::Output {
		self.0 & rhs.0
	}
}

impl TryFrom<jint> for Mode {
	type Error = ();

	fn try_from(value: jint) -> Result<Self, Self::Error> {
		if !Self::ALL & value != 0 {
			return Err(());
		}

		Ok(Self(value))
	}
}

#[jni_call]
pub extern "C" fn JVM_ExpandStackFrameInfo(env: JniEnv, obj: JObject) {
	let thread = unsafe { env.thread() };

	let Some(stack_frame_info) = (unsafe { obj.to_reference() }) else {
		throw!(thread, NullPointerException);
	};

	let method = classes::java::lang::StackFrameInfo::method(stack_frame_info);

	let name = classes::java::lang::StackFrameInfo::name(stack_frame_info);
	if name.is_null() {
		let name_str = classes::java::lang::String::new(method.name);
		classes::java::lang::StackFrameInfo::set_name(stack_frame_info, Reference::class(name_str));
	}

	let ty = classes::java::lang::StackFrameInfo::r#type(stack_frame_info);
	if ty.is_null() {
		let ty_str = classes::java::lang::String::new(method.descriptor_sym());
		classes::java::lang::StackFrameInfo::set_type(stack_frame_info, Reference::class(ty_str));
	}
}

#[jni_call]
pub extern "C" fn JVM_CallStackWalk(
	env: JniEnv,
	stack_stream: JObject,
	mode: jint,
	skip_frames: jint,
	cont_scope: JObject,
	cont: JObject,
	buffer_size: jint,
	start_index: jint,
	frames: JObjectArray,
) -> JObject {
	let thread = unsafe { env.thread() };

	let (stack_stream, mode, frames) = handle_exception!(
		JObject::null(),
		thread,
		validate_stack_walk_args(stack_stream, mode, buffer_size, frames)
	);

	let _cont_scope = unsafe { cont_scope.to_reference_maybe_null() };
	let cont = unsafe { cont.to_reference_maybe_null() };

	if !cont.is_null() {
		throw_with_ret!(
			JObject::null(),
			thread,
			UnsupportedOperationException,
			"Continuation isn't support"
		);
	}

	let stack_walker = globals::classes::java_lang_StackWalker();
	let abstract_stack_walker =
		globals::classes::java_lang_StackStreamFactory_AbstractStackWalker();

	let do_stack_walk = abstract_stack_walker
		.resolve_method(sym!(doStackWalk), sym!(doStackWalkSignature))
		.expect("should resolve");

	let stack_frames_iter: Box<dyn Iterator<Item = VisibleStackFrame<'_>> + '_> = Box::new(
		thread
			.frame_stack()
			.iter()
			.rev()
			.filter(move |f| {
				// Drop any stackwalker frames
				f.method().class() != stack_walker && f.method().class() != abstract_stack_walker
			})
			.skip(skip_frames as usize),
	);
	let stack_frames_iter = Box::leak(Box::new(stack_frames_iter.peekable()));

	let mut stack_frames = DropGuard::new(stack_frames_iter, |stack_frames_iter| {
		let _ = unsafe { Box::from_raw(stack_frames_iter) };
	});

	let total_frames = handle_exception!(
		JObject::null(),
		thread,
		init_frames(&mut **stack_frames, start_index, buffer_size, mode, frames)
	);

	let end_index = start_index + total_frames;
	let Throws::Ok(Some(ret)) = java_call!(
		thread,
		do_stack_walk,
		Operand::Reference(stack_stream),
		std::ptr::from_mut(*stack_frames) as jlong,
		skip_frames,
		total_frames,
		start_index,
		end_index
	) else {
		assert!(thread.has_pending_exception());
		return JObject::null();
	};

	thread.jni_refs().allocate_wrapped(ret.expect_reference())
}

#[jni_call]
pub extern "C" fn JVM_MoreStackWalk(
	env: JniEnv,
	stack_stream: JObject,
	mode: jint,
	anchor: jlong,
	last_batch_count: jint,
	buffer_size: jint,
	start_index: jint,
	frames: JObjectArray,
) -> jint {
	let thread = unsafe { env.thread() };

	let (_stack_stream, mode, frames) = handle_exception!(
		0,
		thread,
		validate_stack_walk_args(stack_stream, mode, buffer_size, frames)
	);

	let stack_frames_ptr = anchor as *mut StackFramesIter<'_>;
	let stack_frames = unsafe { &mut *stack_frames_ptr };

	if stack_frames.peek().is_none() {
		return 0;
	}

	if last_batch_count > 0 {
		let _ = stack_frames.next();
	}

	if stack_frames.peek().is_some() {
		return handle_exception!(
			0,
			thread,
			init_frames(stack_frames, start_index, buffer_size, mode, frames)
		);
	}

	0
}

#[jni_call]
pub extern "C" fn JVM_SetStackWalkContinuation(
	_env: JniEnv,
	_stack_stream: JObject,
	_anchor: jlong,
	_frames: JObjectArray,
	_cont: JObject,
) {
	todo!()
}

fn validate_stack_walk_args(
	stack_stream: JObject,
	mode: jint,
	buffer_size: jint,
	frames: JObjectArray,
) -> Throws<(Reference, Mode, ObjectArrayInstanceRef)> {
	let Some(stack_stream) = (unsafe { stack_stream.to_reference() }) else {
		throw!(@DEFER NullPointerException);
	};

	let Ok(mode) = Mode::try_from(mode) else {
		throw!(@DEFER IllegalArgumentException);
	};

	if mode & Mode::FILL_LIVE_STACK_FRAMES != 0 {
		// TODO
		throw!(@DEFER UnsupportedOperationException);
	}

	let Some(frames) = (unsafe { frames.to_reference() }) else {
		throw!(@DEFER NullPointerException);
	};

	let frames = frames.extract_object_array();
	if (frames.len() as jint) < buffer_size {
		throw!(@DEFER
			IllegalArgumentException,
			"not enough space in buffer"
		);
	}

	Throws::Ok((stack_stream, mode, frames))
}

fn init_frames<'a>(
	stack_frames: impl Iterator<Item = VisibleStackFrame<'a>>,
	start_index: jint,
	buffer_size: jint,
	mode: Mode,
	frames: ObjectArrayInstanceRef,
) -> Throws<jint> {
	let mut relative_index = 0;
	let mut end_index = start_index;
	for frame in stack_frames {
		if frame.method().is_hidden() && mode & Mode::SHOW_HIDDEN_FRAMES == 0 {
			continue;
		}

		let stack_frame = frames.array_get(start_index + relative_index)?;
		if mode & Mode::CLASS_INFO_ONLY > 0 {
			classes::java::lang::ClassFrameInfo::init(
				stack_frame.extract_class(),
				frame.method(),
				classes::java::lang::ClassFrameInfo::FrameInfoTarget::Class,
			);
		} else {
			classes::java::lang::StackFrameInfo::init(
				stack_frame.extract_class(),
				frame.method(),
				frame.bci().unwrap_or(0) as jint,
			);
		}

		relative_index += 1;
		end_index += 1;
		if end_index >= buffer_size {
			break;
		}
	}

	Throws::Ok(end_index - start_index)
}
