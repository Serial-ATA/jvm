pub mod spec;

use crate::native::NativeMethodPtr;
use crate::native::jni::references::JObjectExt;
use crate::objects::class::{Class, ClassPtr};
use crate::objects::constant_pool::cp_types;
use crate::objects::constant_pool::cp_types::MethodEntry;
use crate::objects::instance::array::{
	Array, ObjectArrayInstance, ObjectArrayInstanceRef, PrimitiveArrayInstance,
	PrimitiveArrayInstanceRef,
};
use crate::objects::instance::mirror::MirrorInstanceRef;
use crate::objects::reference::Reference;
use crate::symbols::{Symbol, sym};
use crate::thread::JavaThread;
use crate::thread::exceptions::{Throws, throw};
use crate::thread::frame::java::JavaFrame;
use crate::{globals, java_call};

use std::cell::SyncUnsafeCell;
use std::ffi::VaList;
use std::fmt::{Debug, Formatter};

use ::jni::sys::{jdouble, jint, jlong, jobject, jvalue};
use classfile::accessflags::MethodAccessFlags;
use classfile::attribute::resolved::ResolvedAnnotation;
use classfile::attribute::{Attribute, Code, LineNumber};
use classfile::constant_pool::types::ConstantPoolEntryError;
use classfile::{FieldType, MethodDescriptor, MethodInfo};
use common::array::IntoJByte;
use common::int_types::{s4, u1, u2};
use instructions::Operand;

#[derive(Default, PartialEq, Eq, Debug)]
struct ExtraFlags {
	/// Annotated with `jdk.internal.vm.annotation.Hidden`
	hidden: bool,
	/// Annotated with `jdk.internal.vm.annotation.IntrinsicCandidate`
	intrinsic: bool,
	/// Annotated with `jdk.internal.reflect.CallerSensitive`
	caller_sensitive: bool,
}

impl ExtraFlags {
	fn from_annotations(
		class: ClassPtr,
		annotations: impl Iterator<Item = Result<ResolvedAnnotation, ConstantPoolEntryError>>,
	) -> Throws<Self> {
		let mut ret = Self::default();

		for annotation in annotations {
			let Ok(annotation) = annotation else {
				throw!(@DEFER ClassFormatError, "Invalid field attribute in class file {}", class.name())
			};

			match Symbol::find(annotation.name) {
				Some(sym!(jdk_internal_vm_annotation_Hidden_signature)) => ret.hidden = true,
				Some(sym!(jdk_internal_vm_annotation_IntrinsicCandidate_signature)) => {
					ret.intrinsic = true
				},
				Some(sym!(jdk_internal_reflect_CallerSensitive_signature)) => {
					ret.caller_sensitive = true
				},
				_ => {},
			}
		}

		Throws::Ok(ret)
	}
}

struct ExtraFields {
	parameter_stack_size: usize,
	descriptor_sym: Symbol,
	parameter_count: u1,
	line_number_table: Vec<LineNumber>,
}

impl PartialEq for ExtraFields {
	fn eq(&self, other: &Self) -> bool {
		self.parameter_stack_size == other.parameter_stack_size
			&& self.descriptor_sym == other.descriptor_sym
			&& self.parameter_count == other.parameter_count
			&& self.line_number_table == other.line_number_table
	}
}

#[derive(Copy, Clone, Debug)]
pub enum MethodEntryPoint {
	MethodHandleLinker(fn(&mut JavaFrame, MethodEntry)),
	MethodHandleInvoker(fn(&mut JavaFrame, MethodEntry)),
	/// A signature polymorphic method derived from a `VarHandle`. Includes an appendix
	VarHandle(&'static Method, Reference),
	NativeMethod(NativeMethodPtr),
}

pub struct Method {
	class: ClassPtr,

	pub name: Symbol,
	pub descriptor: MethodDescriptor,
	pub access_flags: MethodAccessFlags,
	attributes: Box<[Attribute]>,

	extra_flags: ExtraFlags,
	extra_fields: ExtraFields,

	entry_point: SyncUnsafeCell<Option<MethodEntryPoint>>,

	pub code: Code,

