use super::references::JObjectExt;
use crate::native::jvm::strings::StringInterner;
use crate::objects::instance::class::ClassInstance;
use crate::objects::reference::Reference;
use crate::symbols::sym;
use crate::thread::JavaThread;
use crate::thread::exceptions::Throws;
use crate::{classes, java_call};

use core::ffi::c_char;
use std::slice;

use ::jni::sys::{JNI_ERR, JNI_OK, JNIEnv, jboolean, jclass, jint, jthrowable};
use common::unicode;
use instructions::Operand;
use libc::strlen;

#[unsafe(no_mangle)]
pub unsafe extern "system" fn Throw(env: *mut JNIEnv, obj: jthrowable) -> jint {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let Some(throwable) = (unsafe { obj.to_reference() }) else {
		return JNI_ERR;
	};

	if !throwable.is_instance_of(crate::globals::classes::java_lang_Throwable()) {
		return JNI_ERR;
	}

	thread.set_pending_exception(throwable);

	JNI_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ThrowNew(
	env: *mut JNIEnv,
	clazz: jclass,
	msg: *const c_char,
) -> jint {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let Some(mirror) = (unsafe { clazz.to_reference() }) else {
		return JNI_ERR;
	};

	let mut message = None;
	if !msg.is_null() {
		// SAFETY: It's entirely up to the caller to pass in a valid string
		let len = unsafe { strlen(msg) };

		// SAFETY: c_char is always 8 bits
		let utf = unsafe { slice::from_raw_parts(msg.cast::<u8>(), len) };

		if let Ok(utf_8) = unicode::decode_to_string(utf) {
			message = Some(utf_8);
		}
	}

	let throwable_class = mirror.extract_target_class();

	let exception_obj = ClassInstance::new(throwable_class);

	let constructor;
	if message.is_none() {
		constructor = throwable_class
			.resolve_method(sym!(object_initializer_name), sym!(void_method_signature));
	} else {
		constructor = throwable_class
			.resolve_method(sym!(object_initializer_name), sym!(String_void_signature));
	}

	let result = constructor.and_then(|constructor| match message {
		Some(message) => {
			let string = StringInterner::intern(message);
			java_call!(
				thread,
				constructor,
				Operand::Reference(Reference::class(exception_obj)),
				Operand::Reference(Reference::class(string))
			)
		},
		None => {
			java_call!(
				thread,
				constructor,
				Operand::Reference(Reference::class(exception_obj))
			)
		},
	});

	if let Throws::Exception(e) = result {
		e.throw(thread);
		return JNI_ERR;
	}

	thread.set_pending_exception(Reference::class(exception_obj));

	JNI_OK
}

#[unsafe(no_mangle)]
pub extern "system" fn ExceptionOccurred(env: *mut JNIEnv) -> jthrowable {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let Some(exception) = thread.pending_exception() else {
		return std::ptr::null_mut();
	};

	thread.jni_refs().allocate(exception)
}

#[unsafe(no_mangle)]
pub extern "system" fn ExceptionDescribe(env: *mut JNIEnv) {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let Some(exception) = thread.take_pending_exception() else {
		return;
	};

	eprint!("Exception in thread \"{}\" ", thread.name());

	// Just ignore any exceptions here (what could we do anyway?)
	let _ = classes::java::lang::Throwable::print_stack_trace(exception, thread);

	// Mirroring the behavior of Hotspot, which discards any exceptions thrown in printStackTrace
	let _ = thread.take_pending_exception();
}

#[unsafe(no_mangle)]
pub extern "system" fn ExceptionClear(env: *mut JNIEnv) {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	thread.discard_pending_exception();
}

#[unsafe(no_mangle)]
pub extern "system" fn FatalError(env: *mut JNIEnv, msg: *const c_char) -> ! {
	unimplemented!("jni::FatalError");
}

#[unsafe(no_mangle)]
pub extern "system" fn ExceptionCheck(env: *mut JNIEnv) -> jboolean {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	thread.has_pending_exception()
}
