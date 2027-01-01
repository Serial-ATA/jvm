mod options;
#[cfg(test)]
mod tests;

use crate::error::Error;
use crate::native::LaunchMode;

use std::env::VarError;
use std::path::Path;

use common::size::ByteSize;
use jni::version::JniVersion;

const JAVA_OPTIONS_ENV: &str = "_JAVA_OPTIONS";

pub enum HelpFlag {
	HelpStdout,
	HelpStderr,
}

pub enum VersionFlag {
	PrintStdout,
	PrintStderr,
	ShowStdout,
	ShowStderr,
}

#[derive(PartialEq, Eq, Debug)]
pub enum LaunchTarget {
	Class(String),
	Jar(String),
	Source,
	Module(String),
}

impl LaunchTarget {
	pub fn mode(&self) -> LaunchMode {
		match self {
			LaunchTarget::Class(_) => LaunchMode::Class,
			LaunchTarget::Jar(_) => LaunchMode::Jar,
			LaunchTarget::Module(_) => LaunchMode::Module,
			LaunchTarget::Source => LaunchMode::Source,
		}
	}

	pub fn target(&self) -> &str {
		match self {
			LaunchTarget::Class(target)
			| LaunchTarget::Jar(target)
			| LaunchTarget::Module(target) => target.as_str(),
			// Special case for source targets, delegate to `SourceLauncher`
			LaunchTarget::Source => "jdk.compiler/com.sun.tools.javac.launcher.SourceLauncher",
		}
	}
}

/// Hotspot-style options
#[derive(Debug, Default)]
pub struct HotspotOptions {
	/// -XshowSettings
	pub show_settings: Option<String>,
	/// -Xss
	pub stack_size: Option<ByteSize>,
	/// -Xms
	pub initial_heap: Option<ByteSize>,
	/// -Xmx
	pub max_heap: Option<ByteSize>,
}

#[derive(Default)]
pub struct Args {
	pub help: Option<HelpFlag>,
	pub version: Option<VersionFlag>,
	pub dry_run: bool,
	pub options: JVMOptions,
	pub hotspot_options: HotspotOptions,
	pub launch_target: Option<LaunchTarget>,
	pub args: Vec<String>,
}

impl Args {
	fn load_from_env(&mut self) -> Result<(), Error> {
		fn handle_var_error(res: Result<String, VarError>) -> Result<Option<String>, Error> {
			match res {
				Ok(s) => Ok(Some(s)),
				Err(VarError::NotPresent) => Ok(None),
				Err(VarError::NotUnicode(_)) => Err(Error::NonUtf8Path),
			}
		}

		if let Some(classpath) = handle_var_error(std::env::var("CLASSPATH"))? {
			self.options.set_classpath(classpath);
		}

		Ok(())
	}

	pub fn parse() -> Result<Self, Error> {
		let cli_args_raw = std::env::args().skip(1).collect::<Vec<_>>();
		Self::parse_from(cli_args_raw)
	}

	fn parse_from(args: Vec<String>) -> Result<Self, Error> {
		let mut cli_args = args.into_iter().peekable();

		if let Ok(_java_options) = std::env::var(JAVA_OPTIONS_ENV) {
			// TODO: Actually load _JAVA_OPTIONS env
		}

		let mut args = Args::default();

		// Load the env vars first, then any CLI args can overwrite them
		args.load_from_env()?;

		while let Some(arg) = cli_args.peek() {
			if !arg.starts_with('-') {
				break;
			}

			let arg = cli_args.next().unwrap();

			if arg.starts_with("-D") {
				args.options.add_system_property(arg);
				continue;
			}

			let Some((opt, variant)) = options::OPTIONS.find(&arg) else {
				args.options.extra_args.push(arg);
				continue;
			};

			opt.act(variant, &mut cli_args, &mut args)?;

			if opt.should_exit() {
				break;
			}
		}

		match &mut args.launch_target {
			Some(LaunchTarget::Jar(jar_name)) => {
				args.options.append_classpath(jar_name);
			},
			Some(LaunchTarget::Module(mod_name)) => {
				args.options
					.add_system_property(format!("-Djdk.module.main={mod_name}"));
			},
			None => {
				if args.options.specified_classpath.is_none() {
					args.options.set_classpath(String::from("."));
				}

				let Some(target) = cli_args.peek() else {
					if args.help.is_none() && args.version.is_none() {
						args.help = Some(HelpFlag::HelpStdout);
					}

					return Ok(args);
				};

				let target_path = Path::new(target);
				if target_path.exists() && target_path.extension().is_some_and(|ext| ext == "java")
				{
					args.options
						.add_system_property("-Dsun.java.launcher.mode=source");
					args.options
						.add_system_property("--add-modules=ALL-DEFAULT");

					// Keep `target` in `cli_args` so it gets passed to `SourceLauncher`, see `LaunchTarget::target()`
					args.launch_target = Some(LaunchTarget::Source);
				} else {
					// Otherwise, for class targets we can consume it
					let target = cli_args.next().expect("should exist");
					args.launch_target = Some(LaunchTarget::Class(target));
				}
			},
			_ => {},
		}

		let classpath = args.options.specified_classpath.as_deref().unwrap_or(".");
		args.options
			.add_system_property(format!("-Djava.class.path={classpath}"));

		// Everything else goes to the program
		args.args = cli_args.collect();

		Ok(args)
	}
}

#[derive(Debug, Default)]
pub struct JVMOptions {
	specified_classpath: Option<String>,
	system_properties: Option<Vec<String>>,
	extra_args: Vec<String>,
}

impl JVMOptions {
	fn set_classpath(&mut self, classpath: String) {
		self.specified_classpath = Some(classpath);
	}

	fn append_classpath(&mut self, classpath: &str) {
		if let Some(specified_classpath) = self.specified_classpath.as_mut() {
			*specified_classpath = format!("{specified_classpath}:{classpath}");
			return;
		}

		self.specified_classpath = Some(classpath.to_string());
	}

	fn add_system_property(&mut self, property: impl Into<String>) {
		match self.system_properties.as_mut() {
			Some(system_props) => system_props.push(property.into()),
			None => {
				self.system_properties = Some(vec![property.into()]);
			},
		}
	}
}

impl Into<jni::java_vm::VmInitArgs> for JVMOptions {
	fn into(self) -> jni::java_vm::VmInitArgs {
		jni::java_vm::VmInitArgs::new(JniVersion::LATEST).options(
			self.system_properties
				.unwrap_or_default()
				.into_iter()
				.chain(self.extra_args),
		)
	}
}
