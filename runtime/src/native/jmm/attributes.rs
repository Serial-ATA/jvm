use crate::logging::warn;

use std::time::SystemTime;

use ::jmm::LongAttribute;
use ::jmm::sys::{jmmBoolAttribute, jmmLongAttribute};
use ::jni::sys::{JNIEnv, jboolean, jint, jlong, jobject};

pub unsafe extern "C" fn GetLongAttribute(
	_env: *mut JNIEnv,
	obj: jobject,
	att: jmmLongAttribute,
) -> jlong {
	if !obj.is_null() {
		warn!(TARGETS: (Jni), "GC attributes are not supported");
		return -1;
	}

	let Ok(attr) = LongAttribute::try_from(att) else {
		return -1;
	};

	match attr {
		LongAttribute::JvmInitDoneTimeMs => {
			let duration = crate::initialization::init_done_time()
				.saturating_duration_since(SystemTime::UNIX_EPOCH);
			duration.as_millis() as jlong
		},
		LongAttribute::JvmUptimeMs => platform::time::elapsed().as_nanos() as jlong,
		_ => {
			warn!(TARGETS: (Jni), "unsupported attribute: {attr:?}");
			-1
		},
	}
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