	#[cfg(feature = "libffi")]
	cif: std::sync::OnceLock<libffi::middle::Cif>,
}

impl PartialEq for Method {
	fn eq(&self, other: &Self) -> bool {
		self.class == other.class
			&& self.access_flags == other.access_flags
			&& self.extra_flags == other.extra_flags
			&& self.extra_fields == other.extra_fields
			&& self.name == other.name
			&& self.code == other.code
	}
}

impl Debug for Method {
	fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
		write!(
			f,
			"{}#{}{}",
			self.class.name(),
			self.name,
			self.descriptor_sym()
		)
	}
}

impl Method {
	/// Create a new `Method` instance
	///
	/// NOTE: This will leak the `Method` and return a reference. It is important that this only
	///       be called once per method. It should never be used outside of class loading.
	pub(super) fn new(class: ClassPtr, method_info: MethodInfo) -> Throws<&'static mut Self> {
		let constant_pool = class.constant_pool().unwrap();

		let access_flags = method_info.access_flags;

		let extra_flags;
		match method_info.runtime_visible_annotations(constant_pool.raw()) {
			Some(annotations) => {
				extra_flags = ExtraFlags::from_annotations(class, annotations)?;
			},
			None => {
				extra_flags = ExtraFlags::default();
			},
		}

		let name_index = method_info.name_index;
		let name = constant_pool.get::<cp_types::ConstantUtf8>(name_index)?;

		let descriptor_index = method_info.descriptor_index;
		let descriptor_sym = constant_pool.get::<cp_types::ConstantUtf8>(descriptor_index)?;

		let descriptor = MethodDescriptor::parse(&mut descriptor_sym.as_bytes()).unwrap(); // TODO: Error handling

		let mut parameter_stack_size = descriptor
			.parameters
			.iter()
			.map(|ty| ty.stack_size() as usize)
			.sum();
		if !access_flags.is_static() {
			parameter_stack_size += 1;
		}

		let parameter_count: u1 = descriptor.parameters.len().try_into().unwrap();

		let line_number_table = method_info
			.get_line_number_table_attribute()
			.unwrap_or_default();

		let extra_fields = ExtraFields {
			parameter_stack_size,
			descriptor_sym,
			parameter_count,
			line_number_table,
		};

		let code = method_info.get_code_attribute().unwrap_or_default();

		let method = Self {
			class,
			attributes: method_info.attributes,
			access_flags,
			extra_flags,
			extra_fields,
			name,
			descriptor,
			code,
			entry_point: SyncUnsafeCell::new(None), // Initialized later (if necessary)

			#[cfg(feature = "libffi")]
			cif: std::sync::OnceLock::new(),
		};

		Throws::Ok(Box::leak(Box::new(method)))
	}

	pub fn line_number(&self, pc: isize) -> s4 {
		if self.is_native() {
			return -2;
		}

		if self.extra_fields.line_number_table.is_empty() {
			return -1;
		}

		for line_number in self.extra_fields.line_number_table.iter().copied() {
			if (line_number.start_pc as isize) == pc {
				return s4::from(line_number.line_number);
			}
		}

		-1
	}

	// https://docs.oracle.com/javase/specs/jvms/se20/html/jvms-2.html#jvms-2.10
	/// Find the exception handler for the given class and pc
	///
	/// # Exceptions
	///
	/// Note that the process of finding an exception handler can throw an exception itself.
	/// In that case, the new exception takes precedence.
	pub fn find_exception_handler(&self, class: ClassPtr, pc: isize) -> Throws<Option<isize>> {
		for exception_handler in &self.code.exception_table {
			let active_range =
				(exception_handler.start_pc as isize)..(exception_handler.end_pc as isize);
			if !active_range.contains(&pc) {
				continue;
			}

			// catch_type of 0 means this handles all exceptions
			if exception_handler.catch_type == 0 {
				return Throws::Ok(Some(exception_handler.handler_pc as isize));
			}

			let catch_type_class = self
				.class
				.unwrap_class_instance()
				.constant_pool
				.get::<cp_types::Class>(exception_handler.catch_type)?;

			if class.is_subclass_of(catch_type_class) {
				return Throws::Ok(Some(exception_handler.handler_pc as isize));
			}
		}

		Throws::Ok(None)
	}

	/// Get the method descriptor as a `Symbol`
	#[inline]
	pub fn descriptor_sym(&self) -> Symbol {
		self.extra_fields.descriptor_sym
	}

	/// The number of parameters this method takes
	#[inline]
	pub fn parameter_count(&self) -> u1 {
		self.extra_fields.parameter_count
	}

	/// The number of stack slots that the parameters take up
	///
	/// This is necessary, as `long`s and `double`s take up two slots
	///
	/// NOTE: This includes `this` for non-static methods
	#[inline]
	pub fn parameter_stack_size(&self) -> usize {
		self.extra_fields.parameter_stack_size
	}

	pub fn set_entry_point(&self, entry_point: MethodEntryPoint) {
		if matches!(entry_point, MethodEntryPoint::NativeMethod(_)) {
			assert!(self.is_native(), "Method is not native");
		}

		assert!(
			self.entry_point().is_none(),
			"Method entry point already set"
		);

		unsafe { *self.entry_point.get() = Some(entry_point) }
	}
}

