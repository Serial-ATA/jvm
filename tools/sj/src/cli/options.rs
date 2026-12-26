use super::{Args, HelpFlag, LaunchTarget, VersionFlag};
use crate::error::Error;

use std::iter::Peekable;
use std::str::FromStr;
use std::sync::LazyLock;

use common::size::ByteSize;

#[derive(Copy, Clone)]
enum OptionStyle {
	Normal,
	/// Long style (e.g., `--module`) with an optional `=`
	LongWithEquals,
	/// Hotspot-style multipart extra options (e.g., `-XshowSettings`/`-XshowSettings:all`/...)
	Multipart,
}

#[derive(Copy, Clone)]
pub struct OptionVariant {
	value: &'static str,
	style: OptionStyle,
}

impl OptionVariant {
	const fn simple(value: &'static str) -> Self {
		Self {
			value,
			style: OptionStyle::Normal,
		}
	}

	const fn long_with_equals(value: &'static str) -> Self {
		Self {
			value,
			style: OptionStyle::LongWithEquals,
		}
	}

	const fn multipart(value: &'static str) -> Self {
		Self {
			value,
			style: OptionStyle::Multipart,
		}
	}

	fn matches(&self, variant: &str) -> bool {
		match self.style {
			OptionStyle::Normal => self.value == variant,
			OptionStyle::LongWithEquals | OptionStyle::Multipart => variant.starts_with(self.value),
		}
	}
}

/// The matched option variant and value
pub struct OptionForm {
	variant: OptionVariant,
	/// The value the matched the variant
	value: String,
}

impl OptionForm {
	/// Attempt to get the value associated with this option
	///
	/// This supports the following forms:
	///
	/// * `-opt value`
	/// * `--opt value`
	/// * `--opt=value`
	fn derive_value(&self, cli_args: &mut Peekable<std::vec::IntoIter<String>>) -> Option<String> {
		match self.variant.style {
			OptionStyle::Normal => {},
			OptionStyle::LongWithEquals => {
				let remainder = self
					.value
					.strip_prefix(self.variant.value)
					.expect("should match");
				if let Some(value) = remainder.strip_prefix('=') {
					return Some(value.to_string());
				}
			},
			OptionStyle::Multipart => unreachable!("should not be called on multipart options"),
		}

		cli_args.next()
	}
}

pub trait CliOption: Send + Sync + 'static {
	/// All possible variants of this flag (long and short)
	fn variants(&self) -> &'static [OptionVariant];

	/// Returns the variable name describing the type of value this flag accepts.
	///
	/// For example, the `--class-path` options has its variable name set to "<class search path of directories and zip/jar files>".
	///
	/// By default, this returns `None`.
	#[expect(unused, reason = "the help string isn't generated yet")]
	fn doc_variable(&self) -> Option<&'static str> {
		None
	}

	/// A short documentation string describing what this flag does
	#[expect(unused, reason = "the help string isn't generated yet")]
	fn doc_short(&self) -> &'static str;

	/// A longer documentation string describing in full detail what this flag does. By default, this
	/// is the same as [`Self::doc_short()`].
	#[expect(unused, reason = "the help string isn't generated yet")]
	fn doc_long(&self) -> &'static str {
		self.doc_short()
	}

	/// Signals that the argument parsing can terminate early. Only used for the help flags.
	fn should_exit(&self) -> bool {
		false
	}

	/// Update the args based on the parsed flag
	///
	/// This has access to the remaining args as well as the variant from [`Self::variants()`] that was used.
	fn act(
		&self,
		form: OptionForm,
		cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error>;
}

pub struct Options {
	options: Vec<Box<dyn CliOption>>,
}

impl Options {
	pub fn find(&self, value: &str) -> Option<(&dyn CliOption, OptionForm)> {
		self.options
			.iter()
			.find_map(|o| {
				o.variants()
					.iter()
					.find(|v| v.matches(value))
					.map(|variant| (&**o, *variant))
			})
			.map(|(opt, variant)| {
				(
					opt,
					OptionForm {
						variant,
						value: value.to_string(),
					},
				)
			})
	}
}

