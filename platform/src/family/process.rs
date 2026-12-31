use std::ffi::c_int;
use std::sync::OnceLock;

pub type ExitHookFn = extern "C" fn(status: c_int);
pub type AbortHookFn = extern "C" fn();

static ABORT_HOOK: OnceLock<AbortHookFn> = OnceLock::new();

/// Add a hook to run before the process aborts
pub fn set_abort_hook(f: AbortHookFn) {
	ABORT_HOOK
		.set(f)
		.expect("attempted to set abort hook more than once");
}

/// "abort" the VM due to some invalid state
///
/// Hotspot uses the term "abort" for this case, but it'll still cleanly exit
pub fn abort() -> ! {
	if let Some(hook) = ABORT_HOOK.get() {
		hook();
	}

	std::process::exit(1);
}

static EXIT_HOOK: OnceLock<ExitHookFn> = OnceLock::new();

/// Add a hook to run before the process exits
pub fn set_exit_hook(f: ExitHookFn) {
	EXIT_HOOK
		.set(f)
		.expect("attempted to set exit hook more than once");
}

/// Exit the process with the given `code`
pub fn exit(code: i32) -> ! {
	if let Some(hook) = EXIT_HOOK.get() {
		hook(code);
	}

	std::process::exit(code);
}
