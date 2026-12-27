use super::references::JObjectExt;
use crate::native::jni::JniEnvExt;
use crate::objects::instance::array::{
	Array, ObjectArrayInstance, PrimitiveArrayInstance, TypeCode,
};
use crate::objects::instance::object::Object;
use crate::objects::reference::Reference;
use crate::thread::JavaThread;
use crate::thread::exceptions::{Throws, handle_exception, throw, throw_with_ret};

use core::ffi::c_void;
use std::ptr;

use ::jni::env::JniEnv;
use ::jni::sys::{
	JNI_ABORT, JNI_COMMIT, JNI_FALSE, JNI_TRUE, JNIEnv, jarray, jboolean, jbooleanArray, jbyte,
	jbyteArray, jchar, jcharArray, jclass, jdouble, jdoubleArray, jfloat, jfloatArray, jint,
	jintArray, jlong, jlongArray, jobject, jobjectArray, jshort, jshortArray, jsize,
};
use common::box_slice;
use common::int_types::u1;

fn verify_mode(mode: jint) -> Throws<()> {
	match mode {
		0 | JNI_COMMIT | JNI_ABORT => Throws::Ok(()),
		_ => throw!(
			@DEFER
			IllegalArgumentException,
			"invalid mode `{mode}`"
		),
	}
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetArrayLength(env: *mut JNIEnv, array: jarray) -> jsize {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let Some(obj) = (unsafe { array.to_reference() }) else {
		throw_with_ret!(0, thread, NullPointerException);
	};

	let len = obj.array_length().expect("expected array reference");
	len as jsize // Safe cast, array lengths are verified to be `<= jint::MAX`
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn NewObjectArray(
	env: *mut JNIEnv,
	len: jsize,
	clazz: jclass,
	init: jobject,
) -> jobjectArray {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let obj = unsafe { clazz.to_reference() };
	let Some(obj) = obj else {
		return ptr::null_mut() as jobjectArray;
	};

	let class = obj.extract_target_class();
	if init.is_null() {
		return match ObjectArrayInstance::new(len, class) {
			Throws::Ok(array) => thread.jni_refs().allocate(Reference::object_array(array)),
			Throws::Exception(e) => {
				e.throw(thread);
				ptr::null_mut() as jobjectArray
			},
		};
	}

	unimplemented!("jni::NewObjectArray with non-null init")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetObjectArrayElement(
	env: *mut JNIEnv,
	array: jobjectArray,
	index: jsize,
) -> jobject {
	let thread = unsafe { JniEnv::from_raw(env).thread() };

	let Some(array) = (unsafe { array.to_reference() }) else {
		throw_with_ret!(ptr::null_mut(), thread, NullPointerException);
	};

	let array = array.extract_object_array();
	let ret = handle_exception!(ptr::null_mut(), thread, array.array_get(index));

	thread.jni_refs().allocate(ret)
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn SetObjectArrayElement(
	env: *mut JNIEnv,
	array: jobjectArray,
	index: jsize,
	val: jobject,
) {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let array = unsafe { array.to_reference() };
	let Some(array) = array else {
		throw!(thread, NullPointerException);
	};

	let array = array.extract_object_array();

	let val = unsafe { val.to_reference_maybe_null() };
	if !val.is_null() {
		let component_class = handle_exception!(thread, array.component_class());
		if !val.is_instance_of(component_class) {
			throw!(thread, ArrayStoreException);
		}
	}

	match array.store(index, val) {
		Throws::Ok(_) => {},
		Throws::Exception(e) => e.throw(thread),
	}
}

/// Generate all of the typed primitive array methods (`New<Type>Array`, `{Get,Set}<Type>ArrayRegion`).
macro_rules! define_primitive_array_methods {
    ($([$java_type:ident, $jni_type:ty, $rust_component_type:ty, $type_code:expr]),* $(,)?) => {
        $(
        paste::paste! {
            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn [<New $java_type:camel Array>](env: *mut JNIEnv, len: jsize) -> $jni_type {
                let thread = JavaThread::current();
                assert_eq!(thread.env().raw(), env);

                match PrimitiveArrayInstance::new_from_type($type_code as u1, len) {
                    Throws::Ok(array) => {
                        thread.jni_refs().allocate(Reference::array(array))
                    },
                    Throws::Exception(e) => {
                        e.throw(thread);
                        ptr::null_mut()
                    },
                }
            }

            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn [<Get $java_type:camel ArrayRegion>](
                env: *mut JNIEnv,
                array: $jni_type,
                start: jsize,
                l: jsize,
                buf: *mut $rust_component_type,
            ) {
                let thread = JavaThread::current();
                assert_eq!(thread.env().raw(), env);

                let Some(array) = (unsafe { array.to_reference() }) else {
                    throw!(thread, NullPointerException);
                };

                if start < 0 || l < 0 {
                    throw!(thread, ArrayIndexOutOfBoundsException);
                }

                let start = start as usize;
                let len = l as usize;

                let buf = unsafe { std::slice::from_raw_parts_mut(buf, len) };
                let array_ref = array.extract_primitive_array();
                let slice = array_ref.as_slice::<$rust_component_type>();
                if start > slice.len() || slice[start..].len() < len {
                    throw!(thread, ArrayIndexOutOfBoundsException);
                }

                buf.copy_from_slice(&slice[start..len]);
            }

            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn [<Set $java_type:camel ArrayRegion>](
                env: *mut JNIEnv,
                array: $jni_type,
                start: jsize,
                len: jsize,
                buf: *mut $rust_component_type,
            ) {
                let thread = JavaThread::current();
                assert_eq!(thread.env().raw(), env);

                let Some(array) = (unsafe { array.to_reference() }) else {
                    throw!(thread, NullPointerException);
                };

                if start < 0 || len < 0 {
                    throw!(thread, ArrayIndexOutOfBoundsException);
                }

                let buf = unsafe { std::slice::from_raw_parts_mut(buf, len as usize) };
                if let Throws::Exception(e) = array.extract_primitive_array().write_region(start, buf) {
                    e.throw(thread);
                }
            }

            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn [<Get $java_type:camel ArrayElements>](
                env: *mut JNIEnv,
                array: $jni_type,
                isCopy: *mut jboolean,
            ) -> *mut $rust_component_type {
                let thread = JavaThread::current();
                assert_eq!(thread.env().raw(), env);

                let Some(array) = (unsafe { array.to_reference() }) else {
                    throw_with_ret!(std::ptr::null_mut(), thread, NullPointerException);
                };
                let array = array.extract_primitive_array();

                let elements = array.as_slice::<$rust_component_type>();
                if elements.is_empty() {
                    if !isCopy.is_null() {
                        unsafe { *isCopy = JNI_FALSE }
                    }

                    // Have to return a dummy address here, since empty arrays _are_ a valid case, and
                    // returning null, by spec, is only allowed for error cases
                    return platform::mem::faulty_address().cast().as_ptr();
                }

                let mut copy = box_slice![Default::default(); elements.len()];

                if !isCopy.is_null() {
                    unsafe { *isCopy = JNI_TRUE }
                }

                copy.copy_from_slice(elements);
                Box::into_raw(copy).cast()
            }

            #[unsafe(no_mangle)]
            pub unsafe extern "system" fn [<Release $java_type:camel ArrayElements>](
                env: *mut JNIEnv,
                array: $jni_type,
                elems: *mut $rust_component_type,
                mode: jint,
            ) {
                let thread = JavaThread::current();
                assert_eq!(thread.env().raw(), env);

                let Some(array) = (unsafe { array.to_reference() }) else {
                    throw!(thread, ArrayIndexOutOfBoundsException);
                };
                let array = array.extract_primitive_array();

                handle_exception!(thread, verify_mode(mode));

                if array.is_empty() {
                    return; // Nothing to do
                }

                let mut elems = unsafe { Box::from_raw(elems.cast_slice(array.len())) };
                if mode == 0 || mode == JNI_COMMIT {
                    handle_exception!(thread, array.write_region(0, &mut elems));
                }

                if mode == 0 || mode == JNI_ABORT {
                    drop(elems);
                    return;
                }

                std::mem::forget(elems);
            }
        }
        )*
    }
}

define_primitive_array_methods! {
	[boolean, jbooleanArray, jboolean, TypeCode::Boolean],
	[byte, jbyteArray, jbyte, TypeCode::Byte],
	[char, jcharArray, jchar, TypeCode::Char],
	[short, jshortArray, jshort, TypeCode::Short],
	[int, jintArray, jint, TypeCode::Int],
	[long, jlongArray, jlong, TypeCode::Long],
	[float, jfloatArray, jfloat, TypeCode::Float],
	[double, jdoubleArray, jdouble, TypeCode::Double],
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetPrimitiveArrayCritical(
	env: *mut JNIEnv,
	array: jarray,
	isCopy: *mut jboolean,
) -> *mut c_void {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let Some(array) = (unsafe { array.to_reference() }) else {
		throw_with_ret!(ptr::null_mut(), thread, NullPointerException);
	};
	let array = array.extract_primitive_array();

	if !isCopy.is_null() {
		unsafe { *isCopy = false }
	}

	// Nothing to do, we don't support pinning
	array.field_base().cast()
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ReleasePrimitiveArrayCritical(
	env: *mut JNIEnv,
	array: jarray,
	carray: *mut c_void,
	mode: jint,
) {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	// We don't actually use the mode since we never produce copies
	handle_exception!(thread, verify_mode(mode));

	let Some(array) = (unsafe { array.to_reference() }) else {
		throw!(thread, NullPointerException);
	};
	assert!(array.is_primitive_array());

	// Nothing to do, we don't support pinning
}