pub static OPTIONS: LazyLock<Options> = LazyLock::new(|| Options {
	options: vec![
		Box::new(HelpStdout),
		Box::new(HelpStderr),
		Box::new(VersionStdout),
		Box::new(VersionStderr),
		Box::new(ShowVersionStdout),
		Box::new(ShowVersionStderr),
		Box::new(ClassPath),
		Box::new(ModulePath),
		Box::new(UpgradeModulePath),
		Box::new(AddModules),
		Box::new(AddExports),
		Box::new(AddOpens),
		Box::new(AddReads),
		Box::new(EnableNativeAccess),
		Box::new(PatchModule),
		Box::new(DryRun),
		Box::new(Jar),
		Box::new(Module),
		// Hotspot-compat stuff
		Box::new(ShowSettings),
		Box::new(StackSize),
		Box::new(InitialHeap),
		Box::new(MaxHeap),
	],
});

pub struct HelpStdout;

impl HelpStdout {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::simple("--help")];
}

impl CliOption for HelpStdout {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_short(&self) -> &'static str {
		"Print this help message to the output stream"
	}

	fn should_exit(&self) -> bool {
		true
	}

	fn act(
		&self,
		_form: OptionForm,
		_cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		args.help = Some(HelpFlag::HelpStdout);
		Ok(())
	}
}

pub struct HelpStderr;

impl HelpStderr {
	const VARIANTS: &'static [OptionVariant] = &[
		OptionVariant::simple("-help"),
		OptionVariant::simple("-h"),
		OptionVariant::simple("-?"),
	];
}

impl CliOption for HelpStderr {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_short(&self) -> &'static str {
		"Print this help message to the error stream"
	}

	fn should_exit(&self) -> bool {
		true
	}

	fn act(
		&self,
		_form: OptionForm,
		_cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		args.help = Some(HelpFlag::HelpStderr);
		Ok(())
	}
}

pub struct ClassPath;

impl ClassPath {
	const VARIANTS: &'static [OptionVariant] = &[
		OptionVariant::long_with_equals("--class-path"),
		OptionVariant::simple("-classpath"),
		OptionVariant::simple("-cp"),
	];
}

impl CliOption for ClassPath {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_variable(&self) -> Option<&'static str> {
		Some("<class search path of directories and zip/jar files>")
	}

	fn doc_short(&self) -> &'static str {
		"The class search path(s)"
	}

	fn doc_long(&self) -> &'static str {
		"The class search path(s) of directories and zip/jar files, semicolon separated"
	}

	fn act(
		&self,
		form: OptionForm,
		cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		let Some(cp) = form.derive_value(cli_args) else {
			return Err(Error::MissingClasspath(form.value));
		};

		args.options.set_classpath(cp);
		Ok(())
	}
}

/// Shared between all the various `k=v` module options (e.g., `--module-path=foo`)
///
/// The CLI allows for shortened formats (e.g., `-p` vs `--module-path`) as well as dropping the `=`.
/// This just normalizes the commands into their full format to make things easy for the VM to re-parse.
fn handle_module_path_spec_opt(
	normalized_variant: &str,
	form: OptionForm,
	cli_args: &mut Peekable<std::vec::IntoIter<String>>,
	args: &mut Args,
) -> Result<(), Error> {
	let Some(path) = form.derive_value(cli_args) else {
		return Err(Error::MissingModulePath(form.value));
	};

	// Just normalizing the variants to `--module-path`
	args.options
		.extra_args
		.push(format!("{normalized_variant}={path}"));
	Ok(())
}

pub struct ModulePath;

impl ModulePath {
	const VARIANTS: &'static [OptionVariant] = &[
		OptionVariant::long_with_equals("--module-path"),
		OptionVariant::simple("-p"),
	];
}

impl CliOption for ModulePath {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_variable(&self) -> Option<&'static str> {
		Some("<module path>")
	}

	fn doc_short(&self) -> &'static str {
		"The module search path(s)"
	}

	fn doc_long(&self) -> &'static str {
		"Path(s) of exploded-module directories and zip/jar files, semicolon separated"
	}

	fn act(
		&self,
		form: OptionForm,
		cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		handle_module_path_spec_opt(self.variants()[0].value, form, cli_args, args)
	}
}

pub struct UpgradeModulePath;

impl UpgradeModulePath {
	const VARIANTS: &'static [OptionVariant] =
		&[OptionVariant::long_with_equals("--upgrade-module-path")];
}

