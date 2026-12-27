mod error;
pub mod flags;
pub mod logging;
#[cfg(test)]
mod tests;

use crate::classpath::loader::ClassLoader;
use crate::classpath::{ClassPath, ClassPathEntry};
use crate::heap::{INITIAL_HEAP_SIZE, MAX_HEAP_SIZE};
use crate::native::jvm::assertions::Assertions;
use crate::native::jvm::system::SYSTEM_PROPERTIES;
use crate::native::jvm::vm::PREVIEW_ENABLED;
use crate::options::error::{OptionsError, SizeTarget};
use crate::options::flags::BooleanFlag;
use crate::options::logging::LogOptionsBuilder;
use crate::symbols::{Symbol, sym};

use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_int, c_void};
use std::mem;
use std::str::FromStr;
use std::sync::OnceLock;

use ::jni::java_vm::{AbortHookFn, ExitHookFn, VFPrintFHookFn};
use ::jni::sys::JavaVMInitArgs;
use common::size::ByteSize;

unsafe extern "C" fn vfprintf_default(_stream: *mut c_void, _format: *const c_char, _: ...) {
	todo!("vfprintf")
}

extern "C" fn exit_default(_status: c_int) {
	todo!("exit_default")
}

extern "C" fn abort_default() {
	todo!("abort_default")
}

pub struct Hooks {
	vfprintf: VFPrintFHookFn,
	exit: ExitHookFn,
	abort: AbortHookFn,
}

impl Default for Hooks {
	fn default() -> Self {
		Self {
			vfprintf: vfprintf_default,
			exit: exit_default,
			abort: abort_default,
		}
	}
}

#[derive(Copy, Clone, Default, Debug, PartialEq, Eq)]
pub enum Verbosity {
	#[default]
	Class,
	Module,
	Gc,
	Jni,
}

/// A module patch, set from `--patch-module`
#[derive(Debug)]
pub struct ModulePatch {
	module: Symbol,
	path: ClassPath,
}

impl ModulePatch {
	fn new(module: Symbol, path: &str) -> Self {
		let cp = ClassPath::default();
		for entry in path.split(':') {
			cp.add_entry(ClassPathEntry::new(entry));
		}

		Self { module, path: cp }
	}

	/// See [`ClassPath::find_entry()`]
	pub fn find(&self, name: &str) -> Option<Vec<u8>> {
		self.path.find_entry(name)
	}
}

#[derive(Debug, Default)]
pub struct ModulePatches {
	contains_java_base: bool,
	patches: Vec<ModulePatch>,
}

impl ModulePatches {
	fn push(&mut self, module: Symbol, path: &str) -> Result<(), OptionsError> {
		// Duplicates for java.base need to be checked ahead of time. Any other duplicates can be caught
		// later on when the module system initializes
		if module == sym!(java_base) {
			if self.contains_java_base {
				return Err(OptionsError::Generic(String::from(
					"Cannot specify java.base more than once to --patch-module",
				)));
			}

			self.contains_java_base = true;
		}

		let patch = ModulePatch::new(module, path);
		self.patches.push(patch);

		Ok(())
	}

	/// Attempt to find the patch for the given `module`
	pub fn find_module(&self, module: Symbol) -> Option<&ModulePatch> {
		self.patches.iter().find(|patch| patch.module == module)
	}
}

/// A counter for multi-value properties
///
/// Some properties (e.g., those in [`MODULE_OPTION_MAPPINGS`]) can be specified multiple times, but
/// there isn't a way to specify an array of values to the JDK. Instead, we need to create multiple
/// individually numbered properties.
///
/// For example, `--add-reads=foo --add-reads=bar` would map to `-Djdk.module.addreads.0=foo -Djdk.module.addreads.1=bar`.
#[derive(Default)]
struct NumberedProperties(HashMap<&'static str, usize>);

impl NumberedProperties {
	const MAX_PROPERTIES: usize = 1000;

	/// Attempt to get the next property key for `prop`
	fn next(&mut self, prop: &'static str) -> Result<String, OptionsError> {
		let count = self.0.entry(prop).or_default();

		let current = *count;
		if current >= Self::MAX_PROPERTIES {
			return Err(OptionsError::Generic(format!(
				"Failed to create property {prop}.{current}"
			)));
		}

		*count += 1;

		Ok(format!("{prop}.{current}"))
	}
}

#[derive(Default)]
pub struct JvmOptions {
	hooks: Hooks,
	verbosity: Option<Verbosity>,
	pub module_patches: ModulePatches,
}

/// Module CLI options -> system property
const MODULE_OPTION_MAPPINGS: &[(&str, &str)] = &[
	("--add-reads", "jdk.module.addreads"),
	("--add-exports", "jdk.module.addexports"),
	("--add-opens", "jdk.module.addopens"),
	("--add-modules", "jdk.module.addmods"),
	("--enable-native-access", "jdk.module.enable.native.access"),
	(
		"--illegal-native-access",
		"jdk.module.illegal.native.access",
	),
	("--limit-modules", "jdk.module.limitmods"),
	("--module-path", "jdk.module.path"),
	("--upgrade-module-path", "jdk.module.upgrade.path"),
];

const ASSERTIONS_OPTIONS: &[&str] = &["-ea", "-enableassertions", "-da", "-disableassertions"];

const SYSTEM_ASSERTIONS_OPTIONS: &[&str] = &[
	"-esa",
	"-enablesystemassertions",
	"-dsa",
	"-disablesystemassertions",
];

static RAW_VM_ARGS: OnceLock<Box<[String]>> = OnceLock::new();

/// The raw arguments passed the VM during initialization
pub fn raw_vm_args() -> &'static [String] {
	RAW_VM_ARGS.get().expect("should be initialized")
}

