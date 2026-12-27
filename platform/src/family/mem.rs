use super::imp::mem as imp;

use std::ptr::NonNull;

/// Get the size of a page in bytes
///
/// This shouldn't ever change during execution, so the result is cached after the first call.
pub fn get_page_size() -> usize {
	imp::get_page_size()
}

/// Get a pointer to a read-only allocation
///
/// Useful for cases where we:
///
/// 1. _need_ to return a non-null address
/// 2. Want to segfault if the caller attempts to write to it
pub fn faulty_address() -> NonNull<u8> {
	imp::faulty_address()
}
