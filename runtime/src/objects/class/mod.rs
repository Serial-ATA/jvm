mod ptr;
pub use ptr::ClassPtr;

mod spec;
pub mod vtable;

pub use spec::ClassInitializationState;
use spec::InitializationLock;

use super::constant_pool::ConstantPool;
use super::field::Field;
use super::method::Method;
use crate::classpath::loader::ClassLoader;
use crate::error::RuntimeError;
use crate::modules::{Module, Package};
use crate::objects::constant_pool::cp_types;
use crate::objects::instance::array::{PrimitiveArrayInstance, PrimitiveArrayInstanceRef};
use crate::objects::instance::mirror::MirrorInstanceRef;
use crate::symbols::Symbol;
use crate::thread::JavaThread;
use crate::thread::exceptions::{Throws, throw};
use vtable::VTable;

use std::cell::UnsafeCell;
use std::fmt::{Debug, Formatter};
use std::mem::MaybeUninit;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

use byte_slice_cast::AsSliceOf;
use classfile::accessflags::ClassAccessFlags;
use classfile::attribute::resolved::ResolvedBootstrapMethod;
use classfile::attribute::{InnerClass, RuntimeVisibleAnnotations, RuntimeVisibleTypeAnnotations};
use classfile::constant_pool::types::raw as raw_types;
use classfile::{ClassFile, FieldType, MethodInfo};
use common::box_slice;
use common::int_types::{u1, u2};
use jni::sys::jbyte;

/// A cache for miscellaneous fields
#[derive(Default, Debug)]
struct MiscCache {
	/// The index of the name of this class in the constant pool
	class_name_index: u2,
	nest_host: Option<ClassPtr>,
	nest_host_index: Option<u2>,
	array_class_name: Option<Symbol>,
	array_component_name: Option<Symbol>,
	package_name: Option<Option<Symbol>>,
	external_name: Option<Symbol>,
	signature: Option<Symbol>,
	modifier_flags: Option<u2>,
	is_hidden: bool,
}

// TODO: Make more fields private
#[repr(C, align(256))]
pub struct Class {
	// UnsafeCell, since we need to mangle the names of hidden classes *after* they are constructed.
	name: UnsafeCell<Symbol>,
	pub access_flags: ClassAccessFlags,
	loader: &'static ClassLoader,
	pub super_class: Option<ClassPtr>,
	// TODO: Box<[]>
	interfaces: Vec<ClassPtr>,
	misc_cache: UnsafeCell<MiscCache>,
	mirror: UnsafeCell<MaybeUninit<MirrorInstanceRef>>,
	/// A list of all fields, including static. Only ever uninit during field injection.
	fields: UnsafeCell<MaybeUninit<Box<[&'static Field]>>>,
	vtable: UnsafeCell<MaybeUninit<VTable<'static>>>,

	nest_members: Option<Box<[Symbol]>>,
	bootstrap_methods: Option<Box<[ResolvedBootstrapMethod]>>,

	class_ty: UnsafeCell<MaybeUninit<ClassType>>,

	init_lock: Rc<InitializationLock>,

	// Used for fast path, initialization checks are needed for multiple instructions
	initialized: AtomicBool,
}

// SAFETY: Any pointer writes require synchronization
unsafe impl Send for Class {}
unsafe impl Sync for Class {}

impl Debug for Class {
	fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
		f.debug_tuple("Class").field(&self.name().as_str()).finish()
	}
}

impl PartialEq for Class {
	fn eq(&self, other: &Self) -> bool {
		self.name() == other.name() && self.loader == other.loader
	}
}

#[derive(Debug)]
pub enum ClassType {
	Instance(ClassDescriptor),
	Array(ArrayDescriptor),
}

#[derive(Copy, Clone, Debug)]
pub struct EnclosingMethodInfo {
	/// The class of the enclosing method
	pub class: ClassPtr,
	/// The enclosing method, if available
	pub method: Option<&'static Method>,
}

/// Wrapper around [`InnerClass`], with pre-interned name symbols
pub struct InnerClassInfo {
	pub inner_class: Symbol,
	pub outer_class: Option<Symbol>,
	pub inner_class_name: Option<Symbol>,
	pub raw: InnerClass,
}

// TODO: Make more fields private
pub struct ClassDescriptor {
	/// Runtime visible annotations
	annotations: Option<Box<[u1]>>,
	type_annotations: Option<Box<[u1]>>,
	permitted_subclasses: Option<Box<[u2]>>,
	pub source_file_index: Option<u2>,
	pub constant_pool: ConstantPool,
	pub enclosing_method: Option<EnclosingMethodInfo>,
	inner_classes: Option<Box<[InnerClassInfo]>>,
	pub is_record: bool,
	signature: Option<Symbol>,
}

