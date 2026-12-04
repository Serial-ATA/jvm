use crate::classes;
use crate::native::jni::JniEnvExt;
use crate::native::jni::references::JObjectExt;
use crate::objects::constant_pool::cp_types;
use crate::objects::reference::Reference;
use crate::thread::exceptions::{Throws, handle_exception, throw};

use std::ffi::{c_char, c_int, c_uchar};

use ::jni::env::JniEnv;
use ::jni::objects::{JClass, JObject, JObjectArray, JString};
use ::jni::sys::{jbyte, jdouble, jfloat, jint, jlong};
use common::int_types::u2;
use native_macros::jni_call;

fn get_pool_entry<T: cp_types::EntryType>(obj: JObject, index: jint) -> Throws<T::Resolved> {
	let Some(this) = (unsafe { obj.to_reference() }) else {
		throw!(@DEFER NullPointerException);
	};

	if index < 0 || index > jint::from(u2::MAX) {
		throw!(
			@DEFER
			IllegalArgumentException,
			"bad constant pool index"
		);
	}

	let cp = classes::jdk::internal::reflect::ConstantPool::constantPoolOop(this);

	// TODO: `ConstantPool` needs a better optional API
	cp.get::<T>(index as u2)
}

#[jni_call]
pub extern "C" fn JVM_GetClassConstantPool(env: JniEnv, class: JClass) -> JObject {
	let thread = unsafe { env.thread() };

	let this = unsafe { class.to_reference() }.expect("invalid class reference");
	let this = this.extract_mirror();

	// not applicable for primitives or arrays
	if this.is_primitive() || this.is_array() {
		return JObject::null();
	}

	let constant_pool =
		match classes::jdk::internal::reflect::ConstantPool::new(this.target_class(), thread) {
			Throws::Ok(cp) => cp,
			Throws::Exception(e) => {
				e.throw(thread);
				return JObject::null();
			},
		};

	thread
		.jni_refs()
		.allocate_wrapped(Reference::class(constant_pool))
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetSize(_env: JniEnv, _obj: JObject) -> jint {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetClassAt(_env: JniEnv, _obj: JObject, _index: jint) -> JClass {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetClassAtIfLoaded(
	_env: JniEnv,
	_obj: JObject,
	_index: jint,
) -> JClass {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetMethodAt(
	_env: JniEnv,
	_obj: JObject,
	_index: jint,
) -> JObject {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetMethodAtIfLoaded(
	_env: JniEnv,
	_obj: JObject,
	_index: jint,
) -> JObject {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetFieldAt(_env: JniEnv, _obj: JObject, _index: jint) -> JObject {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetFieldAtIfLoaded(
	_env: JniEnv,
	_obj: JObject,
	_index: jint,
) -> JObject {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetMemberRefInfoAt(
	_env: JniEnv,
	_obj: JObject,
	_index: jint,
) -> JObjectArray {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetClassRefIndexAt(
	_env: JniEnv,
	_obj: JObject,
	_index: jint,
) -> jint {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetNameAndTypeRefIndexAt(
	_env: JniEnv,
	_obj: JObject,
	_index: jint,
) -> jint {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetNameAndTypeRefInfoAt(
	_env: JniEnv,
	_obj: JObject,
	_index: jint,
) -> JObjectArray {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetIntAt(env: JniEnv, obj: JObject, index: jint) -> jint {
	let thread = unsafe { env.thread() };
	handle_exception!(0, thread, get_pool_entry::<cp_types::Integer>(obj, index))
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetLongAt(env: JniEnv, obj: JObject, index: jint) -> jlong {
	let thread = unsafe { env.thread() };
	handle_exception!(0, thread, get_pool_entry::<cp_types::Long>(obj, index))
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetFloatAt(env: JniEnv, obj: JObject, index: jint) -> jfloat {
	let thread = unsafe { env.thread() };
	handle_exception!(0., thread, get_pool_entry::<cp_types::Float>(obj, index))
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetDoubleAt(env: JniEnv, obj: JObject, index: jint) -> jdouble {
	let thread = unsafe { env.thread() };
	handle_exception!(0., thread, get_pool_entry::<cp_types::Double>(obj, index))
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetStringAt(
	_env: JniEnv,
	_obj: JObject,
	_index: jint,
) -> JString {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetUTF8At(env: JniEnv, obj: JObject, index: jint) -> JString {
	let thread = unsafe { env.thread() };

	let sym = handle_exception!(
		JString::null(),
		thread,
		get_pool_entry::<cp_types::ConstantUtf8>(obj, index)
	);

	let ptr = thread
		.jni_refs()
		.allocate(Reference::class(classes::java::lang::String::new(sym)));
	unsafe { JString::from_raw(ptr) }
}

#[jni_call]
pub extern "C" fn JVM_ConstantPoolGetTagAt(_env: JniEnv, _obj: JObject, _index: jint) -> jbyte {
	todo!()
}

#[jni_call(no_strict_types)]
pub extern "C" fn JVM_GetClassCPTypes(_env: JniEnv, _cb: JClass, _types: *mut c_uchar) {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_GetClassCPEntriesCount(_env: JniEnv, _cb: JClass) -> jint {
	todo!()
}

#[jni_call(no_strict_types)]
pub extern "C" fn JVM_GetCPFieldNameUTF(_env: JniEnv, _cb: JClass, _index: jint) -> *const c_char {
	todo!()
}

#[jni_call(no_strict_types)]
pub extern "C" fn JVM_GetCPMethodNameUTF(_env: JniEnv, _cb: JClass, _index: jint) -> *const c_char {
	todo!()
}

#[jni_call(no_strict_types)]
pub extern "C" fn JVM_GetCPMethodSignatureUTF(
	_env: JniEnv,
	_cb: JClass,
	_index: jint,
) -> *const c_char {
	todo!()
}

#[jni_call(no_strict_types)]
pub extern "C" fn JVM_GetCPFieldSignatureUTF(
	_env: JniEnv,
	_cb: JClass,
	_index: jint,
) -> *const c_char {
	todo!()
}

#[jni_call(no_strict_types)]
pub extern "C" fn JVM_GetCPClassNameUTF(_env: JniEnv, _cb: JClass, _index: jint) -> *const c_char {
	todo!()
}

#[jni_call(no_strict_types)]
pub extern "C" fn JVM_GetCPFieldClassNameUTF(
	_env: JniEnv,
	_cb: JClass,
	_index: jint,
) -> *const c_char {
	todo!()
}

#[jni_call(no_strict_types)]
pub extern "C" fn JVM_GetCPMethodClassNameUTF(
	_env: JniEnv,
	_cb: JClass,
	_index: jint,
) -> *const c_char {
	todo!()
}

#[jni_call(no_strict_types)]
pub extern "C" fn JVM_GetCPFieldModifiers(
	_env: JniEnv,
	_cb: JClass,
	_index: c_int,
	_called_class: JClass,
) -> jint {
	todo!()
}

#[jni_call(no_strict_types)]
pub extern "C" fn JVM_GetCPMethodModifiers(
	_env: JniEnv,
	_cb: JClass,
	_index: c_int,
	_called_class: JClass,
) -> jint {
	todo!()
}
