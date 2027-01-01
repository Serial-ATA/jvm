use crate::native::jvm::system::SYSTEM_PROPERTIES;
use crate::native::jvm::vm::JVM_IsPreviewEnabled;

use std::fs::File;
use std::path::PathBuf;
use std::sync::OnceLock;

use common::int_types::u1;
use jimage::JImage;

static JIMAGE_FILE: OnceLock<Option<JImage>> = OnceLock::new();

/// Whether the JImage both exists and was initialized
pub fn initialized() -> bool {
	JIMAGE_FILE.get().is_some_and(|image| image.is_some())
}

fn jimage() -> Option<&'static JImage> {
	JIMAGE_FILE
		.get_or_init(|| {
			// CLI/JNI options are already parsed at this point
			let mut modules_path;
			{
				let guard = SYSTEM_PROPERTIES.lock().unwrap();

				let java_home = guard
					.get("java.home")
					.expect("JAVA_HOME should be set at this point");

				let modules_path_len = java_home.len()
                + 1 // Separator
                + 3 // "lib"
                + 1 // Separator
                + 7; // "modules"
				modules_path = PathBuf::with_capacity(modules_path_len);
				modules_path.push(java_home);
				modules_path.push("lib");
				modules_path.push("modules");
			}

			if !modules_path.exists() {
				return None;
			}

			// TODO: Error handling
			let mut jimage_file = File::open(modules_path).unwrap();
			Some(JImage::read_from(&mut jimage_file).unwrap())
		})
		.as_ref()
}

/// Attempt to find a resource in the JImage
pub fn lookup_vm_resource(module_name: &str, path: &str) -> Option<Box<[u1]>> {
	if let Some(file) = jimage()
		&& let Some(descriptor) = file.find_resource(module_name, path, JVM_IsPreviewEnabled())
	{
		let uncompressed_data = file.get_resource(descriptor.offset).unwrap(); // TODO: Error handling
		return Some(uncompressed_data);
	}

	None
}

pub fn lookup_vm_options() -> Option<Box<[u1]>> {
	lookup_vm_resource("java.base", "jdk/internal/vm/options")
}