impl ClassDescriptor {
	/// The permitted subclasses (only applicable for `sealed` classes)
	///
	/// This only stores the constant pool indices, the classes are resolved on demand
	pub fn permitted_subclasses(&self) -> Option<&[u2]> {
		self.permitted_subclasses.as_deref()
	}

	pub fn inner_classes(&self) -> Option<&[InnerClassInfo]> {
		self.inner_classes.as_deref()
	}

	/// The signature for generic classes
	pub fn signature(&self) -> Option<Symbol> {
		self.signature
	}
}

impl Debug for ClassDescriptor {
	fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
		let mut debug_struct = f.debug_struct("ClassDescriptor");

		match self.source_file_index {
			Some(idx) => debug_struct.field(
				"source_file",
				&self
					.constant_pool
					.get::<cp_types::ConstantUtf8>(idx)
					.expect("string constants should always be resolved"),
			),
			None => debug_struct.field("source_file", &"None"),
		};

		debug_struct
			.field("enclosing_method", &self.enclosing_method)
			.field("is_record", &self.is_record)
			.finish_non_exhaustive()
	}
}

#[derive(Debug, Clone)]
pub struct ArrayDescriptor {
	pub dimensions: u1,
	pub component: FieldType,
}

impl ArrayDescriptor {
	pub fn is_primitive(&self) -> bool {
		self.component.is_primitive()
	}
}

