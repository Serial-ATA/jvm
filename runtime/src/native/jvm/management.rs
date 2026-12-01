use std::ffi::c_void;

use ::jmm::JmmVersion;
use ::jni::sys::jint;
use native_macros::jni_call;

#[jni_call(no_env, no_strict_types)]
pub extern "C" fn JVM_GetManagement(version: jint) -> *mut c_void {
	let Ok(version) = JmmVersion::try_from(version) else {
		return std::ptr::null_mut();
	};

	if version != JmmVersion::LATEST {
		return std::ptr::null_mut();
	}

	std::ptr::from_ref(crate::native::jmm::interface()) as *mut _
}
