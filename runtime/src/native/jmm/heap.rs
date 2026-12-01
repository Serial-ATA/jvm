use ::jni::sys::{JNIEnv, jboolean, jint, jobject, jstring};

pub unsafe extern "C" fn GetMemoryUsage(_env: *mut JNIEnv, _heap: jboolean) -> jobject {
	unimplemented!("jmm::GetMemoryUsage");
}

pub unsafe extern "C" fn DumpHeap0(
	_env: *mut JNIEnv,
	_outputfile: jstring,
	_live: jboolean,
) -> jint {
	unimplemented!("jmm::DumpHeap0");
}