// Getters
impl Class {
	fn class_ty(&self) -> &'static ClassType {
		// SAFETY: The only way to construct a `Class` is via `Class::new()`, which ensures that the
		//         class type is initialized.
		unsafe { (&*self.class_ty.get()).assume_init_ref() }
	}

	/// Get the name of this class
	///
	/// NOTE: For hidden classes, the name will be mangled
	pub fn name(&self) -> Symbol {
		unsafe { *self.name.get() }
	}

	/// Get a reference to the `ClassLoader` that loaded this class
	pub fn loader(&self) -> &'static ClassLoader {
		self.loader
	}

	/// Get a reference to the constant pool for this class
	///
	/// This returns an `Option`, as array classes do not have an associated constant pool. It is
	/// guaranteed to be present otherwise.
	pub fn constant_pool(&self) -> Option<&'static ConstantPool> {
		match self.class_ty() {
			ClassType::Instance(instance) => Some(&instance.constant_pool),
			_ => None,
		}
	}

	pub fn bootstrap_methods(&self) -> Option<&[ResolvedBootstrapMethod]> {
		self.bootstrap_methods.as_deref()
	}

	/// Get the `VTable` for this class
	///
	/// This is the only way to access the class methods externally.
	#[inline]
	pub fn vtable(&self) -> &'static VTable<'static> {
		// SAFETY: The only way to construct a `Class` is via `Class::new()`, which ensures that the
		//         vtable is initialized.
		unsafe { (&*self.vtable.get()).assume_init_ref() }
	}

	/// Get a list of the interfaces this class implements
	pub fn interfaces(&self) -> &[ClassPtr] {
		self.interfaces.as_slice()
	}

	/// Get the fields for this class
	///
	/// NOTE: This includes the static fields as well.
	///
	/// This is the only way to access the class fields externally.
	pub fn fields(&self) -> impl Iterator<Item = &'static Field> {
		let fields = unsafe { (&*self.fields.get()).assume_init_ref() };
		fields.iter().copied()
	}

	/// Get the instance fields for this class
	///
	/// This is simply [`Class::fields`] with static fields filtered out.
	pub fn instance_fields(&self) -> impl Iterator<Item = &'static Field> {
		self.fields().filter(|field| !field.is_static())
	}

	/// Get the static fields for this class
	pub fn static_fields(&self) -> impl Iterator<Item = &'static Field> {
		self.fields().filter(|field| field.is_static())
	}

	/// The total in-memory size of the static fields
	pub fn size_of_static_fields(&self) -> usize {
		// Every field tracks its offset, so we can just grab the last one
		self.static_fields()
			.last()
			.map_or(0, |field| field.offset() + field.descriptor.size())
	}

	/// The total in-memory size of the non-static fields
	pub fn size_of_instance_fields(&self) -> usize {
		// Every field tracks its offset, so we can just grab the last one
		self.instance_fields()
			.last()
			.map_or(0, |field| field.offset() + field.descriptor.size())
	}

	/// Get the mirror for this class
	///
	/// See [`MirrorInstance`] for information on mirrors.
	///
	/// [`MirrorInstance`]: crate::objects::instance::mirror::MirrorInstance
	pub fn mirror(&self) -> MirrorInstanceRef {
		// SAFETY: The mirror is only uninitialized for a few classes few early in VM initialization
		//         due to them loading *before* `java.lang.Class`. Afterwards, all classes are
		//         guaranteed to have mirrors.
		unsafe { (*self.mirror.get()).assume_init() }
	}

	/// TODO: Document
	pub fn package_name(&self) -> Result<Option<Symbol>, RuntimeError> {
		if let Some(package_name) = unsafe { (*self.misc_cache.get()).package_name } {
			return Ok(package_name);
		}

		let name_str = self.name().as_str();

		if name_str.is_empty() {
			return Err(RuntimeError::BadClassName);
		}

		let Some(end) = name_str.as_bytes().iter().rposition(|c| *c == b'/') else {
			unsafe {
				(*self.misc_cache.get()).package_name = Some(None);
			}

			return Ok(None);
		};

		let mut start_index = 0;

		// Skip over '['
		if name_str.starts_with('[') {
			start_index = name_str
				.as_bytes()
				.iter()
				.take_while(|b| **b == b'[')
				.count();
			if start_index >= name_str.len() {
				return Err(RuntimeError::BadClassName);
			}
		}

		if name_str.as_bytes()[start_index] == b'L' {
			// 'L' is only valid when used in an object array component
			if !self.is_array() {
				return Err(RuntimeError::BadClassName);
			}

			// Skip over 'L'
			start_index += 1;
		}

		if start_index >= end {
			return Err(RuntimeError::BadClassName);
		}

		assert!(
			!name_str[start_index..end].is_empty(),
			"Package name is an empty string"
		);

		let ret = Symbol::intern(&name_str.as_bytes()[start_index..end]);
		unsafe {
			(*self.misc_cache.get()).package_name = Some(Some(ret));
		}

		Ok(Some(ret))
	}

	// TODO: This is expensive, requires locking. Should just be computed when the class is created.
	/// Get a reference to the [`Package`] containing this class, if any
	pub fn package(&self) -> Option<&Package> {
		let package_name = self.package_name().unwrap()?;

		let mut package = None;
		crate::modules::with_module_lock(|guard| {
			package = self.loader().lookup_package(guard, package_name);
		});

		package
	}

	/// Get a reference to the [`Module`] containing this class
	pub fn module(&self) -> &'static Module {
		let bootstrap_loader = ClassLoader::bootstrap();
		if !bootstrap_loader.java_base().has_obj() {
			// Assume we are early in VM initialization, where `java.base` isn't a real module yet.
			// In this case, we can assume that the intended module is `java.base`.
			return bootstrap_loader.java_base();
		}

		match self.package() {
			Some(package) => package.module(),
			None => self.loader().unnamed_module(),
		}
	}

	pub fn source_file_name(&self) -> Option<Symbol> {
		let ClassType::Instance(desc) = self.class_ty() else {
			return None;
		};

		let idx = desc.source_file_index?;

		let file_name_sym = self
			.constant_pool()
			// Already verified this is an instance class
			.unwrap()
			.get::<cp_types::ConstantUtf8>(idx)
			.expect("file name should always resolve");

		Some(file_name_sym)
	}

	/// Wrap the class name as an array
	///
	/// This will, for example:
	///
	/// * Convert `java/lang/Object` to `[Ljava/lang/Object;`
	/// * Convert `[Ljava/lang/Object;` to `[[Ljava/lang/Object;`
	pub fn array_class_name(&self) -> Symbol {
		if let Some(array_class_name) = unsafe { (*self.misc_cache.get()).array_class_name } {
			return array_class_name;
		}

		let ret;
		if self.is_array() {
			let name = format!("[{}", self.name().as_str());
			ret = Symbol::intern(name);
		} else {
			let name = format!("[{}", self.as_signature());
			ret = Symbol::intern(name);
		}

		unsafe {
			(*self.misc_cache.get()).array_class_name = Some(ret);
		}
		ret
	}

	/// Get the name of the component of this array class
	///
	/// # Panics
	///
	/// This will panic if called on a non-array class.
	pub fn array_component_name(&self) -> Symbol {
		if let Some(array_component_name) = unsafe { (*self.misc_cache.get()).array_component_name }
		{
			return array_component_name;
		}

		debug_assert!(
			self.is_array(),
			"This should never be called on non-array classes"
		);

		// Strip off the leading '['
		let mut class_name = &self.name().as_str()[1..];

		let ret;
		match class_name.as_bytes()[0] {
			// Multi-dimensional array
			b'[' => {
				ret = Symbol::intern(class_name);
			},
			// Some object, need to strip the leading 'L' and trailing ';'
			b'L' => {
				class_name = &class_name[1..class_name.len() - 1];
				ret = Symbol::intern(class_name);
			},
			// A primitive type
			_ => {
				debug_assert_eq!(class_name.len(), 1);
				ret = Symbol::intern(class_name);
			},
		}

		unsafe {
			(*self.misc_cache.get()).array_component_name = Some(ret);
		}
		ret
	}

	/// Get the class name as it would appear in a method or field signature
	///
	/// This will, for example, convert `java/lang/Object` to `Ljava.lang.Object;`
	pub fn as_signature(&self) -> Symbol {
		if let Some(signature) = unsafe { (*self.misc_cache.get()).signature } {
			return signature;
		}

		let signature;
		if self.is_array() {
			signature = Symbol::intern(self.name().as_str());
		} else {
			signature = Symbol::intern(format!("L{};", self.name().as_str()));
		}

		unsafe {
			(*self.misc_cache.get()).signature = Some(signature);
		}

		signature
	}

	/// Get the external name of this class (for user-facing messages)
	///
	/// This just takes the class name and replaces all '/' with '.'
	pub fn external_name(&self) -> Symbol {
		if let Some(external_name) = unsafe { (*self.misc_cache.get()).external_name } {
			return external_name;
		}

		let external_name = Symbol::intern(self.name().as_str().replace('/', "."));
		unsafe {
			(*self.misc_cache.get()).external_name = Some(external_name);
		}

		external_name
	}

	pub fn external_kind(&self) -> &'static str {
		if self.is_interface() {
			"interface"
		} else if self.is_abstract() {
			"abstract class"
		} else {
			"class"
		}
	}

	/// A standard help string for errors including the class, loader, and module
	///
	/// Format:
	/// ```text
	///   <fully-qualified-external-class-name> is in module <module-name>[@<version>]
	///                                         of loader <loader-name_and_id>[, parent loader <parent-loader-name_and_id>]
	/// ```
	pub fn in_module_of_loader(
		&self,
		use_are: bool,
		include_parent_loader: bool,
	) -> Throws<String> {
		let are_or_is = if use_are { "are" } else { "is" };

		// 1. fully-qualified external name of the class
		let external_name = self.external_name();

		let module_name_phrase;
		let module_name;

		let mut module_version_separator = "";
		let mut module_version = "";

		'module_info: {
			let mut target_class = self;
			if self.is_array() {
				let array_descriptor = self.unwrap_array_instance();

				// Simplest case, primitive arrays are in java.base
				if array_descriptor.is_primitive() {
					module_name_phrase = "module ";
					module_name = "java.base";
					break 'module_info;
				}

				let FieldType::Object(class_name) = &array_descriptor.component else {
					unreachable!()
				};

				let class_name = Symbol::intern(class_name);
				target_class = target_class.loader().load(class_name)?.as_static_ref();
			}

			match target_class.module().name() {
				Some(name) => {
					module_name_phrase = "module ";
					module_name = name.as_str();
					if target_class.module().should_show_version() {
						module_version_separator = "@";
						module_version = target_class
							.module()
							.version()
							.expect("version should exist")
							.as_str();
					}
				},
				None => {
					module_name_phrase = "";
					module_name = "unnamed module";
				},
			}
		}

		let loader_name_and_id = self.loader().name_and_id();

		// TODO: set these
		let mut parent_loader_phrase = "";
		let mut parent_loader_name_and_id = "";

		Throws::Ok(format!(
			"{external_name} {are_or_is} in \
			 {module_name_phrase}{module_name}{module_version_separator}{module_version} of \
			 loader {loader_name_and_id}{parent_loader_phrase}{parent_loader_name_and_id}",
		))
	}

	/// The raw bytes of the Class' runtime visible annotations, if any
	pub fn annotations_array(&self) -> Option<PrimitiveArrayInstanceRef> {
		self.unwrap_class_instance()
			.annotations
			.as_deref()
			.map(|attr| PrimitiveArrayInstance::new(attr.as_slice_of::<jbyte>().unwrap()))
	}

	/// The raw bytes of the Class' runtime visible type annotations, if any
	pub fn type_annotations_array(&self) -> Option<PrimitiveArrayInstanceRef> {
		self.unwrap_class_instance()
			.type_annotations
			.as_deref()
			.map(|attr| PrimitiveArrayInstance::new(attr.as_slice_of::<jbyte>().unwrap()))
	}

	pub(self) fn initialization_lock(&self) -> Rc<InitializationLock> {
		Rc::clone(&self.init_lock)
	}
}