/// A resolve parameter, from the [`MethodParameters`] attribute
pub struct Parameter {
	/// The name of the parameter, if applicable
	pub name: Option<Symbol>,
	pub access_flags: u2,
}

// Getters
impl Method {
	#[inline]
	pub fn class(&self) -> ClassPtr {
		self.class
	}

	pub fn entry_point(&self) -> Option<MethodEntryPoint> {
		unsafe { *self.entry_point.get() }
	}

	/// Get the external ("pretty") name of the method
	///
	/// This is used in any user-facing messages (e.g., exceptions)
	pub fn external_name(&self) -> String {
		Self::external_name_for(&self.class(), self.name, &self.descriptor)
	}

	/// Same as [`Method::external_name()`], but doesn't require a method
	pub fn external_name_for(class: &Class, name: Symbol, descriptor: &MethodDescriptor) -> String {
		let mut external_name = format!(
			"{} {}.{name}(",
			descriptor.return_type.as_java_type(true),
			class.external_name(),
		);
		for param in &descriptor.parameters {
			external_name.push_str(&param.as_java_type(true));
		}
		external_name.push(')');

		external_name
	}

	pub fn external_signature(&self, pretty: bool) -> String {
		let mut external_signature = String::new();
		for param in &self.descriptor.parameters {
			external_signature.push_str(&param.as_java_type(true));
		}

		if pretty {
			external_signature = external_signature.replace("java.lang.Object", "Object");
			external_signature = external_signature.replace("java.lang.String", "String");
		}

		external_signature
	}

	pub fn generic_signature(&self) -> Option<Symbol> {
		self.attributes
			.iter()
			.find_map(Attribute::signature)
			.map(|signature_attr| {
				self.class
					.constant_pool()
					.unwrap()
					.get::<cp_types::ConstantUtf8>(signature_attr.signature_index)
					.expect("resolution of method signatures should not fail")
			})
	}

	/// The parameters of the method, from the [`MethodParameters`] attribute
	///
	/// Returns `None` if no attribute exists. However, an attribute existing does _not_ guarantee
	/// that the returned iterator is non-empty.
	///
	/// # Exceptions
	///
	/// Will throw if the parameters point to invalid constant pool indices
	pub fn parameters(&self) -> Option<impl ExactSizeIterator<Item = Throws<Parameter>>> {
		let raw_params = self
			.attributes
			.iter()
			.find_map(Attribute::method_parameters)?;

		let cp = self.class().constant_pool().unwrap();
		Some(raw_params.parameters.iter().map(|param| {
			let name = if param.name_index == 0 {
				None
			} else {
				Some(cp.get::<cp_types::ConstantUtf8>(param.name_index)?)
			};

			Throws::Ok(Parameter {
				name,
				access_flags: param.access_flags,
			})
		}))
	}

