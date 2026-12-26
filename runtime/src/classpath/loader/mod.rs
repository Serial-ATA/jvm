mod set;
pub use set::*;

use crate::classpath::{ClassPath, ClassPathEntry};
use crate::modules::{Module, ModuleLockGuard, ModuleSet, Package, with_module_lock};
use crate::native::jvm::strings::StringInterner;
use crate::objects::class::{Class, ClassPtr};
use crate::objects::reference::Reference;
use crate::options::ModulePatches;
use crate::symbols::{Symbol, sym};
use crate::thread::JavaThread;
use crate::thread::exceptions::{Exception, ExceptionKind, Throws, throw};
use crate::{classes, java_call};

use std::cell::SyncUnsafeCell;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::fmt::Debug;
use std::ops::RangeInclusive;
#[cfg(feature = "test-utils")]
use std::sync::atomic::AtomicBool;
use std::sync::{Condvar, LazyLock, Mutex};

use classfile::constant_pool::types::raw as raw_types;
use classfile::{ClassFile, FieldType};
use common::int_types::u1;
use instructions::Operand;

const SUPPORTED_MAJOR_LOWER_BOUND: u1 = 45;
const SUPPORTED_MAJOR_UPPER_BOUND: u1 = 72;
const SUPPORTED_MAJOR_VERSION_RANGE: RangeInclusive<u1> =
	SUPPORTED_MAJOR_LOWER_BOUND..=SUPPORTED_MAJOR_UPPER_BOUND;

struct ClassLoaderFields {
	classes: Mutex<HashMap<Symbol, ClassPtr>>,

	/// The classes in the process of being loaded and their initializing threads
	loading: Mutex<HashMap<Symbol, &'static JavaThread>>,
	loading_condvar: Condvar,

	// TODO: Is there a better way to do this?
	// **BOOTSTRAP ONLY FIELDS**
	/// Keep the java.base module separate from the other modules for bootstrapping. This field is only
	/// valid for the bootstrap loader.
	java_base: SyncUnsafeCell<Option<&'static Module>>,
	/// The boot classpath. This field is only valid for the bootstrap loader.
	boot_class_path: ClassPath,

	// Indicates whether it is safe to create mirrors. This field is only valid for the bootstrap
	// loader, and is only false *very* early in the initialization process, before `ClassLoader::fixup_mirrors()`
	// is called.
	mirrors_available: SyncUnsafeCell<bool>,

	/// Patched module entries from `--patch-module`
	module_patches: ModulePatches,

	// Access to these fields is manually synchronized with the global module mutex
	modules: ModuleSet,
	packages: SyncUnsafeCell<HashMap<Symbol, Package>>,
}

pub enum LoadSlot<'a> {
	/// The class is already loaded
	Loaded(ClassPtr),
	/// The class is ready to be loaded by this thread
	Loading(LoadingGuard<'a>),
}

/// Class loading guard, created by [`ClassLoader::begin_loading()`]
pub enum LoadingGuard<'a> {
	/// The load is unguarded, which is valid when [`ClassLoader::is_parallel_capable()`]
	Unguarded,
	/// The load is guarded
	Guarded {
		loader: &'a ClassLoader,
		name: Symbol,
	},
}

impl Drop for LoadingGuard<'_> {
	fn drop(&mut self) {
		let LoadingGuard::Guarded { loader, name } = self else {
			return; // Nothing to do for parallel loaders
		};

		let ClassLoaderType::Normal(ClassLoaderFields {
			loading,
			loading_condvar,
			..
		}) = &loader.inner
		else {
			return;
		};

		let mut guard = loading.lock().unwrap();
		guard.remove(&name);
		loading_condvar.notify_all();
	}
}

/// The type of a class loader
///
/// A "normal" class loader is a class loader that can actually be used in the traditional sense. Meaning
/// that it keeps track of modules and classes.
///
/// A "hidden" class loader only appears for classes defined with `defineHiddenClass`, where the class
/// is not strongly linked to a class loader. This means that the class loader sort of becomes a marker,
/// and the generated class does not have a real dependency on it. This gives the generated class the
/// ability to be unloaded *before* the loader, which is not possible with a normal class loader.
#[allow(clippy::large_enum_variant)]
enum ClassLoaderType {
	Normal(ClassLoaderFields),
	Hidden,
}