// Setters
impl Class {
	/// Inject a set of fields into this class
	///
	/// This allows us to store extra information in objects as necessary, such as a [`Module`] pointer
	/// in a `java.lang.Module` object.
	///
	/// # Safety
	///
	/// This can only ever be called once, and is **NEVER** to be used outside of initialization.
	pub unsafe fn inject_fields(&self, fields: impl ExactSizeIterator<Item = &'static Field>) {
		assert!(
			fields.len() > 0,
			"field injection requires at least 1 field"
		);

		let old_fields_ptr = self.fields.get();
		let old_fields = unsafe {
			let old_fields = std::ptr::replace(old_fields_ptr, MaybeUninit::uninit());
			old_fields.assume_init()
		};

		let new_fields_len = fields.len();
		let expected_len = old_fields.len() + new_fields_len;
		let mut new_fields = Vec::with_capacity(expected_len);

		// Copy in the instance fields first. Statics are added back at the end to keep the field
		// list sorted.
		new_fields.extend(old_fields.iter().copied().filter(|f| !f.is_static()));

		let has_instance_fields = !new_fields.is_empty();
		let max_instance_index = new_fields.last().map_or(0, |f| f.index());

		let injected_field_start_index;
		if has_instance_fields {
			// + 1 as `max_instance_index` is the index of the *last* instance field, not of the first
			// field we inject.
			injected_field_start_index = max_instance_index + 1;
		} else {
			injected_field_start_index = 0;
		}

		let mut offset = new_fields
			.last()
			.map_or(0, |f| f.offset() + f.descriptor.size());

		for (idx, field) in fields.into_iter().enumerate() {
			assert!(!field.is_static());
			unsafe {
				field.set_index(injected_field_start_index + idx);
				field.set_offset(offset);
			}
			offset = field.offset() + field.descriptor.size();

			new_fields.push(field);
		}

		// Now copy the statics back in
		new_fields.extend(old_fields.iter().copied().filter_map(|f| {
			if f.is_static() {
				// SAFETY: None of the fields are actually in use yet
				unsafe {
					f.set_index(f.index() + new_fields_len);
				}

				Some(f)
			} else {
				None
			}
		}));
		assert_eq!(new_fields.len(), expected_len);

		let new_fields = MaybeUninit::new(new_fields.into_boxed_slice());
		unsafe {
			std::ptr::write(old_fields_ptr, new_fields);
		}
	}