	pub fn exception_types(&self) -> Throws<ObjectArrayInstanceRef> {
		let Some(exceptions) = self.attributes.iter().find_map(|attr| attr.exceptions()) else {
			return ObjectArrayInstance::new(0, globals::classes::java_lang_Class());
		};

		let constant_pool = self.class.constant_pool().unwrap();

		let array = ObjectArrayInstance::new(
			exceptions.exception_index_table.len() as jint,
			globals::classes::java_lang_Class(),
		)?;

		for (index, exception_class_index) in exceptions.exception_index_table.iter().enumerate() {
			let class = constant_pool.get::<cp_types::Class>(*exception_class_index)?;

			// SAFETY: The array is known to have the correct length
			unsafe { array.store_unchecked(index, Reference::mirror(class.mirror())) }
		}

		Throws::Ok(array)
	}

	pub fn annotations_array(&self) -> Option<PrimitiveArrayInstanceRef> {
		self.attributes
			.iter()
			.find_map(Attribute::runtime_visible_annotations)
			.map(|attr| PrimitiveArrayInstance::new(&attr.as_bytes().into_jbyte_array()))
	}

	pub fn parameter_annotations_array(&self) -> Option<PrimitiveArrayInstanceRef> {
		self.attributes
			.iter()
			.find_map(Attribute::runtime_visible_parameter_annotations)
			.map(|attr| PrimitiveArrayInstance::new(&attr.as_bytes().into_jbyte_array()))
	}

	pub fn type_annotations_array(&self) -> Option<PrimitiveArrayInstanceRef> {
		self.attributes
			.iter()
			.find_map(Attribute::runtime_visible_type_annotations)
			.map(|attr| PrimitiveArrayInstance::new(&attr.as_bytes().into_jbyte_array()))
	}

	pub fn annotation_default(&self) -> Option<PrimitiveArrayInstanceRef> {
		self.attributes
			.iter()
			.find_map(Attribute::annotation_default)
			.map(|attr| PrimitiveArrayInstance::new(&attr.as_bytes().into_jbyte_array()))
	}
}

// Flags
impl Method {
	pub fn is_native(&self) -> bool {
		self.access_flags.is_native()
	}

	pub fn is_public(&self) -> bool {
		self.access_flags.is_public()
	}

	pub fn is_private(&self) -> bool {
		self.access_flags.is_private()
	}

	pub fn is_protected(&self) -> bool {
		self.access_flags.is_protected()
	}

	pub fn is_static(&self) -> bool {
		self.access_flags.is_static()
	}

	pub fn is_final(&self) -> bool {
		self.access_flags.is_final()
	}

	pub fn is_abstract(&self) -> bool {
		self.access_flags.is_abstract()
	}
	pub fn is_synchronized(&self) -> bool {
		self.access_flags.is_synchronized()
	}

	pub fn is_var_args(&self) -> bool {
		self.access_flags.is_varargs()
	}

	pub fn is_default(&self) -> bool {
		self.class.is_interface() && (!self.is_abstract() && !self.is_public())
	}

	pub fn is_constructor(&self) -> bool {
		self.name == sym!(object_initializer_name)
	}

	pub fn is_clinit(&self) -> bool {
		self.name == sym!(class_initializer_name)
	}

	/// Whether the method has the @CallerSensitive annotation
	pub fn is_caller_sensitive(&self) -> bool {
		self.extra_flags.caller_sensitive
	}

	/// Whether the method has the @Hidden annotation
	pub fn is_hidden(&self) -> bool {
		self.extra_flags.hidden
	}

	pub fn is_stack_walk_ignored(&self) -> bool {
		if self
			.class
			.is_subclass_of(crate::globals::classes::jdk_internal_reflect_MethodAccessorImpl())
		{
			return true;
		}

		false
	}
}

