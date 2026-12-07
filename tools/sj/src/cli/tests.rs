use crate::cli::{Args, LaunchTarget};

#[test]
fn short_form() {
	let mut args = Args::parse_from(vec![String::from("-m"), String::from("foo")]).unwrap();
	assert_eq!(
		args.launch_target,
		Some(LaunchTarget::Module(String::from("foo")))
	);
}

#[test]
fn long_form_with_equals() {
	let mut args = Args::parse_from(vec![String::from("--module"), String::from("foo")]).unwrap();
	assert_eq!(
		args.launch_target,
		Some(LaunchTarget::Module(String::from("foo")))
	);

	let mut args = Args::parse_from(vec![String::from("--module=foo")]).unwrap();
	assert_eq!(
		args.launch_target,
		Some(LaunchTarget::Module(String::from("foo")))
	);
}

#[test]
fn extra_form() {
	let mut args = Args::parse_from(vec![String::from("-XshowSettings:all")]).unwrap();
	assert_eq!(
		args.hotspot_options.show_settings,
		Some(String::from("-XshowSettings:all"))
	);
}