pub struct ClassLoader {
	obj: Reference,

	name: Option<Symbol>,
	name_and_id: Symbol,

	inner: ClassLoaderType,

	/// Used in tests to prevent this loader from loading additional classes
	#[cfg(feature = "test-utils")]
	pub sealed: AtomicBool,
}

impl PartialEq for ClassLoader {
	fn eq(&self, other: &Self) -> bool {
		self.obj == other.obj
	}
}

impl Debug for ClassLoader {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		if self.is_bootstrap() {
			return write!(f, "Bootstrap ClassLoader");
		}

		f.debug_struct("ClassLoader")
			.field("obj", &self.obj)
			.finish_non_exhaustive()
	}
}

impl ClassLoader {
	fn from_obj(obj: Reference) -> Self {
		assert!(!obj.is_null(), "cannot create ClassLoader from null obj");
		assert!(obj.is_instance_of(crate::globals::classes::java_lang_ClassLoader()));

		let (name, name_and_id) = Self::extract_name_and_id(obj);

		Self {
			obj,
			name,
			name_and_id,

			inner: ClassLoaderType::Normal(ClassLoaderFields {
				classes: Mutex::new(HashMap::new()),
				loading: Mutex::new(HashMap::new()),
				loading_condvar: Condvar::new(),

				// Never initialized for non-bootstrap loaders
				java_base: SyncUnsafeCell::new(None),
				boot_class_path: ClassPath::default(),

				mirrors_available: SyncUnsafeCell::new(true),
				module_patches: ModulePatches::default(),
				modules: ModuleSet::new(),
				packages: SyncUnsafeCell::new(HashMap::new()),
			}),

			#[cfg(feature = "test-utils")]
			sealed: AtomicBool::new(false),
		}
	}

	fn new_hidden(obj: Reference) -> Self {
		let (name, name_and_id) = Self::extract_name_and_id(obj);
		Self {
			obj,
			name,
			name_and_id,
			inner: ClassLoaderType::Hidden,

			#[cfg(feature = "test-utils")]
			sealed: AtomicBool::new(false),
		}
	}

	fn extract_name_and_id(obj: Reference) -> (Option<Symbol>, Symbol) {
		let mut name = None;

		let name_obj = classes::java::lang::ClassLoader::name(obj);
		if !name_obj.is_null() {
			let name_str = classes::java::lang::String::extract(name_obj.extract_class());

			if !name_str.is_empty() {
				name = Some(Symbol::intern(name_str));
			}
		}

		let name_and_id_obj = classes::java::lang::ClassLoader::nameAndId(obj);

		let name_and_id;
		if name_and_id_obj.is_null() {
			name_and_id = obj.extract_target_class().name().as_str().replace('/', ".");
		} else {
			name_and_id = classes::java::lang::String::extract(name_and_id_obj.extract_class());
		}

		assert!(!name_and_id.is_empty(), "class loader has no name and id");

		(name, Symbol::intern(name_and_id))
	}
}

// Module locked methods
impl ClassLoader {
	pub fn insert_package_if_absent(&self, _guard: &ModuleLockGuard, package: Package) {
		let ClassLoaderType::Normal(ClassLoaderFields { packages, .. }) = &self.inner else {
			unreachable!("should never be called on hidden classloaders")
		};

		let packages = unsafe { &mut *packages.get() };
		packages.entry(package.name()).or_insert(package);
	}

	pub fn lookup_package(&self, _guard: &ModuleLockGuard, name: Symbol) -> Option<&Package> {
		let ClassLoaderType::Normal(ClassLoaderFields { packages, .. }) = &self.inner else {
			unreachable!("should never be called on hidden classloaders")
		};

		let packages = unsafe { &*packages.get() };
		packages.get(&name)
	}

	pub fn insert_module(&self, _guard: &ModuleLockGuard, module: Module) -> &'static Module {
		let ClassLoaderType::Normal(ClassLoaderFields { modules, .. }) = &self.inner else {
			unreachable!("should never be called on hidden classloaders")
		};

		assert!(
			module.name().is_some(),
			"Attempted to insert an unnamed module using `insert_module`"
		);

