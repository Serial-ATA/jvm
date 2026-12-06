use crate::cli::JVMOptions;
use crate::error::{Error, Result};

use std::ops::Deref;
use std::path::PathBuf;

use common::size::ByteSize;
use jni::env::JniEnv;
use jni::error::JniError;
use jni::java_vm::{JavaVm, VmInitArgs};
use jni::objects::{JClass, JObjectArray, JValue};
use jni::sys::{jint, jlong, jsize};
use platform::{JNI_LIB_PREFIX, JNI_LIB_SUFFIX};

const MAIN_METHOD_SIGNATURE: &str = "([Ljava/lang/String;)V";

pub fn init_java_vm(
	assumed_java_home: Option<PathBuf>,
	options: JVMOptions,
) -> Result<(JavaVm, JniEnv)> {
	let init_args: VmInitArgs = options.into();
	let mut builder = JavaVm::builder().args(init_args);
	if let Some(assumed_java_home) = assumed_java_home {
		builder = builder.jvm_lib_path(
			assumed_java_home
				.join("lib")
				.join("server")
				.join(format!("{JNI_LIB_PREFIX}jvm{JNI_LIB_SUFFIX}")),
		);
	}

	Ok(builder.build()?)
}

/// Wrapper to force a type to implement `Send`
///
/// This is necessary for our JNI types, which are just pointer wrappers.
struct IsSend<T>(T);

unsafe impl<T> Send for IsSend<T> {}

impl<T> Deref for IsSend<T> {
	type Target = T;
	fn deref(&self) -> &Self::Target {
		&self.0
	}
}

/// Invoke the main method in a new thread
///
/// This is the last stop in the launcher, all remaining action occurs in the VM runtime.
pub fn invoke_main_method(env: JniEnv, main_class: JClass, args: &[String]) -> Result<i32> {
	let env = IsSend(env);
	let main_class = IsSend(main_class);

	let method_id = env.get_static_method_id(*main_class, "main", MAIN_METHOD_SIGNATURE)?;
	let args = args_as_jstring_array(*env, args)?;

	env.call_static_void_method(*main_class, method_id, [args])?;
	if env.exception_check() {
		return Err(JniError::ExceptionThrown.into());
	}

	Ok(0)
}

fn args_as_jstring_array(env: JniEnv, args: &[String]) -> Result<JObjectArray> {
	let string_class = env.find_class("java/lang/String")?;
	let array = env.new_object_array(args.len() as jsize, string_class, None)?;
	for (i, arg) in args.iter().enumerate() {
		let string_obj = env.new_string_utf(arg)?;
		env.set_object_array_element(array, i as jsize, Some(string_obj))?;
		env.delete_local_ref(string_obj)?;
	}

	Ok(array)
}

pub(super) fn print_version(env: JniEnv, use_stderr: bool) -> Result<()> {
	let version_props_class = env.find_class("java/lang/VersionProps")?;
	let print_method = env.get_static_method_id(version_props_class, "print", "(Z)V")?;
	env.call_static_void_method(version_props_class, print_method, [use_stderr])?;

	Ok(())
}

pub enum LaunchMode {
	Unknown = 0,
	Class = 1,
	Jar = 2,
	Module = 3,
	Source = 4,
}

pub(super) struct LauncherHelper(JClass);

impl LauncherHelper {
	const CLASS_NAME: &'static str = "sun/launcher/LauncherHelper";

	pub fn new(env: JniEnv) -> Result<Self> {
		Ok(LauncherHelper(env.find_class(Self::CLASS_NAME)?))
	}

	pub fn check_and_load_main(
		&self,
		env: JniEnv,
		use_stderr: bool,
		mode: LaunchMode,
		target: String,
	) -> Result<JClass> {
		let check_and_load_main = env.get_static_method_id(
			self.0,
			"checkAndLoadMain",
			"(ZILjava/lang/String;)Ljava/lang/Class;",
		)?;

		let target = env.new_string_utf(target)?;

		let main_class_obj = env.call_static_object_method(
			self.0,
			check_and_load_main,
			[
				JValue::from(use_stderr),
				JValue::from(mode as jint),
				JValue::from(target),
			],
		)?;

		if main_class_obj.is_null() {
			return Err(Error::Jni(JniError::Unknown));
		}

		let raw = main_class_obj.raw();
		let main_class = unsafe { JClass::from_raw(raw as _) };

		Ok(main_class)
	}

	/// Call `sun.launcher.LauncherHelper#showSettings` with the given `opt` string.
	pub fn show_settings(
		&self,
		env: JniEnv,
		use_stderr: bool,
		opt: &str,
		initial_heap_size: Option<ByteSize>,
		max_heap_size: Option<ByteSize>,
		stack_size: Option<ByteSize>,
	) -> Result<()> {
		let method =
			env.get_static_method_id(self.0, "showSettings", "(ZLjava/lang/String;JJJ)V")?;
		let opt_string = env.new_string_utf(opt)?;
		env.call_static_void_method(
			self.0,
			method,
			[
				JValue::Boolean(use_stderr),
				JValue::Object(opt_string.into()),
				JValue::Long(initial_heap_size.map_or(0, |size| size.0 as jlong)),
				JValue::Long(max_heap_size.map_or(0, |size| size.0 as jlong)),
				JValue::Long(stack_size.map_or(0, |size| size.0 as jlong)),
			],
		)?;

		Ok(())
	}
}
