use super::imp::time as imp;

use std::sync::LazyLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// An anchor to a specific point in time (in this case, VM initialization)
struct TimeAnchor {
	/// The current instant
	instant: Instant,
	/// The current offset from the UNIX Epoch
	unix_offset: Duration,
}

static ANCHOR: LazyLock<TimeAnchor> = LazyLock::new(|| {
	let instant = Instant::now();
	let unix_offset = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.unwrap_or(Duration::ZERO);

	TimeAnchor {
		instant,
		unix_offset,
	}
});

/// Initialize the timer
///
/// NOTE: This must be called before using any of the other function in this module
pub fn init() {
	LazyLock::force(&ANCHOR);
}

/// The amount of time that has elapsed since [initialization](init)
///
/// NOTE: The returned value is scaled by [`resolution()`]
pub fn elapsed() -> Duration {
	let now = Instant::now();
	now.duration_since(ANCHOR.instant)
}

/// The amount of time that has elapsed since the UNIX Epoch
pub fn now() -> Duration {
	ANCHOR.unix_offset.saturating_add(elapsed())
}

/// The resolution (ticks per second) of the counter
pub fn resolution() -> u64 {
	imp::resolution()
}
