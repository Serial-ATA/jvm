use crate::classes;
use crate::native::jni::JniEnvExt;
use crate::native::jni::references::JObjectExt;
use crate::objects::reference::Reference;
use crate::symbols::Symbol;
use crate::thread::exceptions::{handle_exception, throw_with_ret};

use std::sync::OnceLock;

use jni::env::JniEnv;
use jni::objects::{JClass, JObject};
use jni::sys::jboolean;
use native_macros::jni_call;

#[derive(Debug, Default)]
pub(crate) struct Assertions {
	pub user_default: bool,
	pub system_default: bool,
	pub classes: Box<[(Symbol, bool)]>,
	pub packages: Box<[(Symbol, bool)]>,
}

impl Assertions {
	/// Apply the assertion options globally
	///
	/// # Panics
	///
	/// Panics if called more than once
	pub(crate) fn apply(self) {
		ASSERTIONS.set(self).expect("should only be set once");
	}
}

static ASSERTIONS: OnceLock<Assertions> = OnceLock::new();

fn assertions() -> &'static Assertions {
	ASSERTIONS.get().expect("should be set")
}

#[jni_call]
pub extern "C" fn JVM_DesiredAssertionStatus(
	env: JniEnv,
	_unused: JClass,
	class: JClass,
) -> jboolean {
	let thread = unsafe { env.thread() };

	let class = unsafe { class.to_reference() }.expect("invalid class reference");

	let mirror = class.extract_mirror();
	let target_class = mirror.target_class();

	let system_class = target_class.loader().is_bootstrap();

	let assertions = assertions();

	// First pass: match class names
	let target_name = target_class.name();
	for (class_name, enabled) in assertions.classes.iter().copied() {
		if class_name == target_name {
			return enabled;
		}
	}

	// Second pass: match the most specific package name
	let target_package = match target_class.package_name() {
		Ok(target_package) => target_package,
		Err(e) => {
			throw_with_ret!(false, thread, InternalError, "{e}");
		},
	};

	if let Some(target_package) = target_package {
		let mut target_package_str = target_package.as_str();

		loop {
			let Some((next_target_package_str, package)) = target_package_str.rsplit_once('/')
			else {
				break;
			};

			for (package_name, enabled) in assertions.packages.iter().copied() {
				if package == package_name.as_str() {
					return enabled;
				}
			}

			target_package_str = next_target_package_str
		}
	}

	if system_class {
		assertions.system_default
	} else {
		assertions.user_default
	}
}

#[jni_call]
pub extern "C" fn JVM_AssertionStatusDirectives(env: JniEnv, _unused: JClass) -> JObject {
	let thread = unsafe { env.thread() };
	let directives = handle_exception!(
		JObject::null(),
		thread,
		classes::java::lang::AssertionStatusDirectives::new(assertions())
	);

	thread
		.jni_refs()
		.allocate_wrapped(Reference::class(directives))
}
