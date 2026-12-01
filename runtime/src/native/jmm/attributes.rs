use ::jmm::sys::{jmmBoolAttribute, jmmLongAttribute};
use ::jni::sys::{JNIEnv, jboolean, jint, jlong, jobject};

pub unsafe extern "C" fn GetLongAttribute(
	_env: *mut JNIEnv,
	_obj: jobject,
	_att: jmmLongAttribute,
) -> jlong {
	unimplemented!("jmm::GetLongAttribute");
}

pub unsafe extern "C" fn GetBoolAttribute(_env: *mut JNIEnv, _att: jmmBoolAttribute) -> jboolean {
	unimplemented!("jmm::GetBoolAttribute");
}

pub unsafe extern "C" fn SetBoolAttribute(
	_env: *mut JNIEnv,
	_att: jmmBoolAttribute,
	_flag: jboolean,
) -> jboolean {
	unimplemented!("jmm::SetBoolAttribute");
}

pub unsafe extern "C" fn GetLongAttributes(
	_env: *mut JNIEnv,
	_obj: jobject,
	_atts: *mut jmmLongAttribute,
	_count: jint,
	_result: *mut jlong,
) -> jint {
	unimplemented!("jmm::GetLongAttributes");
}