		modules.add(_guard, module)
	}

	pub fn lookup_module(&self, _guard: &ModuleLockGuard, name: Symbol) -> Option<&'static Module> {
		let ClassLoaderType::Normal(ClassLoaderFields { modules, .. }) = &self.inner else {
			unreachable!("should never be called on hidden classloaders")
		};

		modules.find(_guard, name)
	}
}

// Bootstrap methods
impl ClassLoader {
	pub fn bootstrap() -> &'static Self {
		static BOOTSTRAP_LOADER: LazyLock<SyncUnsafeCell<ClassLoader>> = LazyLock::new(|| {
			let name_sym = Symbol::intern("bootstrap");

			let loader = ClassLoader {
				obj: Reference::null(),

				name: Some(name_sym),
				name_and_id: name_sym,

				inner: ClassLoaderType::Normal(ClassLoaderFields {
					classes: Mutex::new(HashMap::new()),
					loading: Mutex::new(HashMap::new()),
					loading_condvar: Condvar::new(),

					java_base: SyncUnsafeCell::new(None),
					boot_class_path: ClassPath::default(),
					mirrors_available: SyncUnsafeCell::new(false),
					module_patches: ModulePatches::default(),
					modules: ModuleSet::new(),
					packages: SyncUnsafeCell::new(HashMap::new()),
				}),

				#[cfg(feature = "test-utils")]
				sealed: AtomicBool::new(false),
			};

			SyncUnsafeCell::new(loader)
		});

		unsafe { &*BOOTSTRAP_LOADER.get() }
	}

	pub fn java_base(&self) -> &'static Module {
		assert!(self.is_bootstrap());
		let ClassLoaderType::Normal(ClassLoaderFields { java_base, .. }) = &self.inner else {
			unreachable!("bootloader is not a hidden classloader");
		};

		unsafe { &*java_base.get() }.expect("java.base should be set")
	}

	pub fn set_java_base(&self, new_java_base: Module) {
		let ClassLoaderType::Normal(ClassLoaderFields { java_base, .. }) = &self.inner else {
			unreachable!("bootloader is not a hidden classloader");
		};

		let ptr = java_base.get();
		assert!(
			unsafe { &*ptr }.is_none(),
			"java.base cannot be set more than once"
		);

		unsafe { *ptr = Some(Box::leak(Box::new(new_java_base))) }
	}

	/// Add an entry to the boot classpath
	///
	/// # Panics
	///
	/// Panics if called on a non-bootstrap classloader
	pub fn add_boot_classpath_entry(&self, entry: ClassPathEntry) {
		assert!(self.is_bootstrap());
		let ClassLoaderType::Normal(ClassLoaderFields {
			boot_class_path, ..
		}) = &self.inner
		else {
			unreachable!("bootloader is not a hidden classloader");
		};

		boot_class_path.add_entry(entry);
	}

	pub fn is_bootstrap(&self) -> bool {
		self.obj.is_null()
	}

	/// Stores a copy of the `jdk.internal.loader.BootLoader#UNNAMED_MODULE` field
	///
	/// This is called from `jdk.internal.loader.BootLoader#setBootLoaderUnnamedModule0`, and can
	/// only be set once.
	pub fn set_bootloader_unnamed_module(entry: Module) {
		let bootloader = ClassLoader::bootstrap();
		let ClassLoaderType::Normal(ClassLoaderFields { modules, .. }) = &bootloader.inner else {
			unreachable!("bootloader is not a hidden classloader");
		};

		modules.set_unnamed(entry, bootloader);
	}
}

impl ClassLoader {
	pub(crate) fn lookup_class(&self, name: Symbol) -> Option<ClassPtr> {
		let ClassLoaderType::Normal(ClassLoaderFields { classes, .. }) = &self.inner else {
			unreachable!("should never be called on hidden classloaders")
		};

		let loaded_classes = classes.lock().unwrap();
		loaded_classes.get(&name).copied()
	}

	pub fn unnamed_module(&self) -> &'static Module {
		let ClassLoaderType::Normal(ClassLoaderFields { modules, .. }) = &self.inner else {
			unreachable!("should never be called on hidden classloaders")
		};

		modules.unnamed()
	}
}

impl ClassLoader {
	/// Get the `name` field of the `ClassLoader`, if it has been set
	pub fn name(&self) -> Option<Symbol> {
		self.name
	}

