use super::references::{JClassExt, JObjectExt};
use crate::classpath::loader::ClassLoader;
use crate::objects::class::Class;
use crate::objects::reference::Reference;
use crate::symbols::Symbol;
use crate::thread::JavaThread;
use crate::thread::exceptions::{Throws, throw_with_ret};

use core::ffi::{CStr, c_char};

use ::jni::sys::{JNIEnv, jboolean, jbyte, jclass, jobject, jsize};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DefineClass(
	env: *mut JNIEnv,
	name: *const c_char,
	loader: jobject,
	buf: *const jbyte,
	len: jsize,
) -> jclass {
	unimplemented!("jni::DefineClass")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn FindClass(env: *mut JNIEnv, name: *const c_char) -> jclass {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let name = unsafe { CStr::from_ptr(name) };

	// Initially assume the system loader
	let mut loader = ClassLoader::bootstrap();

	let frame_stack = thread.frame_stack();
	if let Some(current_frame) = frame_stack.iter().next() {
		// If we can find a current frame, use its loader instead
		loader = current_frame.method().class().loader();
	}

	match loader.load(Symbol::intern(name.to_bytes())) {
		Throws::Ok(class) => return thread.jni_refs().allocate(class),
		Throws::Exception(e) => e.throw(thread),
	}

	let ret = core::ptr::null::<Reference>() as jclass;
	throw_with_ret!(
		ret,
		thread,
		NoClassDefFoundError,
		"{}",
		name.to_string_lossy()
	);
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetSuperclass(env: *mut JNIEnv, sub: jclass) -> jclass {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	// Comments from https://github.com/openjdk/jdk/blob/6c59185475eeca83153f085eba27cc0b3acf9bb4/src/java.base/share/classes/java/lang/Class.java#L1034-L1044

	let Some(sub_obj) = (unsafe { sub.to_reference() }) else {
		panic!("Invalid arguments to `GetSuperclass`");
	};

	let sub = sub_obj.extract_target_class();

	// If this `Class` represents either:
	// * the `Object` class
	if sub == crate::globals::classes::java_lang_Object()
        // * an interface
        || sub.is_interface()
        // * a primitive type, or void
        || sub.mirror().is_primitive()
	{
		// then null is returned
		return core::ptr::null::<&'static Class>() as jclass;
	}

	// If this `Class` object represents an array class
	if sub.is_array() {
		// then the `Class` object representing the `Object` class is returned
		return thread
			.jni_refs()
			.allocate(crate::globals::classes::java_lang_Object());
	}

	if let Some(super_class) = sub.super_class {
		return thread.jni_refs().allocate(super_class);
	}

	return core::ptr::null::<&'static Class>() as jclass;
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn IsAssignableFrom(
	env: *mut JNIEnv,
	sub: jclass,
	sup: jclass,
) -> jboolean {
	let sub_mirror = unsafe { sub.to_mirror() };
	let sup_mirror = unsafe { sup.to_mirror() };

	let (Some(sub_mirror), Some(sup_mirror)) = (sub_mirror, sup_mirror) else {
		panic!("Invalid arguments to `IsAssignableFrom`");
	};

	if sub_mirror.is_primitive() || sup_mirror.is_primitive() {
		return sub_mirror == sup_mirror;
	}

	let sub = sub_mirror.target_class();
	let sup = sup_mirror.target_class();

	sub.can_cast_to(sup)
}
