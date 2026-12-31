use crate::native::jni::JniEnvExt;
use crate::objects::instance::array::{Array, ObjectArrayInstance};
use crate::objects::reference::Reference;
use crate::options::flags::BooleanFlag;
use crate::thread::exceptions::handle_exception;
use crate::{classes, globals};

use std::sync::OnceLock;

use ::jni::env::JniEnv;
use ::jni::objects::{JClass, JObject, JObjectArray};
use ::jni::sys::{jboolean, jint, jlong};
use ::jni::version::JniVersion;
use native_macros::jni_call;

#[jni_call(no_env)]
pub extern "C" fn JVM_BeforeHalt() {
	// Nothing to do
}

#[jni_call(no_env)]
pub extern "C" fn JVM_Halt(code: jint) {
	// TODO: This doesn't verify that all threads are actually in a safe place to halt...
	platform::process::exit(code)
}

#[jni_call(no_env)]
pub extern "C" fn JVM_GC() {
	todo!()
}

#[jni_call(no_env)]
pub extern "C" fn JVM_MaxObjectInspectionAge() -> jlong {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_RegisterContinuationMethods(_env: JniEnv, _class: JClass) {
	todo!()
}

#[jni_call(no_env)]
pub extern "C" fn JVM_IsSupportedJNIVersion(version: jint) -> jboolean {
	JniVersion::from_raw(version).is_some()
}

// Modified in `src/options/mod.rs`
pub(crate) static PREVIEW_ENABLED: OnceLock<bool> = OnceLock::new();
#[jni_call(no_env)]
pub extern "C" fn JVM_IsPreviewEnabled() -> jboolean {
	*PREVIEW_ENABLED.get_or_init(|| false)
}

#[jni_call(no_env)]
pub extern "C" fn JVM_IsContinuationsSupported() -> jboolean {
	BooleanFlag::VMContinuations.get()
}

#[jni_call(no_env)]
pub extern "C" fn JVM_IsForeignLinkerSupported() -> jboolean {
	platform::linker::supports_foreign_linker()
}

#[jni_call(no_env)]
pub extern "C" fn JVM_IsStaticallyLinked() -> jboolean {
	false // TODO: Support static linking maybe
}

#[jni_call]
pub extern "C" fn JVM_LatestUserDefinedLoader(_env: JniEnv) -> JObject {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_InitAgentProperties(_env: JniEnv, _properties: JObject) -> JObject {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_GetVmArguments(env: JniEnv) -> JObjectArray {
	let thread = unsafe { env.thread() };

	let args = crate::options::raw_vm_args();

	let ret = handle_exception!(
		JObjectArray::null(),
		thread,
		ObjectArrayInstance::new(args.len() as jint, globals::classes::java_lang_String())
	);

	for (index, arg) in args.iter().enumerate() {
		let arg_str = classes::java::lang::String::new(&**arg);

		// SAFETY: Allocated to the right size
		unsafe {
			ret.store_unchecked(index, Reference::class(arg_str));
		}
	}

	thread.jni_refs().allocate_wrapped(ret)
}