// Parsing stuff
impl Method {
	/// Get the `java.lang.invoke.MethodType` for a method descriptor
	///
	/// This requires an initiating [`Class`], as this process may load additional classes.
	///
	/// This will parse the `descriptor` and call `java.lang.invoke.MethodHandleNatives#findMethodHandleType` on
	/// the current thread.
	///
	/// [`Class`]: crate::objects::class::Class
	pub fn method_type_for(class: ClassPtr, descriptor: &str) -> Throws<Reference> {
		let descriptor = MethodDescriptor::parse(&mut descriptor.as_bytes()).unwrap(); // TODO: Error handling
		let parameters = Self::parameter_types_inner(class, &descriptor)?;

		let return_type = field_type_mirror(class, &descriptor.return_type)?;

		let method_handle_natives_class =
			crate::globals::classes::java_lang_invoke_MethodHandleNatives();

		let find_method_handle_type_method = method_handle_natives_class.resolve_method(
			sym!(findMethodHandleType),
			sym!(findMethodHandleType_signature),
		)?;

		let thread = JavaThread::current();

		// static java.lang.invoke.MethodHandleNatives#findMethodHandleType(Class rt, Class[] pts) -> MethodType
		let result = java_call!(
			thread,
			find_method_handle_type_method,
			Operand::Reference(Reference::mirror(return_type)),
			Operand::Reference(Reference::object_array(parameters))
		)?;

		let method_type = result
			.expect("method should return something")
			.expect_reference();

		Throws::Ok(method_type)
	}

	/// Create a `java.lang.Class[]` of this method's parameter types
	///
	/// NOTE: This may load other classes, which will be done using the method's ClassLoader
	pub fn parameter_types_array(&self) -> Throws<ObjectArrayInstanceRef> {
		Self::parameter_types_inner(self.class, &self.descriptor)
	}

	/// Get the return type of this method
	///
	/// NOTE: This may load other classes, which will be done using the method's ClassLoader
	pub fn return_type(&self) -> Throws<MirrorInstanceRef> {
		field_type_mirror(self.class, &self.descriptor.return_type)
	}

	// allows specifying the class to initiate the loading of others
	fn parameter_types_inner(
		class: ClassPtr,
		descriptor: &MethodDescriptor,
	) -> Throws<ObjectArrayInstanceRef> {
		let parameters = ObjectArrayInstance::new(
			descriptor.parameters.len() as s4,
			crate::globals::classes::java_lang_Class(),
		)?;

		for (index, parameter) in descriptor.parameters.iter().enumerate() {
			let param = field_type_mirror(class, parameter)?;
			parameters.store(index as s4, Reference::mirror(param))?;
		}

		Throws::Ok(parameters)
	}
}

/// Attempt to get the [`MirrorInstanceRef`] for the given [`FieldType`]
///
/// NOTE: This may load other classes, which will be done using the `class`'s ClassLoader
pub fn field_type_mirror(class: ClassPtr, ty: &FieldType) -> Throws<MirrorInstanceRef> {
	match ty {
		FieldType::Byte
		| FieldType::Character
		| FieldType::Double
		| FieldType::Float
		| FieldType::Integer
		| FieldType::Long
		| FieldType::Short
		| FieldType::Boolean
		| FieldType::Void => {
			let mirror = globals::mirrors::primitive_mirror_for(ty);
			Throws::Ok(mirror.extract_mirror())
		},
		FieldType::Object(class_name) => {
			let class = class.loader().load(Symbol::intern(class_name))?;
			Throws::Ok(class.mirror())
		},
		FieldType::Array(ty) => {
			if ty.is_primitive() {
				return Throws::Ok(globals::mirrors::primitive_array_mirror_for(ty));
			}

			let component_field_ty = field_type_mirror(class, ty)?;

			let array_class_name = component_field_ty.target_class().array_class_name();
			let array_class = class.loader().load(array_class_name)?;

			Throws::Ok(array_class.mirror())
		},
	}
}

