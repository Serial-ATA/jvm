use super::imp::thread as imp;

/// Attempt to rename the current thread to `name`
pub fn rename(name: &str) {
	imp::rename(name);
}
