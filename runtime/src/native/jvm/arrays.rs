use crate::classpath::loader::ClassLoader;
use crate::native::jni::JniEnvExt;
use crate::native::jni::references::{JClassExt, JObjectExt};
use crate::objects::instance::array::{
	Array, ObjectArrayInstance, PrimitiveArrayInstance, PrimitiveArrayInstanceRef,
};
use crate::objects::reference::{Reference, ReferenceType};
use crate::thread::exceptions::{handle_exception, throw_with_ret};

use std::ffi::c_uchar;

use ::jni::env::JniEnv;
use ::jni::objects::{JArray, JClass, JIntArray, JObject};
use ::jni::sys::{jboolean, jint, jvalue};
use classfile::FieldType;
use native_macros::jni_call;

/// Maximum number of array dimensions
pub const MAX_DIM: u8 = 255;

#[jni_call]
pub extern "C" fn JVM_CopyOfSpecialArray(
	_env: JniEnv,
	_array: JArray,
	_from: jint,
	_to: jint,
) -> JArray {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_IsAtomicArray(_env: JniEnv, _array: JArray) -> jboolean {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_IsFlatArray(_env: JniEnv, _array: JArray) -> jboolean {
	false // TODO: Value class support
}

#[jni_call]
pub extern "C" fn JVM_IsNullRestrictedArray(_env: JniEnv, _array: JArray) -> jboolean {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_GetArrayLength(env: JniEnv, array: JObject) -> jint {
	let thread = unsafe { env.thread() };

	let Some(array_obj) = (unsafe { array.to_reference() }) else {
		throw_with_ret!(0, thread, NullPointerException);
	};

	if !matches!(
		array_obj.ty(),
		Some(ReferenceType::PrimitiveArray | ReferenceType::ObjectArray)
	) {
		throw_with_ret!(0, thread, IllegalArgumentException);
	}

	handle_exception!(0, thread, array_obj.array_length().map(|len| len as jint))
}

#[jni_call]
pub extern "C" fn JVM_GetArrayElement(_env: JniEnv, _array: JObject, _index: jint) -> JObject {
	todo!()
}

// TODO: Support jvalue, remove no_strict_types
#[jni_call(no_strict_types)]
pub extern "C" fn JVM_GetPrimitiveArrayElement(
	_env: JniEnv,
	_array: JObject,
	_index: jint,
	_w_code: jint,
) -> jvalue {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_SetArrayElement(_env: JniEnv, _array: JObject, _index: jint, _val: JObject) {
	todo!()
}

// TODO: Support jvalue, remove no_strict_types
#[jni_call(no_strict_types)]
pub extern "C" fn JVM_SetPrimitiveArrayElement(
	_env: JniEnv,
	_array: JObject,
	_index: jint,
	_val: jvalue,
	_v_code: c_uchar,
) {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_NewArray(env: JniEnv, element_class: JClass, length: jint) -> JObject {
	let thread = unsafe { env.thread() };

	let Some(element_class) = (unsafe { element_class.to_reference() }) else {
		throw_with_ret!(JObject::null(), thread, NullPointerException);
	};

	if length.is_negative() {
		throw_with_ret!(
			JObject::null(),
			thread,
			NegativeArraySizeException,
			"{length}"
		);
	}

	let mirror = element_class.extract_mirror();
	if mirror.is_primitive() {
		let type_code = mirror
			.primitive_target()
			.as_array_type_code()
			.expect("should be a valid array type code");

		let array = PrimitiveArrayInstance::new_from_type(type_code, length);
		let array_instance: PrimitiveArrayInstanceRef =
			handle_exception!(JObject::null(), thread, array);
		return thread
			.jni_refs()
			.allocate_wrapped(Reference::array(array_instance));
	}

	let class = mirror.target_class();
	if class.is_array() && class.unwrap_array_instance().dimensions >= MAX_DIM {
		throw_with_ret!(JObject::null(), thread, IllegalArgumentException);
	}

	let array = ObjectArrayInstance::new(length, class);
	let array_instance = handle_exception!(JObject::null(), thread, array);
	thread
		.jni_refs()
		.allocate_wrapped(Reference::object_array(array_instance))
}

#[jni_call]
pub extern "C" fn JVM_NewMultiArray(
	env: JniEnv,
	element_class: JClass,
	dimensions: JIntArray,
) -> JObject {
	let thread = unsafe { env.thread() };

	let Some(mirror) = (unsafe { element_class.to_mirror() }) else {
		throw_with_ret!(JObject::null(), thread, NullPointerException);
	};

	if mirror.is_primitive() && *mirror.primitive_target() == FieldType::Void {
		throw_with_ret!(JObject::null(), thread, IllegalArgumentException);
	}

	let Some(dimensions) = (unsafe { dimensions.to_reference() }) else {
		throw_with_ret!(JObject::null(), thread, NullPointerException);
	};

	let dimensions = dimensions.extract_primitive_array();
	if !(1..=(MAX_DIM as usize)).contains(&dimensions.len()) {
		throw_with_ret!(JObject::null(), thread, IllegalArgumentException);
	}

	let dimensions = dimensions.as_slice::<jint>();
	for dim in dimensions {
		if *dim < 0 {
			throw_with_ret!(JObject::null(), thread, NegativeArraySizeException, "{dim}");
		}
	}

	let element_class = mirror.target_class();
	if element_class.is_array() && element_class.unwrap_array_instance().dimensions >= MAX_DIM {
		throw_with_ret!(JObject::null(), thread, IllegalArgumentException);
	}

	let array_class = handle_exception!(
		JObject::null(),
		thread,
		ClassLoader::bootstrap().load(element_class.array_class_name())
	);

	let ret = handle_exception!(
		JObject::null(),
		thread,
		ObjectArrayInstance::new_multidimensional(dimensions, array_class)
	);

	thread.jni_refs().allocate_wrapped(ret)
}

#[jni_call]
pub extern "C" fn JVM_NewNullRestrictedAtomicArray(
	_env: JniEnv,
	_element_class: JClass,
	_len: jint,
	_init_value: JObject,
) -> JArray {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_NewNullRestrictedNonAtomicArray(
	_env: JniEnv,
	_element_class: JClass,
	_len: jint,
	_init_value: JObject,
) -> JArray {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_NewNullableAtomicArray(
	_env: JniEnv,
	_element_class: JClass,
	_len: jint,
) -> JArray {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_NewReferenceArray(
	_env: JniEnv,
	_element_class: JClass,
	_len: jint,
) -> JArray {
	todo!()
}
