use super::references::JObjectExt;
use crate::classes;
use crate::native::jvm::strings::LATIN1;
use crate::objects::reference::Reference;
use crate::thread::JavaThread;
use crate::thread::exceptions::{Throws, throw};

use core::ffi::c_char;
use std::alloc::Layout;
use std::borrow::Cow;
use std::{ptr, slice};

use ::jni::sys::{JNIEnv, jboolean, jbyte, jchar, jsize, jstring};
use common::unicode;
use libc::strlen;

#[unsafe(no_mangle)]
pub unsafe extern "system" fn NewString(
	env: *mut JNIEnv,
	unicode: *const jchar,
	len: jsize,
) -> jstring {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	// SAFETY: Have the trust that the caller gave us a valid buffer
	let value = unsafe { slice::from_raw_parts(unicode, len as usize) };

	thread
		.jni_refs()
		.allocate(Reference::class(classes::java::lang::String::new(value)))
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetStringLength(env: *mut JNIEnv, str: jstring) -> jsize {
	let Some(str) = (unsafe { str.to_reference() }) else {
		panic!("GetStringLength called on null object");
	};

	classes::java::lang::String::length(str.extract_class()) as jsize
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetStringChars(
	env: *mut JNIEnv,
	str: jstring,
	isCopy: *mut jboolean,
) -> *const jchar {
	unimplemented!("jni::GetStringChars")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ReleaseStringChars(
	env: *mut JNIEnv,
	str: jstring,
	chars: *const jchar,
) {
	unimplemented!("jni::ReleaseStringChars");
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn NewStringUTF(env: *mut JNIEnv, utf: *const c_char) -> jstring {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	if utf.is_null() {
		return ptr::null_mut();
	}

	// SAFETY: It's entirely up to the caller to pass in a valid string
	let len = unsafe { strlen(utf) };

	// SAFETY: c_char is always 8 bits
	let utf = unsafe { slice::from_raw_parts(utf.cast::<u8>(), len) };

	let Ok(utf_8) = unicode::decode(utf) else {
		// I guess this is the best we can do?
		return ptr::null_mut();
	};

	let new_string = classes::java::lang::String::new(utf_8);
	thread.jni_refs().allocate(Reference::class(new_string))
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetStringUTFLength(env: *mut JNIEnv, str: jstring) -> jsize {
	let Some(str) = (unsafe { str.to_reference() }) else {
		panic!("GetStringUTFLength called on null object");
	};

	let string = classes::java::lang::String::extract(str.extract_class());
	string.len() as jsize
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetStringUTFChars(
	env: *mut JNIEnv,
	str: jstring,
	isCopy: *mut jboolean,
) -> *const c_char {
	let Some(str) = (unsafe { str.to_reference() }) else {
		panic!("GetStringUTFChars called on null object");
	};

	if !isCopy.is_null() {
		unsafe { *isCopy = true };
	}

	let str_instance = str.extract_class();
	let coder = classes::java::lang::String::coder(str_instance);

	// TODO: Optimization opportunity, when/if `encode` takes a `&[u8]` rather than a &str
	//       we can avoid the allocation here and work directly on the string's `value`.
	let mut value = classes::java::lang::String::extract(str_instance);
	match unicode::encode(&value) {
		Cow::Borrowed(_) => {
			value.push('\0');
			let ptr = Box::into_raw(value.into_boxed_str());
			ptr.cast::<c_char>()
		},
		Cow::Owned(mut new_str) => {
			new_str.push(0);
			let ptr = Box::into_raw(new_str.into_boxed_slice());
			ptr.cast::<c_char>()
		},
	}
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ReleaseStringUTFChars(
	env: *mut JNIEnv,
	str: jstring,
	chars: *const c_char,
) {
	if chars.is_null() {
		return;
	}

	let mut len = 0;
	while unsafe { *chars.add(len) } != 0 {
		len += 1;
	}

	// For the terminator
	len += 1;

	unsafe {
		std::alloc::dealloc(
			chars.cast::<u8>().cast_mut(),
			Layout::array::<c_char>(len).unwrap(),
		);
	}
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetStringRegion(
	env: *mut JNIEnv,
	str: jstring,
	start: jsize,
	len: jsize,
	buf: *mut jchar,
) {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let Some(str) = (unsafe { str.to_reference() }) else {
		panic!("GetStringRegion called on null object");
	};

	if len == 0 {
		// Nothing to copy
		return;
	}

	let str_instance = str.extract_class();
	let coder = classes::java::lang::String::coder(str_instance);
	let value = classes::java::lang::String::value(str_instance);
	let str_length_in_chars = classes::java::lang::String::length(str_instance);

	if start < 0 || len < 0 || start > str_length_in_chars as jsize - len {
		throw!(thread, StringIndexOutOfBoundsException);
	}

	if coder == LATIN1 {
		for (index, b) in value
			.as_bytes()
			.iter()
			.copied()
			.take(len as usize)
			.enumerate()
		{
			// SAFETY: Assuming the caller passed in a valid buffer >= value.len()
			unsafe { buf.add(index).write(jchar::from(b)) };
		}
		return;
	}

	// Need to cast to a `jbyte` slice
	let buf_byte_len = (len as usize)
		.checked_mul(size_of::<jchar>())
		.expect("GetStringRegion overflow");
	let buf = unsafe { slice::from_raw_parts_mut(buf.cast::<jbyte>(), buf_byte_len) };

	value
		.write_region::<jbyte>(start, buf)
		.expect("preconditions already checked")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetStringUTFRegion(
	env: *mut JNIEnv,
	str: jstring,
	start: jsize,
	len: jsize,
	buf: *mut c_char,
) {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let Some(str) = (unsafe { str.to_reference() }) else {
		panic!("GetStringUTFRegion called on null object");
	};
	if len == 0 {
		// This method null terminates regardless
		unsafe {
			*buf = 0;
		}
		return;
	}

	if start < 0 || len < 0 {
		throw!(thread, StringIndexOutOfBoundsException);
	}

	match classes::java::lang::String::slice(
		str.extract_class(),
		start as usize,
		Some(len as usize),
	) {
		Throws::Ok(value) => {
			let mut i = 0;
			for (index, b) in unicode::encode(&value).iter().enumerate() {
				// SAFETY: Assuming the caller passed in a valid buffer >= value.len()
				unsafe { buf.add(index).write(*b as c_char) };
				i = index;
			}

			// null terminated
			unsafe { buf.add(i + 1).write(0) };
		},
		Throws::Exception(e) => {
			e.throw(thread);
			return;
		},
	}
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetStringCritical(
	env: *mut JNIEnv,
	string: jstring,
	isCopy: *mut jboolean,
) -> *const jchar {
	unimplemented!("jni::GetStringCritical")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ReleaseStringCritical(
	env: *mut JNIEnv,
	string: jstring,
	cstring: *const jchar,
) {
	unimplemented!("jni::ReleaseStringCritical");
}