	/// Set the nest host for this class
	///
	/// # Safety
	///
	/// This should only be used in `java.lang.ClassLoader#defineClass0`. Setting an incorrect
	/// nest host can result in permission issues.
	pub unsafe fn set_nest_host(&self, nest_host: ClassPtr) {
		unsafe {
			(*self.misc_cache.get()).nest_host = Some(nest_host);
		}
	}
}

// Flags
// TODO: Cache lookups
impl Class {
	/// Whether the class is cloneable
	///
	/// NOTES:
	///
	/// * This is always true for arrays of any type
	/// * This is only true for classes that implement the `java.lang.Cloneable`
	pub fn is_cloneable(&self) -> bool {
		self.is_array() || self.implements(crate::globals::classes::java_lang_Cloneable())
	}

	/// Get the [access flags] for this class
	///
	/// [access flags]: https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-4.html#jvms-4.1-200-E.1
	#[inline]
	pub fn access_flags(&self) -> ClassAccessFlags {
		self.access_flags
	}

	/// Get the modifier flags, as returned by `java.lang.Class#getModifiers()`
	///
	/// This is different from the [`access_flags()`](Self::access_flags), as this checks the
	/// `InnerClasses` attribute, in the case that this class is a member class.
	pub fn modifier_flags(&self) -> u2 {
		if let Some(modifier_flags) = unsafe { (*self.misc_cache.get()).modifier_flags } {
			return modifier_flags;
		}

		let mut access_flags = self.access_flags.as_u2();
		if let Some(inner_classes) = self.unwrap_class_instance().inner_classes() {
			for inner_class in inner_classes {
				if inner_class.inner_class_name == Some(self.name()) {
					access_flags = inner_class.raw.inner_class_access_flags;
				}
			}
		}

		// Make sure `ACC_SUPER` isn't set
		access_flags &= (!ClassAccessFlags::ACC_SUPER).as_u2();
		unsafe {
			(*self.misc_cache.get()).modifier_flags = Some(access_flags);
		}

		access_flags
	}

	/// Whether the class represents an array
	pub fn is_array(&self) -> bool {
		matches!(self.class_ty(), ClassType::Array(_))
	}

	/// Whether the class is an interface
	pub fn is_interface(&self) -> bool {
		self.access_flags.is_interface()
	}

	/// Whether the class is declared abstract
	pub fn is_abstract(&self) -> bool {
		self.access_flags.is_abstract()
	}

	/// Whether the class is a record
	pub fn is_record(&self) -> bool {
		match self.class_ty() {
			ClassType::Instance(instance) => instance.is_record,
			_ => false,
		}
	}

