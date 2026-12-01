use ::jni::sys::{JNIEnv, jboolean, jint, jlong, jlongArray, jobjectArray};

pub unsafe extern "C" fn GetThreadInfo(
	_env: *mut JNIEnv,
	_ids: jlongArray,
	_max_depth: jint,
	_info_array: jobjectArray,
) -> jint {
	unimplemented!("jmm::GetThreadInfo")
}

pub unsafe extern "C" fn GetTotalThreadAllocatedMemory(_env: *mut JNIEnv) -> jlong {
	unimplemented!("jmm::GetTotalThreadAllocatedMemory")
}

pub unsafe extern "C" fn GetOneThreadAllocatedMemory(
	_env: *mut JNIEnv,
	_thread_id: jlong,
) -> jlong {
	unimplemented!("jmm::GetOneThreadAllocatedMemory")
}

pub unsafe extern "C" fn GetThreadAllocatedMemory(
	_env: *mut JNIEnv,
	_ids: jlongArray,
	_sizeArray: jlongArray,
) -> jlong {
	unimplemented!("jmm::GetThreadAllocatedMemory")
}

pub unsafe extern "C" fn FindCircularBlockedThreads(_env: *mut JNIEnv) -> jobjectArray {
	unimplemented!("jmm::FindCircularBlockedThreads")
}

pub unsafe extern "C" fn GetThreadCpuTime(_env: *mut JNIEnv, _thread_id: jlong) -> jlong {
	unimplemented!("jmm::GetThreadCpuTime")
}

pub unsafe extern "C" fn GetInternalThreadTimes(
	_env: *mut JNIEnv,
	_names: jobjectArray,
	_times: jlongArray,
) -> jint {
	unimplemented!("jmm::GetInternalThreadTimes")
}

pub unsafe extern "C" fn GetThreadCpuTimeWithKind(
	_env: *mut JNIEnv,
	_thread_id: jlong,
	_user_sys_cpu_time: jboolean,
) -> jlong {
	unimplemented!("jmm::GetThreadCpuTimeWithKind")
}

pub unsafe extern "C" fn GetThreadCpuTimesWithKind(
	_env: *mut JNIEnv,
	_ids: jlongArray,
	_timeArray: jlongArray,
	_user_sys_cpu_time: jboolean,
) {
	unimplemented!("jmm::GetThreadCpuTimesWithKind")
}

pub unsafe extern "C" fn FindDeadlocks(
	_env: *mut JNIEnv,
	_object_monitors_only: jboolean,
) -> jobjectArray {
	unimplemented!("jmm::FindDeadlocks")
}

pub unsafe extern "C" fn DumpThreads(
	_env: *mut JNIEnv,
	_ids: jlongArray,
	_locked_monitors: jboolean,
	_locked_synchronizers: jboolean,
	_max_depth: jint,
) -> jobjectArray {
	unimplemented!("jmm::DumpThreads")
}
