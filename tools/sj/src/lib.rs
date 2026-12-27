mod cli;
mod error;
mod native;

use crate::cli::{HelpFlag, VersionFlag};
use crate::error::{Error, Result};

use std::path::PathBuf;

use jni::error::JniError;
use jni::java_vm::JavaVm;

const USAGE: &str = r"java [OPTIONS] <MAIN_CLASS> [ARGS]...
   or  java [OPTIONS] -jar <JARFILE> [ARGS]...
   or  java [OPTIONS] [--module|-m] <module>[/<mainclass>] [ARGS]...
   or  java [OPTIONS] <sourcefile> [ARGS]...";

const ABOUT: &str = const_format::formatcp!(
	"Serial's JVM - An implementation of the Java SE {} Virtual Machine",
	env!("JAVA_VERSION")
);

const ARGS_NOTICE: &str = r" Arguments following the main class, source file, -jar <jarfile>,
 -m or --module <module>/<mainclass> are passed as the arguments to
 main class.";

const USAGE_STRING: &str = const_format::formatcp!("{ABOUT}\n\nUsage: {USAGE}\n\n{ARGS_NOTICE}");

/// Launch a Java application
///
/// This will create a Java VM and invoke the `static void main(String[])` method in the main class.
///
/// # Returns
///
/// An `Err` indicates something went wrong in the process of setting up the VM, before any Java code
/// actually runs. An `Ok` return does **not** always indicate success.
///
/// The `Ok` value is the exit code for the process. If there is an uncaught exception, it is handled
/// and the exit code is set to 1.
pub fn launch() -> Result<i32> {
	let args = cli::Args::parse()?;

	if let Some(help) = args.help {
		match help {
			HelpFlag::HelpStdout => println!("{USAGE_STRING}"),
			HelpFlag::HelpStderr => eprintln!("{USAGE_STRING}"),
		}

		return Ok(0);
	}

	std::thread::spawn(move || main(args))
		.join()
		.unwrap_or_else(|_| {
			eprintln!("Main thread panicked");
			Ok(1)
		})
}

/// Attempt to find the JDK home from the exe
fn java_home() -> Option<PathBuf> {
	let exe = std::env::current_exe().ok()?;

	let parent = exe
		.parent()
		.filter(|parent| parent.file_name().is_some_and(|name| name == "bin"))?;

	let grandparent = parent.parent()?;
	if !grandparent.join("lib").exists() {
		return None;
	}

	Some(grandparent.to_path_buf())
}

fn main(args: cli::Args) -> Result<i32> {
	fn exit(vm: JavaVm) -> Result<i32> {
		// Detaching the main thread also prints the uncaught exception message if there
		// is one.
		if vm.detach_current_thread().is_err() {
			eprintln!("Error: Could not detach main thread.");
			return Ok(1);
		}
		vm.destroy()?;
		Ok(0)
	}
	macro_rules! handle_error {
		(($vm:expr) $e:expr) => {
			match $e {
				Err(Error::Jni(JniError::ExceptionThrown)) => {
					let _ = exit($vm)?;
					return Ok(1);
				},
				// TODO: Pretty messages?
				// Some other JNI error
				Err(e) => return Err(e),
				Ok(val) => val,
			}
		};
	}

	let assumed_java_home = java_home();

	let (vm, env) = match native::init_java_vm(assumed_java_home, args.options) {
		Ok(val) => val,
		Err(e) => {
			eprintln!("Error: Could not create the Java Virtual Machine.");
			return Err(e);
		},
	};

	let launcher_helper = handle_error!((vm) native::LauncherHelper::new(env));

	if let Some(show_settings_opt) = args.hotspot_options.show_settings {
		handle_error!((vm) launcher_helper.show_settings(env, false, &show_settings_opt, args.hotspot_options.initial_heap, args.hotspot_options.max_heap, args.hotspot_options.stack_size));
	}

	if let Some(version) = args.version {
		let use_stderr;
		let exit;

		match version {
			VersionFlag::PrintStdout => {
				use_stderr = false;
				exit = true;
			},
			VersionFlag::PrintStderr => {
				use_stderr = true;
				exit = true;
			},
			VersionFlag::ShowStdout => {
				use_stderr = false;
				exit = false;
			},
			VersionFlag::ShowStderr => {
				use_stderr = true;
				exit = false;
			},
		}

		handle_error!((vm) native::print_version(env, use_stderr));
		if exit {
			return Ok(0);
		}
	}

	// Load the main class
	let launch_target = args.launch_target.as_ref().expect("launch_target");
	let launch_mode = launch_target.mode();

	let main_class = handle_error!((vm) launcher_helper.check_and_load_main(
		env,
		true,
		launch_mode,
		launch_target.target().to_string(),
	));

	if args.dry_run {
		return Ok(0);
	}

	handle_error!((vm) native::invoke_main_method(env, main_class, &args.args));
	exit(vm)
}