impl CliOption for UpgradeModulePath {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_variable(&self) -> Option<&'static str> {
		Some("<module path>")
	}

	fn doc_short(&self) -> &'static str {
		"The module search path(s)"
	}

	fn doc_long(&self) -> &'static str {
		"Path(s) of exploded-module directories and zip/jar files, semicolon separated"
	}

	fn act(
		&self,
		form: OptionForm,
		cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		handle_module_path_spec_opt(self.variants()[0].value, form, cli_args, args)
	}
}

pub struct AddModules;

impl AddModules {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::long_with_equals("--add-modules")];
}

impl CliOption for AddModules {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_variable(&self) -> Option<&'static str> {
		Some("<module path>")
	}

	fn doc_short(&self) -> &'static str {
		""
	}

	fn act(
		&self,
		form: OptionForm,
		cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		handle_module_path_spec_opt(self.variants()[0].value, form, cli_args, args)
	}
}

pub struct AddExports;

impl AddExports {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::long_with_equals("--add-exports")];
}

impl CliOption for AddExports {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_variable(&self) -> Option<&'static str> {
		Some("<module path>")
	}

	fn doc_short(&self) -> &'static str {
		""
	}

	fn act(
		&self,
		form: OptionForm,
		cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		handle_module_path_spec_opt(self.variants()[0].value, form, cli_args, args)
	}
}

pub struct AddOpens;

impl AddOpens {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::long_with_equals("--add-opens")];
}

impl CliOption for AddOpens {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_variable(&self) -> Option<&'static str> {
		Some("<module path>")
	}

	fn doc_short(&self) -> &'static str {
		""
	}

	fn act(
		&self,
		form: OptionForm,
		cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		handle_module_path_spec_opt(self.variants()[0].value, form, cli_args, args)
	}
}

pub struct AddReads;

impl AddReads {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::long_with_equals("--add-reads")];
}

impl CliOption for AddReads {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_variable(&self) -> Option<&'static str> {
		Some("<module path>")
	}

	fn doc_short(&self) -> &'static str {
		""
	}

	fn act(
		&self,
		form: OptionForm,
		cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		handle_module_path_spec_opt(self.variants()[0].value, form, cli_args, args)
	}
}

pub struct EnableNativeAccess;

impl EnableNativeAccess {
	const VARIANTS: &'static [OptionVariant] =
		&[OptionVariant::long_with_equals("--enable-native-access")];
}

impl CliOption for EnableNativeAccess {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_variable(&self) -> Option<&'static str> {
		Some("<module path>")
	}

	fn doc_short(&self) -> &'static str {
		""
	}

	fn act(
		&self,
		form: OptionForm,
		cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		handle_module_path_spec_opt(self.variants()[0].value, form, cli_args, args)
	}
}

pub struct PatchModule;

impl PatchModule {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::long_with_equals("--patch-module")];
}

impl CliOption for PatchModule {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_variable(&self) -> Option<&'static str> {
		Some("<module>=<file>(:<file>)*")
	}

	fn doc_short(&self) -> &'static str {
		""
	}

	fn act(
		&self,
		form: OptionForm,
		cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		handle_module_path_spec_opt(self.variants()[0].value, form, cli_args, args)
	}
}

pub struct VersionStdout;

impl VersionStdout {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::simple("--version")];
}

impl CliOption for VersionStdout {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_short(&self) -> &'static str {
		"Print product version to the output stream and exit"
	}

	fn act(
		&self,
		_form: OptionForm,
		_cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		args.version = Some(VersionFlag::PrintStdout);
		Ok(())
	}
}

pub struct VersionStderr;

impl VersionStderr {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::simple("-version")];
}

impl CliOption for VersionStderr {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_short(&self) -> &'static str {
		"Print product version to the error stream and exit"
	}

	fn act(
		&self,
		_form: OptionForm,
		_cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		args.version = Some(VersionFlag::PrintStderr);
		Ok(())
	}
}

pub struct ShowVersionStdout;

impl ShowVersionStdout {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::simple("--showversion")];
}

impl CliOption for ShowVersionStdout {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_short(&self) -> &'static str {
		"Print product version to the output stream and continue"
	}

	fn act(
		&self,
		_form: OptionForm,
		_cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		args.version = Some(VersionFlag::ShowStdout);
		Ok(())
	}
}

