pub fn libjvm_path() -> Option<PathBuf> {
	unimplemented!("Windows libjvm loading");
}

pub fn java_library_path() -> String {
	unimplemented!("Windows java.library.path loading");
}

pub fn boot_library_path(libjvm_path: &Path) -> Option<PathBuf> {
	unimplemented!("Windows sun.boot.library.path loading");
}

pub fn java_home(boot_library_path: &Path) -> Option<PathBuf> {
	unimplemented!("Windows java.home loading");
}

pub fn page_size() -> usize {
	unimplemented!("Windows page size check");
}
