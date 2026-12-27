use std::ptr::NonNull;
use std::sync::LazyLock;

use common::sync::ForceSendSync;

pub fn get_page_size() -> usize {
	static SIZE: LazyLock<usize> =
		LazyLock::new(|| unsafe { libc::sysconf(libc::_SC_PAGESIZE) as usize });
	*SIZE
}

pub fn faulty_address() -> NonNull<u8> {
	static ADDR: LazyLock<ForceSendSync<NonNull<u8>>> = LazyLock::new(|| {
		let size = get_page_size();

		unsafe {
			let addr = libc::mmap(
				std::ptr::null_mut(),
				size,
				libc::PROT_READ,
				libc::MAP_PRIVATE | libc::MAP_NORESERVE | libc::MAP_ANONYMOUS,
				-1,
				0,
			);
			assert_ne!(addr, libc::MAP_FAILED, "mmap failed");

			ForceSendSync(NonNull::new(addr as *mut u8).expect("mmap failed"))
		}
	});
	ADDR.0
}
