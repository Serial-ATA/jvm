pub mod linker;

use std::sync::LazyLock;

cfg_select! {
	target_arch = "x86_64" => {
		mod x86;
		use x86 as imp;
	},
	_ => {
		compile_error!("unsupported architecture");
	},
}

/// Get the CPU feature string
pub fn cpu_features() -> String {
	static FEATURES: LazyLock<String> = LazyLock::new(imp::cpu_features);
	FEATURES.clone()
}
