use super::{Module, ModuleLockGuard};
use crate::classes;
use crate::classpath::loader::ClassLoader;
use crate::objects::reference::Reference;
use crate::symbols::Symbol;

use std::cell::SyncUnsafeCell;
use std::collections::LinkedList;
use std::sync::OnceLock;

use jni::sys::jlong;

/// A list of [`Module`]s, synchronized with the global [module lock]
///
/// [module lock]: crate::modules::with_module_lock
pub struct ModuleSet {
	unnamed: OnceLock<Module>,

	// A list of all currently loaded modules
	//
	// This is a `LinkedList`, as reads will do a lifetime-extension, and are not guarded. We cannot
	// risk a realloc invalidating a reference.
	list: SyncUnsafeCell<LinkedList<Module>>,
}

impl ModuleSet {
	pub fn new() -> Self {
		Self {
			unnamed: OnceLock::new(),
			list: SyncUnsafeCell::new(LinkedList::new()),
		}
	}

	/// Get the unnamed module
	pub fn unnamed(&self) -> &'static Module {
		let module = self.unnamed.get().expect("should be set");

		// SAFETY: All `ModuleSet`s are effectively static, as they and their values only live as long as `loader`
		unsafe { std::mem::transmute::<_, &'static _>(module) }
	}

	/// Set the unnamed module
	///
	/// # Panics
	///
	/// This will panic if called more than once
	pub fn set_unnamed(&self, module: Module, loader: &ClassLoader) {
		self.unnamed.set(module).expect("should be set once");

		// SAFETY: All `ModuleSet`s are effectively static, as they and their values only live as long as `loader`
		let module = unsafe {
			std::mem::transmute::<&Module, &'static Module>(self.unnamed.get_unchecked())
		};
		prep_module(module, loader.obj());
	}

	/// Add a module to the set
	pub fn add(&self, _guard: &ModuleLockGuard, module: Module) -> &'static Module {
		let list = unsafe { &mut *self.list.get() };
		list.push_back(module);

		let module = list.back().unwrap();
		prep_module(module, module.obj().extract_target_class().loader().obj());

		module
	}

	pub fn find(&self, _guard: &ModuleLockGuard, name: Symbol) -> Option<&'static Module> {
		let list = unsafe { &*self.list.get() };
		list.iter().find(|m| m.name() == Some(name))
	}
}

fn prep_module(module: &'static Module, loader: Reference) {
	// Set `Module::loader` field. This gives us access to the packages from `ClassLoader`
	if loader.is_null() {
		module.set_classloader(ClassLoader::bootstrap())
	} else {
		let classloader_ptr = classes::java::lang::ClassLoader::injected_loader_ptr_for(loader)
			.expect("classloader should be initialized");
		module.set_classloader(unsafe { &*classloader_ptr })
	}

	// Store the pointer in the module, to make future lookups cheaper
	classes::java::lang::Module::set_injected_module_ptr_for(
		module.obj(),
		std::ptr::from_ref(module) as jlong,
	);
}