// JNI stuff
impl Method {
	/// Convert a C-style array of values into a vector of [`Operand`]s
	///
	/// NOTE: This will *not* create empty operands for category 2 types.
	///
	/// # Safety
	///
	/// See [`Self::args_for_va_list()`]
	pub unsafe fn args_for_c_array(
		&self,
		mut args: *const jvalue,
	) -> Option<Vec<Operand<Reference>>> {
		let mut parameters = Vec::with_capacity(self.parameter_stack_size());

		for parameter in &self.descriptor.parameters {
			let val = unsafe { *args };

			match parameter {
				FieldType::Byte => {
					let val = unsafe { val.b };
					parameters.push(Operand::from(val))
				},
				FieldType::Character => {
					let val = unsafe { val.c };
					parameters.push(Operand::from(val))
				},
				FieldType::Short => {
					let val = unsafe { val.s };
					parameters.push(Operand::from(val))
				},
				FieldType::Integer => {
					let val = unsafe { val.i };
					parameters.push(Operand::from(val))
				},

				FieldType::Boolean => {
					let val = unsafe { val.z };
					parameters.push(Operand::from(val));
				},

				FieldType::Long => {
					let val = unsafe { val.j };
					parameters.push(Operand::from(val));
				},
				FieldType::Double => {
					let val = unsafe { val.d };
					parameters.push(Operand::from(val));
				},
				FieldType::Float => {
					let val = unsafe { val.f };
					parameters.push(Operand::from(val))
				},

				FieldType::Object(_) | FieldType::Array(_) => {
					let val = unsafe { val.l };
					let obj = unsafe { val.to_reference()? };
					parameters.push(Operand::Reference(obj))
				},

				FieldType::Void => unreachable!(),
			}

			unsafe {
				args = args.add(1);
			}
		}

		Some(parameters)
	}

	/// Convert a C [`VaList`] into a vector of [`Operand`]s
	///
	/// # Safety
	///
	/// The caller must verify that `args` is well-formed for the given method signature.
	///
	/// * It must contain the correct number of arguments
	/// * All arguments must be of the correct type
	/// * All object references must be valid
	pub unsafe fn args_for_va_list(&self, mut args: VaList<'_>) -> Option<Vec<Operand<Reference>>> {
		let mut parameters = Vec::with_capacity(self.parameter_count() as usize);
		for parameter in &self.descriptor.parameters {
			match parameter {
				FieldType::Byte | FieldType::Character | FieldType::Short | FieldType::Integer => {
					parameters.push(Operand::from(unsafe { args.next_arg::<jint>() }))
				},

				FieldType::Boolean => {
					parameters.push(Operand::from(unsafe { args.next_arg::<jint>() != 0 }))
				},

				FieldType::Long => {
					parameters.push(Operand::from(unsafe { args.next_arg::<jlong>() }))
				},
				FieldType::Double => {
					parameters.push(Operand::from(unsafe { args.next_arg::<jdouble>() }))
				},
				FieldType::Float => todo!("float parameter"),

				FieldType::Object(_) | FieldType::Array(_) => {
					let obj = unsafe {
						let obj_raw = args.next_arg::<*mut ()>();
						(obj_raw as jobject).to_reference_maybe_null()
					};

					parameters.push(Operand::Reference(obj))
				},

				FieldType::Void => unreachable!(),
			}
		}

		Some(parameters)
	}
}

impl Method {
	#[cfg(feature = "libffi")]
	pub fn prepare_cif(&'static self) -> &'static libffi::middle::Cif {
		use libffi::middle::Type;

		trait AsFfiType {
			fn as_ffi_type(&self) -> Type;
		}

		impl AsFfiType for FieldType {
			fn as_ffi_type(&self) -> Type {
				match self {
					FieldType::Byte => Type::i8(),
					FieldType::Character => Type::u16(),
					FieldType::Double => Type::f64(),
					FieldType::Float => Type::f32(),
					FieldType::Integer => Type::i32(),
					FieldType::Long => Type::i64(),
					FieldType::Short => Type::i16(),
					FieldType::Boolean => Type::u8(),
					FieldType::Object(_) | FieldType::Array(_) => Type::pointer(),
					FieldType::Void => Type::void(),
				}
			}
		}

		self.cif.get_or_init(|| {
			// + JniEnv + JObject/JClass
			let total_args = self.parameter_count() as usize + 2;

			let mut args_types = Vec::with_capacity(total_args);

			// JniEnv
			args_types.push(Type::pointer());

			// JObject/JClass
			args_types.push(Type::pointer());

			for arg_ty in &self.descriptor.parameters {
				args_types.push(arg_ty.as_ffi_type());
			}

			let ret_ty = self.descriptor.return_type.as_ffi_type();

			libffi::middle::Cif::new(args_types, ret_ty)
		})
	}
}