impl JvmOptions {
	/// Parse the `JvmOptions` from the user-provided [`JavaVMInitArgs`]
	///
	/// # Safety
	///
	/// The caller must ensure that:
	///
	/// * All provided C strings are valid
	/// * All provided function pointers are valid
	///
	/// # Panics
	///
	/// This will panic if called more than once
	pub unsafe fn load(init: &JavaVMInitArgs) -> Result<Self, OptionsError> {
		let mut hooks = Hooks::default();
		let mut verbosity = None;
		let mut logs = LogOptionsBuilder::default();

		let mut assertions = Assertions::default();
		let mut class_assertions = Vec::new();
		let mut package_assertions = Vec::new();

		let mut module_patches = ModulePatches::default();

		let mut property_counter = NumberedProperties::default();

		let mut raw_args = Vec::with_capacity(init.nOptions as usize);

		// First pass, parsing and handling the special cases
		for pos in 0..init.nOptions as usize {
			let option = unsafe { *init.options.add(pos) };
			let option_string_c = unsafe { CStr::from_ptr(option.optionString) };
			let option_string = option_string_c.to_str()?;

			// Special cases, no value
			match option_string {
				"vfprintf" => {
					hooks.vfprintf =
						unsafe { mem::transmute::<*mut c_void, VFPrintFHookFn>(option.extraInfo) };
					continue;
				},
				"exit" => {
					hooks.exit =
						unsafe { mem::transmute::<*mut c_void, ExitHookFn>(option.extraInfo) };
					continue;
				},
				"abort" => {
					hooks.abort =
						unsafe { mem::transmute::<*mut c_void, AbortHookFn>(option.extraInfo) };
					continue;
				},
				_ if let Some(verbosity_str) = option_string.strip_prefix("-verbose") => {
					verbosity = Some(match verbosity_str.split_once(':') {
						Some((_, target)) => match target {
							"class" => Verbosity::Class,
							"module" => Verbosity::Module,
							"gc" => Verbosity::Gc,
							"jni" => Verbosity::Jni,
							_ => Verbosity::default(),
						},
						None => Verbosity::default(),
					});
				},
				_ => {},
			}

			raw_args.push(option_string.to_string());

			// Setup logging *before* parsing anything else
			if option_string.starts_with("-Xlog") {
				logs.apply_option(logging::LogOption::from_str(option_string)?);
			}
		}

		logs.build().apply();

		let mut system_props_guard = SYSTEM_PROPERTIES.lock().unwrap();
		for option_string in &raw_args {
			let mut opt_split = option_string.splitn(2, '=');
			let key = opt_split.next().unwrap();

			match key {
				"--enable-preview" => {
					let _ = PREVIEW_ENABLED.set(true);
				},
				_ if let Some(target) = key.strip_prefix("--enable-final-field-mutation=") => {
					let key = property_counter.next("jdk.module.enable.final.field.mutation")?;
					system_props_guard.insert(key, target.to_string());
				},
				_ if let Some(behavior) = key.strip_prefix("--illegal-final-field-mutation=") => {
					if !["allow", "warn", "debug", "deny"].contains(&behavior) {
						return Err(OptionsError::UnrecognizedValue(
							"--illegal-final-field-mutation",
							behavior.to_string(),
						));
					}

					system_props_guard.insert(
						String::from("jdk.module.illegal.final.field.mutation"),
						behavior.to_string(),
					);
				},
				_ if let Some(system_prop) = key.strip_prefix("-D") => {
					let val = opt_split.next().unwrap();

					if system_prop == "java.ext.dirs" {
						return Err(OptionsError::Generic(format!(
							"-Djava.ext.dirs={val} is not supported. Use -classpath instead."
						)));
					}

					let key = String::from(system_prop);
					let val = String::from(val);
					system_props_guard.insert(key, val);
				},
				// Module stuff
				"--patch-module" => {
					let val = opt_split.next().unwrap();

					// module=<file>(:<file>)*
					let Some((module, path)) = val.split_once('=') else {
						return Err(OptionsError::Generic(String::from(
							"Missing '=' in --patch-module specification",
						)));
					};

					module_patches.push(Symbol::intern(module), path)?;

					let key = property_counter.next("jdk.module.patch")?;
					system_props_guard.insert(key, val.to_string());
				},
				_ if let Some(module_prop) = MODULE_OPTION_MAPPINGS
					.iter()
					.find_map(|(opt, prop)| (*opt == key).then_some(*prop)) =>
				{
					let val = opt_split.next().unwrap();

					let key = property_counter.next(module_prop)?;
					system_props_guard.insert(key, String::from(val));
				},
				// Assertions stuff
				_ if ASSERTIONS_OPTIONS.contains(&key) => {
					let enable = key.chars().nth(1) == Some('e');

					let mut names = key.split(':').peekable();
					let _ = names.next(); // Skip the option

					if names.peek().is_none() {
						assertions.user_default = enable;
						continue;
					}

					for mut name in names {
						let mut is_package = false;

						// "..." denotes a package name
						if let Some(package_name) = name.strip_suffix("...") {
							name = package_name;
							is_package = true;
						}

						// Normalize the name to the internal format
						let sym = Symbol::intern(name.replace('.', "/"));

						if is_package {
							package_assertions.push((sym, enable));
						} else {
							class_assertions.push((sym, enable));
						}
					}
				},
				_ if SYSTEM_ASSERTIONS_OPTIONS.contains(&key) => {
					let system_default = key.chars().nth(1) == Some('e');
					assertions.system_default = system_default;
				},
				_ if let Some(vm_opt) = option_string.strip_prefix("-XX:") => {
					flags::parse_vm_flag(vm_opt)?;
				},
				// Extra options
				_ if let Some(extra_option) = option_string.strip_prefix("-X") => {
					// Already handled in the first pass
					if extra_option.starts_with("log") {
						continue;
					}

					// -Xbootclasspath/a
					if let Some(cp) = extra_option.strip_prefix("bootclasspath/a:") {
						system_props_guard
							.insert(String::from("jdk.boot.class.path.append"), cp.to_string());

						for entry in cp.split(':') {
							ClassLoader::bootstrap()
								.add_boot_classpath_entry(ClassPathEntry::new(entry));
						}

						continue;
					}

					// -Xss
					if let Some(size) = extra_option.strip_prefix("ss") {
						let size = ByteSize::from_str(size).map_err(|_| {
							OptionsError::InvalidSize(
								SizeTarget::InitialHeap,
								option_string.clone(),
							)
						})?;

						let _ = INITIAL_HEAP_SIZE.set(size.0);
						continue;
					}

					// -Xms
					if let Some(size) = extra_option.strip_prefix("ms") {
						let size = ByteSize::from_str(size).map_err(|_| {
							OptionsError::InvalidSize(
								SizeTarget::InitialHeap,
								option_string.clone(),
							)
						})?;

						let _ = INITIAL_HEAP_SIZE.set(size.0);
						continue;
					}

					// -Xmx
					if let Some(size) = extra_option.strip_prefix("mx") {
						let size = ByteSize::from_str(size).map_err(|_| {
							OptionsError::InvalidSize(SizeTarget::MaxHeap, option_string.clone())
						})?;

						let _ = MAX_HEAP_SIZE.set(size.0);
						continue;
					}
				},
				_ => {
					if !init.ignoreUnrecognized && !BooleanFlag::IgnoreUnrecognizedVMOptions.get() {
						return Err(OptionsError::UnrecognizedOption(key.to_string()));
					}
				},
			}
		}

		assertions.classes = class_assertions.into_boxed_slice();
		assertions.packages = package_assertions.into_boxed_slice();
		assertions.apply();

		RAW_VM_ARGS
			.set(raw_args.into_boxed_slice())
			.expect("should be set once");

		system_props_guard.insert(String::from("java.vm.info"), vm_info_str());

		if BooleanFlag::PrintFlagsFinal.get() {
			flags::print();
		}

		Ok(Self {
			hooks,
			verbosity,
			module_patches,
		})
	}
}

fn vm_info_str() -> String {
	format!(
		"interpreted mode, based on OpenJDK {}",
		env!("TARGET_OPENJDK_TAG")
	)
}
