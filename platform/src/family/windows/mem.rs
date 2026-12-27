use std::ptr::NonNull;

pub fn get_page_size() -> usize {
	unimplemented!("Windows::mem::get_page_size")
}

pub fn faulty_address() -> NonNull<u8> {
	unimplemented!("Windows::mem::faulty_address")
}
