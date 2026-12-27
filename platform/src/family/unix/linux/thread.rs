use std::ascii::Char;
use std::ffi::{CStr, CString};

pub fn rename(name: &str) {
	/// The maximum name byte length
	const NAME_MAX: usize = 15;

	let name_c = if name.len() > NAME_MAX {
		// Like HotSpot, we'll strip out the middle of the name. e.g., "DispatcherWorkerThread21"
		// would be truncated to "Dispatc..read21"

		let Some((start, rest)) = name.split_at_checked(6) else {
			return;
		};

		let Some((_, end)) = name.split_at_checked(rest.len() - 6) else {
			return;
		};

		CString::new(format!("{start}..{end}"))
	} else {
		CString::new(name)
	};

	let Ok(name_c) = name_c else {
		return; // Some garbage input, just ignore it...
	};

	assert_eq!(
		unsafe { libc::prctl(libc::PR_SET_NAME, name_c.as_ptr()) },
		0,
		"prctl(PR_SET_NAME) failed"
	)
}