	/// Get the `nameAndId` field of the `ClassLoader`
	///
	/// Unlike [`name`](Self::name), this field is always available.
	///
	/// The format is:
	/// * The loader has a name defined: `'<loader-name>' @<id>`
	/// * The loader has no name defined: `<qualified-class-name> @<id>`
	/// * The loader is built-in: `@<id>` is omitted, as there is only one instance
	pub fn name_and_id(&self) -> Symbol {
		self.name_and_id
	}

	/// Whether the ClassLoader is hidden
	pub fn is_hidden(&self) -> bool {
		matches!(self.inner, ClassLoaderType::Hidden)
	}

	pub fn obj(&self) -> Reference {
		self.obj
	}

	/// Whether the ClassLoader is parallel capable
	pub fn is_parallel_capable(&self) -> bool {
		self.is_bootstrap() || classes::java::lang::ClassLoader::parallelCapable(&self.obj())
	}

	pub fn load(&'static self, name: Symbol) -> Throws<ClassPtr> {
		let loading_guard = match self.begin_loading(name)? {
			LoadSlot::Loaded(ret) => return Throws::Ok(ret),
			LoadSlot::Loading(guard) => guard,
		};

		if self.is_bootstrap() {
			return self.load_bootstrap(loading_guard, name);
		}

		self.load_user_defined(loading_guard, name)
	}

	/// Attempt to get a [`LoadingGuard`] to start class loading
	///
	/// If the class is already loaded, it will be returned
	pub fn begin_loading(&self, name: Symbol) -> Throws<LoadSlot<'_>> {
		if self.is_parallel_capable() {
			// Parallel capable loaders get to skip all the fancy locking
			return Throws::Ok(
				self.lookup_class(name)
					.map_or(LoadSlot::Loading(LoadingGuard::Unguarded), LoadSlot::Loaded),
			);
		}

		let ClassLoaderType::Normal(ClassLoaderFields {
			loading,
			loading_condvar,
			..
		}) = &self.inner
		else {
			unreachable!("should never be called on hidden classloaders")
		};

		let mut loading_guard = loading.lock().unwrap();