	/// Whether the class is hidden
	///
	/// A hidden class is simply a class created by `java.lang.invoke.MethodHandles.Lookup#defineHiddenClass()`
	pub fn is_hidden(&self) -> bool {
		unsafe { &*self.misc_cache.get() }.is_hidden
	}

	/// Whether this class is a subclass of `class`
	pub fn is_subclass_of(&self, class: ClassPtr) -> bool {
		if self == class {
			return true;
		}

		let mut current_class = self;
		while let Some(super_class) = &current_class.super_class {
			if *super_class == class {
				return true;
			}

			current_class = super_class;
		}

		false
	}
}

impl Class {
	/// Create a new class
	///
	/// # Safety
	///
	/// This should never be used outside of the ClassLoader. The resulting [`ClassPtr`] needs to
	/// be handled properly, as some fields remain uninitialized.
	pub unsafe fn new(
		mut parsed_file: ClassFile,
		super_class: Option<ClassPtr>,
		super_interfaces: Vec<ClassPtr>,
		loader: &'static ClassLoader,
		is_hidden: bool,
	) -> Throws<ClassPtr> {
		let access_flags = parsed_file.access_flags;
		let class_name_index = parsed_file.this_class;

		let source_file_index = parsed_file.source_file_index();

		let Ok(name_raw) = parsed_file
			.constant_pool
			.get::<raw_types::RawClassName>(class_name_index)
		else {
			throw!(@DEFER ClassFormatError, "Invalid this class index {class_name_index} in constant pool in class file");
		};
		let name = Symbol::intern(&*name_raw.name);

		// Check the NestMembers attribute
		let nest_members;
		match parsed_file.nest_members() {
			Some(members) => {
				nest_members = Some(members
                    .map(|entry| match entry {
                        Ok(entry) => Throws::Ok(Symbol::intern(entry.name)),
                        Err(_) => throw!(@DEFER ClassFormatError, "Invalid nest member index in constant pool in class file {name}"),
                    })
                    .collect::<Throws<Box<[Symbol]>>>()?);
			},
			None => {
				nest_members = None;
			},
		}

		let nest_host_index = parsed_file.nest_host_index();

		// Check the BootstrapMethods attribute
		let bootstrap_methods;
		match parsed_file.bootstrap_methods() {
			Some(methods) => {
				bootstrap_methods = Some(methods
                    .map(|entry| match entry {
                        Ok(entry) => Throws::Ok(entry),
                        Err(_) => throw!(@DEFER ClassFormatError, "Invalid bootstrap method index in constant pool in class file {name}"),
                    })
                    .collect::<Throws<Box<[ResolvedBootstrapMethod]>>>()?);
			},
			None => bootstrap_methods = None,
		}

		let Ok(enclosing_method_opt) = parsed_file.enclosing_method() else {
			throw!(@DEFER ClassFormatError, "Unable to resolve EnclosingMethod attribute in class file {name}");
		};

		let enclosing_method = match enclosing_method_opt {
			Some(enclosing_method_info) => {
				let enclosing_class =
					loader.load(Symbol::intern(&*enclosing_method_info.class.name))?;

				let enclosing_method;
				match enclosing_method_info.method {
					None => enclosing_method = None,
					Some(name_and_type) => {
						let method_name = Symbol::intern(&*name_and_type.name);
						let method_descriptor = Symbol::intern(&*name_and_type.descriptor);
						if enclosing_class.is_interface() {
							enclosing_method = Some(
								enclosing_class
									.resolve_interface_method(method_name, method_descriptor)?,
							);
						} else {
							enclosing_method = Some(
								enclosing_class.resolve_method(method_name, method_descriptor)?,
							);
						}
					},
				}

				Some(EnclosingMethodInfo {
					class: enclosing_class,
					method: enclosing_method,
				})
			},
			None => None,
		};

		let inner_classes = match parsed_file.inner_classes() {
			Some(inner_classes) => {
				let mut classes = Vec::with_capacity(inner_classes.len());
				for class in inner_classes {
					let Ok(inner_class_attr) = class else {
						throw!(@DEFER ClassFormatError, "Unable to resolve InnerClasses attribute in class file {name}");
					};

					classes.push(InnerClassInfo {
						inner_class: Symbol::intern(&*inner_class_attr.inner_class.name),
						outer_class: inner_class_attr
							.outer_class
							.map(|oc| Symbol::intern(&*oc.name)),
						inner_class_name: inner_class_attr
							.inner_name
							.map(|inner_name| Symbol::intern(&*inner_name)),
						raw: inner_class_attr.raw,
					})
				}

				Some(classes.into_boxed_slice())
			},
			None => None,
		};

		// TODO: Actually retain the information from the record attribute
		let is_record = parsed_file
			.attributes
			.iter()
			.any(|attr| attr.record().is_some());

		let Ok(signature_opt) = parsed_file.signature() else {
			throw!(@DEFER ClassFormatError, "Unable to resolve Signature attribute in class file {name}");
		};
		let signature = signature_opt.map(|s| Symbol::intern(s.signature));

		let mut super_instance_field_count = 0;
		if let Some(ref super_class) = super_class {
			super_instance_field_count = super_class.instance_fields().count();
		}

		let class = Self {
			name: UnsafeCell::new(name),
			access_flags,
			loader,
			super_class,
			interfaces: super_interfaces,
			misc_cache: UnsafeCell::new(MiscCache {
				class_name_index,
				nest_host_index,
				is_hidden,
				..MiscCache::default()
			}),
			mirror: UnsafeCell::new(MaybeUninit::uninit()), // Set later
			fields: UnsafeCell::new(MaybeUninit::new(box_slice![])),
			vtable: UnsafeCell::new(MaybeUninit::uninit()), // Set later
			nest_members,
			bootstrap_methods,
			class_ty: UnsafeCell::new(MaybeUninit::uninit()), // Set later
			init_lock: Rc::new(InitializationLock::new()),
			initialized: AtomicBool::new(false),
		};

		let class_ptr = ClassPtr::new(class);

		// TODO: Improve?
		// CIRCULAR DEPENDENCY!
		//
		// The `ClassDescriptor` holds a `ConstantPool`, which holds a reference to the `Class`.
		let class_instance = ClassDescriptor {
			annotations: parsed_file
				.runtime_visible_annotations()
				.map(RuntimeVisibleAnnotations::as_bytes),
			type_annotations: parsed_file
				.runtime_visible_type_annotations()
				.map(RuntimeVisibleTypeAnnotations::as_bytes),
			permitted_subclasses: parsed_file.permitted_subclasses().map(Iterator::collect),
			source_file_index,
			constant_pool: ConstantPool::new(class_ptr, parsed_file.constant_pool),
			inner_classes,
			enclosing_method,
			is_record,
			signature,
		};
		unsafe {
			*class_ptr.class_ty.get() = MaybeUninit::new(ClassType::Instance(class_instance));
		}

		// Hidden class names can collide, need to mangle. Relies on the `ClassDescriptor`
		if class_ptr.is_hidden() {
			class_ptr.mangle_name();
		}

		// Create our vtable...
		let vtable = new_vtable(Some(parsed_file.methods), class_ptr)?;
		unsafe {
			*class_ptr.vtable.get() = MaybeUninit::new(vtable);
		}

		// Then the fields...
		let mut fields = Vec::with_capacity(super_instance_field_count + parsed_file.fields.len());
		if let Some(super_class) = class_ptr.super_class {
			// First we have to inherit the super classes' fields
			for field in super_class.instance_fields() {
				fields.push(field);
			}
		}

		// Continue the index from our existing instance fields
		let mut field_idx = core::cmp::max(0, super_instance_field_count);
		let constant_pool = class_ptr
			.constant_pool()
			.expect("we just set the constant pool");

		// Instance and static fields are not contiguous. See `Field::offset()`
		let mut next_instance_offset = fields
			.last()
			.map_or(0, |f| f.offset() + f.descriptor.size());
		let mut next_static_offset = 0;

		// Instance and static fields must be contiguous
		parsed_file
			.fields
			.sort_unstable_by_key(|f| f.access_flags.is_static());
		for field in parsed_file.fields {
			let next_offset = if field.access_flags.is_static() {
				&mut next_static_offset
			} else {
				&mut next_instance_offset
			};

			let field = Field::new(field_idx, *next_offset, class_ptr, field, constant_pool);
			*next_offset = field.offset() + field.descriptor.size();

			fields.push(field);

			field_idx += 1;
		}

		let current_fields_ptr = class_ptr.fields.get();
		let _ = std::mem::replace(
			unsafe { &mut *current_fields_ptr },
			MaybeUninit::new(fields.into_boxed_slice()),
		);

		Throws::Ok(class_ptr)
	}