pub struct ShowVersionStderr;

impl ShowVersionStderr {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::simple("-showversion")];
}

impl CliOption for ShowVersionStderr {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_short(&self) -> &'static str {
		"Print product version to the error stream and continue"
	}

	fn act(
		&self,
		_form: OptionForm,
		_cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		args.version = Some(VersionFlag::ShowStderr);
		Ok(())
	}
}

pub struct DryRun;

impl DryRun {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::simple("--dry-run")];
}

impl CliOption for DryRun {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_short(&self) -> &'static str {
		"Create VM and load main class but do not execute main method"
	}

	fn doc_long(&self) -> &'static str {
		r"Create VM and load main class but do not execute main method.
		This is useful for validating the command-line options such as the module system configuration."
	}

	fn act(
		&self,
		_form: OptionForm,
		_cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		args.dry_run = true;
		Ok(())
	}
}

pub struct Jar;

impl Jar {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::simple("-jar")];
}

impl CliOption for Jar {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_short(&self) -> &'static str {
		"The name of the JAR file to execute"
	}

	fn act(
		&self,
		form: OptionForm,
		cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		let Some(jar_file) = form.derive_value(cli_args) else {
			return Err(Error::MissingJar(form.value));
		};

		args.launch_target = Some(LaunchTarget::Jar(jar_file));
		Ok(())
	}
}

pub struct Module;

impl Module {
	const VARIANTS: &'static [OptionVariant] = &[
		OptionVariant::long_with_equals("--module"),
		OptionVariant::simple("-m"),
	];
}

impl CliOption for Module {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_short(&self) -> &'static str {
		"The name of the module to execute"
	}

	fn act(
		&self,
		form: OptionForm,
		cli_args: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		let Some(module_name) = form.derive_value(cli_args) else {
			return Err(Error::MissingModuleName(form.value));
		};

		args.launch_target = Some(LaunchTarget::Module(module_name));
		Ok(())
	}
}

pub struct ShowSettings;

impl ShowSettings {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::multipart("-XshowSettings")];
}

impl CliOption for ShowSettings {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_short(&self) -> &'static str {
		"Show settings and continue"
	}

	fn act(
		&self,
		form: OptionForm,
		_: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		args.hotspot_options.show_settings = Some(form.value);
		Ok(())
	}
}

pub struct StackSize;

impl StackSize {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::multipart("-Xss")];
}

impl CliOption for StackSize {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_short(&self) -> &'static str {
		"Set the Java thread stack size"
	}

	fn act(
		&self,
		form: OptionForm,
		_: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		args.hotspot_options.stack_size = parse_size(form.value.strip_prefix("-Xss").unwrap());
		args.options.extra_args.push(form.value); // Need to pass it along to the VM...
		Ok(())
	}
}

pub struct InitialHeap;

impl InitialHeap {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::multipart("-Xms")];
}

impl CliOption for InitialHeap {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_short(&self) -> &'static str {
		"Set the minimum and initial Java heap size"
	}

	fn act(
		&self,
		form: OptionForm,
		_: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		args.hotspot_options.initial_heap = parse_size(form.value.strip_prefix("-Xms").unwrap());
		args.options.extra_args.push(form.value); // Need to pass it along to the VM...
		Ok(())
	}
}

pub struct MaxHeap;

impl MaxHeap {
	const VARIANTS: &'static [OptionVariant] = &[OptionVariant::multipart("-Xmx")];
}

impl CliOption for MaxHeap {
	fn variants(&self) -> &'static [OptionVariant] {
		Self::VARIANTS
	}

	fn doc_short(&self) -> &'static str {
		"Set the maximum Java heap size"
	}

	fn act(
		&self,
		form: OptionForm,
		_: &mut Peekable<std::vec::IntoIter<String>>,
		args: &mut Args,
	) -> Result<(), Error> {
		args.hotspot_options.max_heap = parse_size(form.value.strip_prefix("-Xmx").unwrap());
		args.options.extra_args.push(form.value); // Need to pass it along to the VM...
		Ok(())
	}
}

fn parse_size(s: &str) -> Option<ByteSize> {
	// Don't actually need to handle errors here. We just need the value as a hint for the launcher.
	// The VM will yell at us later if the value ends up being bad.
	ByteSize::from_str(s).ok()
}