		loop {
			if let Some(class) = self.lookup_class(name) {
				// Already loaded, nothing to do
				return Throws::Ok(LoadSlot::Loaded(class));
			}

			match loading_guard.get(&name) {
				// We're trying to recursively load the class? Something weird is going on
				Some(&owner) if owner == JavaThread::current() => {
					throw!(
						@DEFER ClassCircularityError,
						"{}",
						name.as_str().replace('/', ".")
					);
				},
				// Some other thread is loading the class, just wait it out...
				Some(_) => {
					loading_guard = loading_condvar.wait(loading_guard).unwrap();
				},
				// Ready to start loading
				None => {
					loading_guard.insert(name, JavaThread::current());
					return Throws::Ok(LoadSlot::Loading(LoadingGuard::Guarded {
						loader: self,
						name,
					}));
				},
			}
		}
	}

	// https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-5.html#jvms-5.3.1
	fn load_bootstrap(&'static self, guard: LoadingGuard<'_>, name: Symbol) -> Throws<ClassPtr> {
		// First, the Java Virtual Machine determines whether the bootstrap class loader has
		// already been recorded as an initiating loader of a class or interface denoted by N.
		// If so, this class or interface is C, and no class loading or creation is necessary.
		if let Some(ret) = self.lookup_class(name) {
			return Throws::Ok(ret);
		}

		#[cfg(feature = "test-utils")]
		{
			self.assert_not_sealed();
		}

		if name.as_str().starts_with('[') {
			return self.create_array_class(guard, name);
		}

		// Otherwise, the Java Virtual Machine passes the argument N to an invocation of a method on
		// the bootstrap class loader [...] and then [...] create C, via the algorithm of §5.3.5.

		let is_hidden = false; // hidden class derivation is only handled by direct calls to `derive_class`.
		let classref = self.derive_class(guard, name, None, is_hidden)?;

		// TODO:
		// If no purported representation of C is found, the bootstrap class loader throws a ClassNotFoundException.
		// The process of loading and creating C then fails with a NoClassDefFoundError whose cause is the ClassNotFoundException.

		// If a purported representation of C is found, but deriving C from the purported representation fails,
		// then the process of loading and creating C fails for the same reason.

		// Otherwise, the process of loading and creating C succeeds.
		Throws::Ok(classref)
	}

	// https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-5.html#jvms-5.3.2
	fn load_user_defined(&'static self, guard: LoadingGuard<'_>, name: Symbol) -> Throws<ClassPtr> {
		// First, the Java Virtual Machine determines whether L has already been recorded as an initiating loader
		// of a class or interface denoted by N. If so, this class or interface is C, and no class loading or
		// creation is necessary.
		if let Some(ret) = self.lookup_class(name) {
			return Throws::Ok(ret);
		}

		#[cfg(feature = "test-utils")]
		{
			self.assert_not_sealed();
		}

		// Otherwise, the Java Virtual Machine invokes the loadClass method of class ClassLoader on L,
		// passing the name N of a class or interface.

		let name_str = name.as_str();

		// NON-SPEC: Array class loading can *NOT* go through traditional class loading: https://bugs.openjdk.org/browse/JDK-6516909
		if name_str.starts_with('[') {
			return self.create_array_class(guard, name);
		}

		let external_name = name_str.replace('/', ".");
		let external_name_string = StringInterner::intern(external_name);

		let load_class_method = self
			.obj
			.extract_target_class()
			.resolve_method(sym!(loadClass), sym!(String_Class_signature))?;

		let ret = java_call!(
			JavaThread::current(),
			load_class_method,
			Operand::Reference(self.obj()),
			Operand::Reference(Reference::class(external_name_string))
		)?;

		let Some(Operand::Reference(ret)) = ret else {
			throw!(@DEFER InternalError, "Unexpected return value from Classloader#loadClass");
		};

		let class = ret.extract_target_class();
		self.add_class(guard, class)?;

		Throws::Ok(class)
	}

	// Deriving a Class from a class File Representation
	// https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-5.html#jvms-5.3.5
	pub fn derive_class(
		&'static self,
		guard: LoadingGuard<'_>,
		name: Symbol,
		classfile_bytes: Option<&[u1]>,
		is_hidden: bool,
	) -> Throws<ClassPtr> {
		let name_str = name.as_str();
		if name_str.starts_with('[') {
			assert!(!is_hidden);
			return self.create_array_class(guard, name);
		}

		match classfile_bytes {
			Some(classfile_bytes) => {
				self.derive_class_inner(guard, name, name_str, classfile_bytes, is_hidden)
			},
			None => {
				let classfile_bytes = self.search_for_class(name)?;
				self.derive_class_inner(guard, name, name_str, &classfile_bytes, is_hidden)
			},
		}
	}

	/// Attempt to find the class on disk.
	fn search_for_class(&self, name: Symbol) -> Throws<Vec<u1>> {
		assert!(
			self.is_bootstrap(),
			"search is restricted to the bootloader"
		);

		let ClassLoaderType::Normal(ClassLoaderFields {
			boot_class_path, ..
		}) = &self.inner
		else {
			unreachable!("bootloader is not a hidden classloader");
		};

		let mut name = name.as_str().replace('.', "/");
		name.push_str(".class");

		let Some(package_name) = name.rfind('/').map(|i| &name[..i]) else {
			throw!(@DEFER ClassNotFoundException, "{name}");
		};

		let package =
			with_module_lock(|guard| self.lookup_package(guard, Symbol::intern(package_name)));
		let module_name = package
			.and_then(|pkg| pkg.module().name())
			.unwrap_or(sym!(java_base));

		// 1. Search patched modules
		let mut resource = None;
		if let Some(module) = with_module_lock(|guard| self.lookup_module(guard, module_name)) {
			resource = module.patches().and_then(|patch| patch.find(&name));
		}

		// 2. Search the JImage
		if resource.is_none()
			&& crate::classpath::jimage::initialized()
			&& let Some(bytes) =
				crate::classpath::jimage::lookup_vm_resource(module_name.as_str(), &name)
		{
			resource = Some(bytes.into_vec());
		}

		match resource.or_else(|| {
			// 3. Search the boot classpath
			boot_class_path.find_entry(&name)
		}) {
			Some(bytes) => Throws::Ok(bytes),
			None => throw!(@DEFER ClassNotFoundException, "{name}"),
		}
	}

	fn derive_class_inner(
		&'static self,
		guard: LoadingGuard<'_>,
		name: Symbol,
		name_str: &str,
		classfile_bytes: &[u1],
		is_hidden: bool,
	) -> Throws<ClassPtr> {
		// 1. First, the Java Virtual Machine determines whether L has already been recorded
		//    as an initiating loader of a class or interface denoted by N. If so, this derivation
		//    attempt is invalid and derivation throws a LinkageError.

		// 2. Otherwise, the Java Virtual Machine attempts to parse the purported representation.
		//    The purported representation may not in fact be a valid representation of C, so
		//    derivation must detect the following problems:
		let classfile;
		match ClassFile::read_from(&mut &classfile_bytes[..]) {
			Ok(c) => classfile = c,
			Err(e) => {
				//  2.1. If the purported representation is not a ClassFile structure (§4.1, §4.8), derivation
				//       throws a ClassFormatError.
				throw!(@DEFER ClassFormatError, "{e}");
			},
		}

		//  2.2. Otherwise, if the purported representation is not of a supported major or
		//       minor version (§4.1), derivation throws an UnsupportedClassVersionError.
		if !SUPPORTED_MAJOR_VERSION_RANGE.contains(&(classfile.major_version as u1)) {
			throw!(@DEFER UnsupportedClassVersionError,
				"{name_str} has been compiled by a more recent version of the Java Runtime (class file version {}.{}), this version of the Java Runtime only recognizes class file versions up to {}.0",
				classfile.major_version,
				classfile.minor_version,
				SUPPORTED_MAJOR_VERSION_RANGE.end()
			);
		}

		//  2.3. Otherwise, if the purported representation does not actually represent a class or
		//       interface named N, derivation throws a NoClassDefFoundError. This occurs when the
		//       purported representation has either a this_class item which specifies a name other
		//       than N, or an access_flags item which has the ACC_MODULE flag set.
		let Ok(specified_class_name) = classfile
			.constant_pool
			.get::<raw_types::RawClassName>(classfile.this_class)
		else {
			throw!(@DEFER ClassFormatError, "Invalid this class index {} in constant pool in class file", classfile.this_class)
		};
		if name_str.as_bytes() != &*specified_class_name.name || classfile.access_flags.is_module()
		{
			throw!(@DEFER NoClassDefFoundError);
		}

		//  3. If C has a direct superclass, the symbolic reference from C to its direct
		//     superclass is resolved using the algorithm of §5.4.3.1. Note that if C is an interface
		//     it must have Object as its direct superclass, which must already have been loaded.
		//     Only Object has no direct superclass.
		let mut super_class = None;
		let Ok(super_class_name_opt) = classfile.super_class() else {
			throw!(@DEFER ClassFormatError, "Invalid super class index in constant pool in class file")
		};

		if let Some(super_class_name) = super_class_name_opt {
			super_class = Some(self.resolve_super_class(Symbol::intern(&*super_class_name))?);
		}

		// 4. If C has any direct superinterfaces, the symbolic references from C to its direct
		//    superinterfaces are resolved using the algorithm of §5.4.3.1.
		let super_interfaces = classfile
			.super_interfaces()
			.map(|interface_name| {
                match interface_name {
                    Ok(interface_name) => {
                        let sym = Symbol::intern(&*interface_name);
                        self.resolve_interface(sym)
                    }
                    Err(_) => {
                        throw!(@DEFER ClassFormatError, "Interface name has bad constant pool index in class file {name}");
                    }
                }
			})
			.collect::<Throws<Vec<_>>>()?;

		// If no exception is thrown in steps 1-4, then derivation of the class or interface C succeeds.
		// The Java Virtual Machine marks C to have L as its defining loader, records that L is an initiating
		// loader of C (§5.3.4), and creates C in the method area (§2.5.4).

		let class =
			unsafe { Class::new(classfile, super_class, super_interfaces, self, is_hidden)? };
		init_mirror(class);

		// Link the class (§5.4)
		if crate::globals::classes::java_lang_Class_opt().is_some() {
			class.link()?;
		}

		self.add_class(guard, class)?;

		Throws::Ok(class)
	}

	fn resolve_super_class(&'static self, super_class_name: Symbol) -> Throws<ClassPtr> {
		// Any exception that can be thrown as a result of failure of class or interface resolution
		// can be thrown as a result of derivation. In addition, derivation must detect the following problems:

		// TODO:
		//     If any of the superclasses of C is C itself, derivation throws a ClassCircularityError.

		// TODO:
		//     Otherwise, if the class or interface named as the direct superclass of C is in fact an interface
		//     or a final class, derivation throws an IncompatibleClassChangeError.

		// TODO:
		//     Otherwise, if the class named as the direct superclass of C has a PermittedSubclasses attribute (§4.7.31)
		//     and any of the following is true, derivation throws an IncompatibleClassChangeError:

		// TODO:
		//         The superclass is in a different run-time module than C (§5.3.6).

		// TODO:
		//         C does not have its ACC_PUBLIC flag set (§4.1) and the superclass is in a different run-time package than C (§5.3).

		// TODO:
		//         No entry in the classes array of the superclass's PermittedSubclasses attribute refers to a class or interface with the name N.

		// TODO:
		//     Otherwise, if C is a class and some instance method declared in C can override (§5.4.5)
		//     a final instance method declared in a superclass of C, derivation throws an IncompatibleClassChangeError.

		self.load(super_class_name)
	}

	// https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-5.html#jvms-5.4.3.1
	fn resolve_interface(&'static self, name: Symbol) -> Throws<ClassPtr> {
		// To resolve an unresolved symbolic reference from D to a class or interface C denoted by N, the following steps are performed:

		// 1. The defining loader of D is used to load and thereby create a class or interface denoted by N.
		//    This class or interface is C. The details of the process are given in §5.3.
		//
		//     Any exception that can be thrown as a result of failure to load and thereby create C can
		//     thus be thrown as a result of failure of class and interface resolution.
		let interface = self.load(name)?;

		// 2. If C is an array class and its element type is a reference type, then a symbolic reference
		//    to the class or interface representing the element type is resolved by invoking the algorithm in §5.4.3.1 recursively.
		if interface.is_array() {
			let component = &interface.unwrap_array_instance().component;
			if let FieldType::Object(name) = component {
				return self.resolve_interface(Symbol::intern(name));
			}
		}

		// TODO
		// 3. Finally, access control is applied for the access from D to C (§5.4.4).

		Throws::Ok(interface)
	}

	// Creating array classes
	// https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-5.html#jvms-5.3.3
	fn create_array_class(
		&'static self,
		guard: LoadingGuard<'_>,
		descriptor: Symbol,
	) -> Throws<ClassPtr> {
		// The following steps are used to create the array class C denoted by the name N in association with the class loader L.
		// L may be either the bootstrap class loader or a user-defined class loader.

		// First, the Java Virtual Machine determines whether L has already been recorded as an initiating loader of an array class with
		// the same component type as N. If so, this class is C, and no array class creation is necessary.
		if let Some(ret) = self.lookup_class(descriptor) {
			return Throws::Ok(ret);
		}

		// Otherwise, the following steps are performed to create C:
		//
		//     If the component type is a reference type, the algorithm of this section (§5.3) is applied recursively using L in order to load and thereby create the component type of C.
		let descriptor_bytes = descriptor.as_bytes();

		// Just strip '[' until we finally reach the component type.
		//
		// Note that for multidimensional arrays, the component classes are **not** preemptively
		// loaded.
		//
		// So, in the case of `[[Ljava/lang/String;`, only *that* class will be loaded. Not
		// `[Ljava/lang/String;`, unless it is explicitly loaded later on.
		let dimensions = descriptor_bytes
			.iter()
			.copied()
			.take_while(|c| *c == b'[')
			.count();
		assert!(
			dimensions > 0,
			"The descriptor was validated as an array prior"
		);

		//     The Java Virtual Machine creates a new array class with the indicated component type and number of dimensions.

		// (Handled below)

		//     If the component type is a reference type, the Java Virtual Machine marks C to have the defining loader of the component type as its defining loader.
		//     Otherwise, the Java Virtual Machine marks C to have the bootstrap class loader as its defining loader.

		let Ok(component_type) = FieldType::parse(&mut &descriptor_bytes[dimensions..]) else {
			throw!(@DEFER ClassFormatError, "invalid array component");
		};

		let mut array_class = None; // Might need to defer to other loaders
		if component_type.is_primitive() {
			// Only the bootstrap loader can load primitive array classes, defer.
			if !self.is_bootstrap() {
				array_class = Some(Self::bootstrap().load(descriptor)?);
			}
		} else {
			let component_class_name = Symbol::intern(component_type.as_java_type(false));
			let component_class = self.load(component_class_name)?;
			if component_class.loader() != self {
				array_class = Some(component_class.loader().load(descriptor)?);
			}
		}

		let array_class = match array_class {
			Some(class) => class,
			None => {
				let array_class = unsafe { Class::new_array(descriptor, component_type, self)? };
				init_mirror(array_class);
				array_class
			},
		};

		//     In any case, the Java Virtual Machine then records that L is an initiating loader for C (§5.3.4).

		self.add_class(guard, array_class)?;

		// TODO:
		//     If the component type is a reference type, the accessibility of the array class is determined by the accessibility of its component type (§5.4.4).
		//     Otherwise, the array class is accessible to all classes and interfaces.

		Throws::Ok(array_class)
	}

	fn add_class(&self, _guard: LoadingGuard<'_>, class: ClassPtr) -> Throws<()> {
		let ClassLoaderType::Normal(ClassLoaderFields { classes, .. }) = &self.inner else {
			unreachable!("should never be called on hidden classloaders")
		};

		let mut guard = classes.lock().unwrap();
		let entry = guard.entry(class.name());

		if let Entry::Occupied(existing_entry) = &entry {
			if class == *existing_entry.get() {
				return Throws::Ok(());
			}

			return Throws::Exception(self.duplicate_definition_error(class));
		}

		entry.insert_entry(class);

		Throws::Ok(())
	}

	/// Create a "duplicate definition" exception for the given `class`
	pub fn duplicate_definition_error(&self, class: ClassPtr) -> Exception {
		let in_module_of_loader = match class.in_module_of_loader(false, true) {
			Throws::Ok(in_module_of_loader) => in_module_of_loader,
			Throws::Exception(e) => return e,
		};

		Exception::with_message(
			ExceptionKind::LinkageError,
			format!(
				"loader {} attempted duplicate {} definition for {}. ({in_module_of_loader})",
				self.name_and_id,
				class.external_kind(),
				class.external_name(),
			),
		)
	}

	/// Recreate mirrors for all loaded classes
	pub fn fixup_mirrors() -> Throws<()> {
		let bootstrap_loader = ClassLoader::bootstrap();
		let ClassLoaderType::Normal(ClassLoaderFields {
			classes,
			mirrors_available,
			..
		}) = &bootstrap_loader.inner
		else {
			unreachable!("should never be called on hidden classloaders")
		};

		for class in classes.lock().unwrap().values() {
			// SAFETY: The only condition of `set_mirror` is that the class isn't in use yet.
			unsafe {
				class.set_mirror(None);
			}

			// None of these classes have been linked yet
			class.link()?;
		}

		// SAFETY: Very early in initialization, the value of this field is not depended on yet,
		//         nor are there any other threads to access it.
		unsafe {
			*mirrors_available.get() = true;
		}

		Throws::Ok(())
	}

	/// Sets all currently loaded classes to be members of `java.base`
	pub fn fixup_modules(obj: Reference) {
		let bootstrap_loader = ClassLoader::bootstrap();
		let ClassLoaderType::Normal(ClassLoaderFields { classes, .. }) = &bootstrap_loader.inner
		else {
			unreachable!("should never be called on hidden classloaders")
		};

		for class in classes.lock().unwrap().values() {
			class.mirror().set_module(obj);
		}
	}
}

fn init_mirror(class: ClassPtr) {
	// Set the mirror if `java.lang.Class` is loaded
	let class_loaded = crate::globals::classes::java_lang_Class_opt().is_some();
	if !class_loaded {
		// We cannot do anything to this class until a mirror is available.
		return;
	}

	// SAFETY: The only condition of `set_mirror` is that the class isn't in use yet.
	unsafe {
		class.set_mirror(None);
	}
}
