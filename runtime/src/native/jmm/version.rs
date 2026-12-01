use ::jmm::JmmVersion;
use ::jni::sys::{JNIEnv, jint};

pub unsafe extern "C" fn GetVersion(_env: *mut JNIEnv) -> jint {
	JmmVersion::LATEST as jint
}
