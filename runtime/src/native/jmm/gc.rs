use ::jmm::sys::{jmmExtAttributeInfo, jmmGCStat, jmmThresholdType};
use ::jni::sys::{JNIEnv, jboolean, jint, jlong, jobject, jobjectArray};

pub unsafe extern "C" fn GetMemoryPools(_env: *mut JNIEnv, _mgr: jobject) -> jobjectArray {
	unimplemented!("jmm::GetMemoryPools")
}

pub unsafe extern "C" fn GetMemoryManagers(_env: *mut JNIEnv, _pool: jobject) -> jobjectArray {
	unimplemented!("jmm::GetMemoryManagers")
}

pub unsafe extern "C" fn GetMemoryPoolUsage(_env: *mut JNIEnv, _pool: jobject) -> jobject {
	unimplemented!("jmm::GetMemoryPoolUsage")
}

pub unsafe extern "C" fn GetPeakMemoryPoolUsage(_env: *mut JNIEnv, _pool: jobject) -> jobject {
	unimplemented!("jmm::GetPeakMemoryPoolUsage")
}

pub unsafe extern "C" fn SetPoolSensor(
	_env: *mut JNIEnv,
	_pool: jobject,
	_type_: jmmThresholdType,
	_sensor: jobject,
) -> jboolean {
	unimplemented!("jmm::SetPoolSensor")
}

pub unsafe extern "C" fn SetPoolThreshold(
	_env: *mut JNIEnv,
	_pool: jobject,
	_type_: jmmThresholdType,
	_threshold: jlong,
) -> jlong {
	unimplemented!("jmm::SetPoolThreshold")
}

pub unsafe extern "C" fn GetPoolCollectionUsage(_env: *mut JNIEnv, _pool: jobject) -> jobject {
	unimplemented!("jmm::GetPoolCollectionUsage")
}

pub unsafe extern "C" fn GetGCExtAttributeInfo(
	_env: *mut JNIEnv,
	_manager: jobject,
	_ext_info: *mut jmmExtAttributeInfo,
	_count: jint,
) -> jint {
	unimplemented!("jmm::GetGCExtAttributeInfo")
}

pub unsafe extern "C" fn GetLastGCStat(
	_env: *mut JNIEnv,
	_manager: jobject,
	_gc_stat: *mut jmmGCStat,
) {
	unimplemented!("jmm::GetLastGCStat")
}

pub unsafe extern "C" fn SetGCNotificationEnabled(
	_env: *mut JNIEnv,
	_manager: jobject,
	_enabled: jboolean,
) {
	unimplemented!("jmm::SetGCNotificationEnabled")
}
