use ::jmm::sys::jmmStatisticType;
use ::jni::sys::{JNIEnv, jboolean, jvalue};

pub unsafe extern "C" fn ResetStatistic(
	_env: *mut JNIEnv,
	_obj: jvalue,
	_type_: jmmStatisticType,
) -> jboolean {
	unimplemented!("jmm::ResetStatistic");
}
