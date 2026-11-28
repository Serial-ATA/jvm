use crate::native::jni::references::JObjectExt;
use crate::native::jni::{JniEnvExt, JniStringExt};
use crate::thread::exceptions::{handle_exception, throw_with_ret};

use ::jni::env::{JniEnv, JniNativeMethod};
use ::jni::objects::{JByteArray, JClass, JObject, JString};
use ::jni::sys::{jint, jlong};
use native_macros::jni_call;

// TODO: The methods in here have all of the argument validation in place, but don't actually _do_ anything.
//       Maybe look into implementing these in the future? Don't know how important they really are

// From `sun.management.counter.Variability`
#[derive(Copy, Clone, PartialEq, Eq)]
enum Variability {
	Invalid = 0,
	Constant = 1,
	Monotonic = 2,
	Variable = 3,
}

impl From<jint> for Variability {
	fn from(value: jint) -> Self {
		match value {
			1 => Self::Constant,
			2 => Self::Monotonic,
			3 => Self::Variable,
			_ => Self::Invalid,
		}
	}
}

// From `sun.management.counter.Units`
#[derive(Copy, Clone, PartialEq, Eq)]
enum Units {
	Invalid = 0,
	None = 1,
	Bytes = 2,
	Ticks = 3,
	Events = 4,
	String = 5,
	Hertz = 6,
}

impl From<jint> for Units {
	fn from(value: jint) -> Self {
		match value {
			1 => Self::None,
			2 => Self::Bytes,
			3 => Self::Ticks,
			4 => Self::Events,
			5 => Self::String,
			6 => Self::Hertz,
			_ => Self::Invalid,
		}
	}
}

#[jni_call]
pub extern "C" fn attach0(_env: JniEnv, _perf: JObject, _vmid: jint) -> JObject {
	JObject::null()
}

#[jni_call]
pub extern "C" fn detach(_env: JniEnv, _perf: JObject, _buffer: JObject) {}

#[jni_call]
pub extern "C" fn createLong(
	env: JniEnv,
	_perf: JObject,
	name: JString,
	variability: jint,
	units: jint,
	_value: jlong,
) -> JObject {
	let thread = unsafe { env.thread() };

	let _name = handle_exception!(JObject::null(), thread, unsafe { name.extract() });

	let variability = Variability::from(variability);
	let units = Units::from(units);

	if variability == Variability::Invalid || units == Units::Invalid {
		throw_with_ret!(JObject::null(), thread, IllegalArgumentException);
	}

    // Begin the hacks...
    let Ok(byte_buffer_class) = env.find_class("java/nio/ByteBuffer") else {
        thread.discard_pending_exception();
        return JObject::null();
    };

    let Ok(allocate_direct) = env.get_static_method_id(byte_buffer_class, "allocateDirect", "(I)Ljava/nio/ByteBuffer;") else {
        thread.discard_pending_exception();
        return JObject::null();
    };

    let Ok(ret) = env.call_static_object_method(byte_buffer_class, allocate_direct, [8]) else {
        thread.discard_pending_exception();
        return JObject::null();
    };

    ret
}

#[jni_call]
pub extern "C" fn createByteArray(
	env: JniEnv,
	_perf: JObject,
	name: JString,
	variability: jint,
	units: jint,
	value: JByteArray,
	_max_length: jint,
) -> JObject {
	let thread = unsafe { env.thread() };

	let _name = handle_exception!(JObject::null(), thread, unsafe { name.extract() });
	let Some(_value) = (unsafe { value.to_reference() }) else {
		throw_with_ret!(JObject::null(), thread, NullPointerException);
	};

	let variability = Variability::from(variability);
	if !matches!(variability, Variability::Constant | Variability::Variable) {
		throw_with_ret!(JObject::null(), thread, IllegalArgumentException);
	}

	let units = Units::from(units);
	if units != Units::String {
		throw_with_ret!(JObject::null(), thread, IllegalArgumentException);
	}

	JObject::null()
}

#[jni_call]
pub extern "C" fn highResCounter(_env: JniEnv, _perf: JObject) -> jlong {
	platform::time::elapsed() as jlong
}

#[jni_call]
pub extern "C" fn highResFrequency(_env: JniEnv, _perf: JObject) -> jlong {
	platform::time::resolution() as jlong
}

#[jni_call]
#[unsafe(export_name = "Java_jdk_internal_perf_Perf_registerNatives")]
pub extern "C" fn registerNatives(env: JniEnv, class: JClass) {
	#[allow(trivial_casts)]
    #[rustfmt::skip]
	let methods = [
        JniNativeMethod::from("attach0",          "(I)Ljava/nio/ByteBuffer;",                       attach0 as extern "C" fn(_, _, _) -> JObject),
        JniNativeMethod::from("detach",           "(Ljava/nio/ByteBuffer;)V",                       detach as extern "C" fn(_, _, _)),
        JniNativeMethod::from("createLong",       "(Ljava/lang/String;IIJ)Ljava/nio/ByteBuffer;",   createLong as extern "C" fn(_, _, _, _, _, _) -> JObject),
        JniNativeMethod::from("createByteArray",  "(Ljava/lang/String;II[BI)Ljava/nio/ByteBuffer;", createByteArray as extern "C" fn(_, _, _, _, _, _, _) -> JObject),
        JniNativeMethod::from("highResCounter",   "()J",                                            highResCounter as extern "C" fn(_, _) -> jlong),
        JniNativeMethod::from("highResFrequency", "()J",                                            highResFrequency as extern "C" fn(_, _) -> jlong),
	];

	env.register_natives(class, &methods)
		.expect("should register")
}
