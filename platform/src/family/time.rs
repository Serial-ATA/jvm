#[cfg(target_family = "unix")]
use super::unix::time as imp;
#[cfg(target_family = "windows")]
use super::windows::time as imp;
use std::sync::LazyLock;
use std::time::Instant;

static EPOCH: LazyLock<Instant> = LazyLock::new(Instant::now);

/// Initialize the timer
///
/// NOTE: This must be called before using any of the other function in this module
pub fn init() {
	LazyLock::force(&EPOCH);
}

/// The amount of time that has elapsed since [initialization](init)
///
/// NOTE: The returned value is scaled by [`resolution()`]
pub fn elapsed() -> u64 {
	let now = Instant::now();
	now.duration_since(*EPOCH)
		.as_nanos()
		.saturating_cast::<u64>()
}

/// The resolution (ticks per second) of the counter
pub fn resolution() -> u64 {
	imp::resolution()
}
