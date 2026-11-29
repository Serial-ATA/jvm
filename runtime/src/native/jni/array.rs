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
	JNI_ABORT, JNI_COMMIT, JNIEnv, jarray, jboolean, jbooleanArray, jbyte, jbyteArray, jchar,
	jcharArray, jclass, jdouble, jdoubleArray, jfloat, jfloatArray, jint, jintArray, jlong,
	jlongArray, jobject, jobjectArray, jshort, jshortArray, jsize,
};
use common::int_types::u1;

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetArrayLength(env: *mut JNIEnv, array: jarray) -> jsize {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let Some(obj) = (unsafe { array.to_reference() }) else {
		panic!("null object passed to `GetArrayLength`");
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
	let array = unsafe { array.to_reference() };
	let Some(array) = array else {
		return; // TODO: NPE?
	};

	let array = array.extract_object_array();

	let val = unsafe { val.to_reference() };
	let Some(val) = val else {
		return; // TODO: ArrayStoreException?
	};

	match array.store(index, val) {
		Throws::Ok(_) => {},
		Throws::Exception(e) => {
			let thread = JavaThread::current();
			assert_eq!(thread.env().raw(), env);
			e.throw(thread)
		},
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
                    panic!("Invalid arguments to `{}`", stringify!([<Get $java_type:camel ArrayRegion>]));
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
                    panic!("Invalid arguments to `{}`", stringify!([<Set $java_type:camel ArrayRegion>]));
                };

                if start < 0 || len < 0 {
                    throw!(thread, ArrayIndexOutOfBoundsException);
                }

                let buf = unsafe { std::slice::from_raw_parts_mut(buf, len as usize) };
                if let Throws::Exception(e) = array.extract_primitive_array().write_region(start, buf) {
                    e.throw(thread);
                }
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
pub unsafe extern "system" fn GetBooleanArrayElements(
	env: *mut JNIEnv,
	array: jbooleanArray,
	isCopy: *mut jboolean,
) -> *mut jboolean {
	unimplemented!("jni::GetBooleanArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetByteArrayElements(
	env: *mut JNIEnv,
	array: jbyteArray,
	isCopy: *mut jboolean,
) -> *mut jbyte {
	unimplemented!("jni::GetByteArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetCharArrayElements(
	env: *mut JNIEnv,
	array: jcharArray,
	isCopy: *mut jboolean,
) -> *mut jchar {
	unimplemented!("jni::GetCharArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetShortArrayElements(
	env: *mut JNIEnv,
	array: jshortArray,
	isCopy: *mut jboolean,
) -> *mut jshort {
	unimplemented!("jni::GetShortArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetIntArrayElements(
	env: *mut JNIEnv,
	array: jintArray,
	isCopy: *mut jboolean,
) -> *mut jint {
	unimplemented!("jni::GetIntArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetLongArrayElements(
	env: *mut JNIEnv,
	array: jlongArray,
	isCopy: *mut jboolean,
) -> *mut jlong {
	unimplemented!("jni::GetLongArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetFloatArrayElements(
	env: *mut JNIEnv,
	array: jfloatArray,
	isCopy: *mut jboolean,
) -> *mut jfloat {
	unimplemented!("jni::GetFloatArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetDoubleArrayElements(
	env: *mut JNIEnv,
	array: jdoubleArray,
	isCopy: *mut jboolean,
) -> *mut jdouble {
	unimplemented!("jni::GetDoubleArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ReleaseBooleanArrayElements(
	env: *mut JNIEnv,
	array: jbooleanArray,
	elems: *mut jboolean,
	mode: jint,
) {
	unimplemented!("jni::ReleaseBooleanArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ReleaseByteArrayElements(
	env: *mut JNIEnv,
	array: jbyteArray,
	elems: *mut jbyte,
	mode: jint,
) {
	unimplemented!("jni::ReleaseByteArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ReleaseCharArrayElements(
	env: *mut JNIEnv,
	array: jcharArray,
	elems: *mut jchar,
	mode: jint,
) {
	unimplemented!("jni::ReleaseCharArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ReleaseShortArrayElements(
	env: *mut JNIEnv,
	array: jshortArray,
	elems: *mut jshort,
	mode: jint,
) {
	unimplemented!("jni::ReleaseShortArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ReleaseIntArrayElements(
	env: *mut JNIEnv,
	array: jintArray,
	elems: *mut jint,
	mode: jint,
) {
	unimplemented!("jni::ReleaseIntArrayElements");
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ReleaseLongArrayElements(
	env: *mut JNIEnv,
	array: jlongArray,
	elems: *mut jlong,
	mode: jint,
) {
	unimplemented!("jni::ReleaseLongArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ReleaseFloatArrayElements(
	env: *mut JNIEnv,
	array: jfloatArray,
	elems: *mut jfloat,
	mode: jint,
) {
	unimplemented!("jni::ReleaseFloatArrayElements")
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn ReleaseDoubleArrayElements(
	env: *mut JNIEnv,
	array: jdoubleArray,
	elems: *mut jdouble,
	mode: jint,
) {
	unimplemented!("jni::ReleaseDoubleArrayElements")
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
		panic!("null object passed to `GetPrimitiveArrayCritical`");
	};
	let array = array.extract_primitive_array();

	if !isCopy.is_null() {
		unsafe { *isCopy = false }
	}

	// Nothing to do, we don't support pinning
	unsafe { array.field_base().cast() }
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

	// Unused, we never produce copies
	match mode {
		0 | JNI_COMMIT | JNI_ABORT => {},
		_ => panic!("invalid mode `{mode}` for `ReleasePrimitiveArrayCritical`"),
	}

	let Some(array) = (unsafe { array.to_reference() }) else {
		panic!("null object passed to `ReleasePrimitiveArrayCritical`");
	};
	assert!(array.is_primitive_array());

	// Nothing to do, we don't support pinning
}
