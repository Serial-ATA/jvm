use ::jmm::OptionalSupport;
use ::jmm::sys::{jmmOptionalSupport, jmmVMGlobal};
use ::jni::sys::{JNIEnv, jint, jobjectArray, jstring, jvalue};

pub unsafe extern "C" fn GetOptionalSupport(
	_env: *mut JNIEnv,
	support_ptr: *mut jmmOptionalSupport,
) -> jint {
	if support_ptr.is_null() {
		return -1;
	}

	unsafe {
		*support_ptr = jmmOptionalSupport::from(OptionalSupport::NONE);
	}

	0
}

pub unsafe extern "C" fn GetVMGlobalNames(_env: *mut JNIEnv) -> jobjectArray {
	unimplemented!("jmm::GetVMGlobalNames");
}

pub unsafe extern "C" fn GetVMGlobals(
	_env: *mut JNIEnv,
	_names: jobjectArray,
	_globals: *mut jmmVMGlobal,
	_count: jint,
) -> jint {
	unimplemented!("jmm::GetVMGlobals");
}

pub unsafe extern "C" fn SetVMGlobal(_env: *mut JNIEnv, _flag_name: jstring, _new_value: jvalue) {
	unimplemented!("jmm::SetVMGlobal");
}
