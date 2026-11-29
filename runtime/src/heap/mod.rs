use std::sync::OnceLock;

use common::size::Unit;

/// The initial Java heap size
///
/// Controlled with `-Xms`
pub(crate) static INITIAL_HEAP_SIZE: OnceLock<usize> = OnceLock::new();
/// The maximum Java heap size
///
/// Controlled with `-Xmx`
pub(crate) static MAX_HEAP_SIZE: OnceLock<usize> = OnceLock::new();

/// Ensure that the heap constants are initialized
pub(crate) fn ensure_initialized() {
	// TODO: Should actually estimate based on the system resources
	let _ = INITIAL_HEAP_SIZE.set(8 * Unit::Megabytes.scale());
	let _ = MAX_HEAP_SIZE.set(16 * Unit::Gigabytes.scale());
}

/// The number of bytes allocated for the heap
pub(crate) fn capacity() -> usize {
	// TODO: actual heap things
	*INITIAL_HEAP_SIZE.get().expect("should be initialized")
}

/// The current number of bytes free on the heap
pub(crate) fn free() -> usize {
	capacity()
}