	/// Create a new array class of type `component`
	///
	/// # Safety
	///
	/// This should never be used outside of the ClassLoader. The resulting [`ClassPtr`] needs to
	/// be handled properly, as some fields remain uninitialized.
	pub unsafe fn new_array(
		name: Symbol,
		component: FieldType,
		loader: &'static ClassLoader,
	) -> Throws<ClassPtr> {
		let dimensions = name
			.as_str()
			.chars()
			.take_while(|char_| *char_ == '[')
			.count() as u1;

		let array_instance = ArrayDescriptor {
			dimensions,
			component,
		};

		let class = Self {
			name: UnsafeCell::new(name),
			access_flags: ClassAccessFlags::NONE,
			loader,
			super_class: Some(crate::globals::classes::java_lang_Object()),
			// https://docs.oracle.com/javase/specs/jls/se19/html/jls-4.html#jls-4.10.3
			interfaces: vec![
				crate::globals::classes::java_lang_Cloneable(),
				crate::globals::classes::java_io_Serializable(),
			],
			misc_cache: UnsafeCell::new(MiscCache::default()),
			mirror: UnsafeCell::new(MaybeUninit::uninit()), // Set later
			fields: UnsafeCell::new(MaybeUninit::new(box_slice![])),
			vtable: UnsafeCell::new(MaybeUninit::uninit()), // Set later
			nest_members: None,
			bootstrap_methods: None,
			class_ty: UnsafeCell::new(MaybeUninit::new(ClassType::Array(array_instance))),
			init_lock: Rc::new(InitializationLock::new()),
			initialized: AtomicBool::new(false),
		};

		let class_ptr = ClassPtr::new(class);

		// Create a vtable, inheriting from `java.lang.Object`
		let vtable = new_vtable(None, class_ptr)?;
		unsafe {
			*class_ptr.vtable.get() = MaybeUninit::new(vtable);
		}

		Throws::Ok(class_ptr)
	}

