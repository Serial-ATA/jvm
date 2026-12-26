use crate::options::ModulePatches;

use std::sync::{Mutex, MutexGuard, OnceLock};

mod entry;
pub use entry::Module;

mod package;
pub use package::{Package, PackageExportType};

mod set;
pub use set::ModuleSet;

static PATCHES: OnceLock<ModulePatches> = OnceLock::new();

pub(crate) fn set_patches(patches: ModulePatches) {
	PATCHES.set(patches).expect("should be called once");
}

pub(crate) fn patches() -> &'static ModulePatches {
	PATCHES.get_or_init(|| ModulePatches::default())
}

static MODULE_LOCK: Mutex<()> = Mutex::new(());

#[expect(dead_code)] // Never actually need to use the guard
pub struct ModuleLockGuard(MutexGuard<'static, ()>);

/// Run the provided function while holding the [`ModuleLockGuard`]
///
/// This is the only way to interact with the module system.
pub fn with_module_lock<F, T>(f: F) -> T
where
	F: FnOnce(&ModuleLockGuard) -> T,
{
	let _guard = MODULE_LOCK.lock().unwrap();
	f(&ModuleLockGuard(_guard))
}