	/// Create an iterator over the class's parents
	pub fn parent_iter(&self) -> ClassParentIterator {
		ClassParentIterator {
			current_class: self.super_class,
		}
	}

	pub fn initialization_state(&self) -> ClassInitializationState {
		let _guard = self.init_lock.lock();
		_guard.initialization_state()
	}

	/// Attempt to initialize this class
	///
	/// NOTE: If the class is being initialized by another thread, this will block until it is completed.
	pub fn initialize(&self, thread: &'static JavaThread) -> Throws<()> {
		if self.initialized.load(Ordering::Acquire) {
			return Throws::Ok(());
		}

		self.initialization(thread)?;

		Throws::Ok(())
	}

	pub fn shares_package_with(&self, other: ClassPtr) -> bool {
		if self.loader != other.loader {
			return false;
		}

		if self.name() == other.name() {
			return true;
		}

		let Ok(other_pkg) = other.package_name() else {
			return false;
		};

		let Ok(this_pkg) = self.package_name() else {
			return false;
		};

		if this_pkg.is_none() || other_pkg.is_none() {
			// One of the two doesn't have a package, so we'll only return
			// `true` if *both* have no package.
			return this_pkg == other_pkg;
		}

		this_pkg.unwrap() == other_pkg.unwrap()
	}

	/// Whether this class implements the given interface
	pub fn implements(&self, target_interface: ClassPtr) -> bool {
		if !target_interface.is_interface() {
			// TODO: Assertion maybe?
			return false;
		}

		if self.is_interface() && self == target_interface {
			return true;
		}

		for super_interface in &self.interfaces {
			if target_interface == *super_interface || super_interface.implements(target_interface)
			{
				return true;
			}
		}

		for parent in self.parent_iter() {
			for super_interface in &parent.interfaces {
				if target_interface == *super_interface
					|| super_interface.implements(target_interface)
				{
					return true;
				}
			}
		}

		false
	}

	pub fn unwrap_class_instance(&self) -> &ClassDescriptor {
		match self.class_ty() {
			ClassType::Instance(instance) => instance,
			_ => unreachable!(),
		}
	}

	pub fn unwrap_array_instance(&self) -> &ArrayDescriptor {
		match self.class_ty() {
			ClassType::Array(instance) => instance,
			_ => unreachable!(),
		}
	}
}

pub struct ClassParentIterator {
	current_class: Option<ClassPtr>,
}

impl Iterator for ClassParentIterator {
	type Item = ClassPtr;

	fn next(&mut self) -> Option<Self::Item> {
		match &self.current_class {
			None => None,
			Some(current) => {
				let ret = self.current_class;
				self.current_class = current.super_class;
				ret
			},
		}
	}
}

fn new_vtable(class_methods: Option<Vec<MethodInfo>>, class: ClassPtr) -> Throws<VTable<'static>> {
	let mut vtable;
	match class_methods {
		// Initialize the vtable with the new `ClassFile`'s parsed methods
		Some(class_methods) => {
			vtable = class_methods
				.into_iter()
				.map(|mi| Method::new(class, mi).map(|m| &*m))
				.collect::<Throws<Vec<_>>>()?;
		},
		// The vtable will only inherit from the super classes
		None => vtable = Vec::new(),
	}

	let local_methods_end = vtable.len();
	if let Some(super_class) = &class.super_class {
		vtable.extend(super_class.vtable().iter())
	}

	Throws::Ok(VTable::new(vtable, local_methods_end))
}
