use crate::classes::AsClassInstanceRef;
use crate::classes::java::lang::invoke::MethodHandleNatives;
use crate::objects::class::ClassPtr;
use crate::objects::instance::Instance;
use crate::objects::instance::mirror::{MirrorInstance, MirrorInstanceRef};
use crate::objects::method::Method;
use crate::objects::reference::Reference;
use crate::thread::exceptions::{Throws, throw};
use crate::{classes, globals};

use classfile::FieldType;
use instructions::Operand;
use jni::sys::{jint, jlong};

/// Used for `java.lang.MemberName#vmindex` when the target method doesn't require any additional resolution (e.g., a constructor)
///
/// As for the value, it's negative since that's what the assertion in `java.lang.MemberName#vminfoIsConsistent()` expects
pub const NON_VIRTUAL_METHOD: jlong = -1;

/// `java.lang.invoke.MemberName#clazz` field
pub fn clazz<I: AsClassInstanceRef>(instance: I) -> Throws<MirrorInstanceRef> {
	let clazz = instance
		.as_class_instance_ref()
		.get_field_value0(clazz_field_index())
		.expect_reference();

	if clazz.is_null() {
		throw!(@DEFER InternalError, "mname not resolved");
	}

	Throws::Ok(clazz.extract_mirror())
}

pub fn set_clazz<I: AsClassInstanceRef>(instance: I, value: Reference) {
	instance
		.as_class_instance_ref()
		.put_field_value0(clazz_field_index(), Operand::Reference(value))
}

/// `java.lang.invoke.MemberName#name` field
pub fn name<I: AsClassInstanceRef>(instance: I) -> Reference {
	instance
		.as_class_instance_ref()
		.get_field_value0(name_field_index())
		.expect_reference()
}

pub fn set_name<I: AsClassInstanceRef>(instance: I, value: Reference) {
	instance
		.as_class_instance_ref()
		.put_field_value0(name_field_index(), Operand::Reference(value))
}

/// `java.lang.invoke.MemberName#type` field
pub fn type_<I: AsClassInstanceRef>(instance: I) -> Reference {
	instance
		.as_class_instance_ref()
		.get_field_value0(type_field_index())
		.expect_reference()
}

/// Attempt to resolve the `java.lang.invoke.MemberName#type` field
///
/// For methods, this returns a `java.lang.invoke.MethodType` instance.
/// For fields, this returns a `java.lang.Class` instance.
pub fn resolved_type<I: AsClassInstanceRef>(
	instance: I,
	invoking_class: ClassPtr,
) -> Throws<Reference> {
	let instance = instance.as_class_instance_ref();

	let ty = instance
		.get_field_value0(type_field_index())
		.expect_reference();

	if !ty.is_instance_of(globals::classes::java_lang_String()) {
		return Throws::Ok(ty);
	}

	let signature = classes::java::lang::String::extract(ty.extract_class());

	let flags = flags(instance);
	if flags & MethodHandleNatives::MN_IS_FIELD > 0 {
		let ty = FieldType::parse(&mut signature.as_bytes()).expect("should be valid");
		return MirrorInstance::find_or_init(ty, invoking_class.loader()).map(Reference::mirror);
	}

	if flags & MethodHandleNatives::MN_IS_METHOD > 0
		|| flags & MethodHandleNatives::MN_IS_CONSTRUCTOR > 0
	{
		return Method::method_type_for(invoking_class, &signature);
	}

	throw!(@DEFER InternalError, "invalid MemberName type")
}

pub fn set_type<I: AsClassInstanceRef>(instance: I, value: Reference) {
	instance
		.as_class_instance_ref()
		.put_field_value0(type_field_index(), Operand::Reference(value));
}

/// `java.lang.invoke.MemberName#flags` field
pub fn flags<I: AsClassInstanceRef>(instance: I) -> jint {
	instance
		.as_class_instance_ref()
		.get_field_value0(flags_field_index())
		.expect_int()
}

pub fn set_flags<I: AsClassInstanceRef>(instance: I, value: jint) {
	instance
		.as_class_instance_ref()
		.put_field_value0(flags_field_index(), Operand::Int(value));
}

/// `java.lang.invoke.MemberName#method` field
pub fn method<I: AsClassInstanceRef>(instance: I) -> Reference {
	instance
		.as_class_instance_ref()
		.get_field_value0(method_field_index())
		.expect_reference()
}

pub fn set_method<I: AsClassInstanceRef>(instance: I, value: Reference) {
	instance
		.as_class_instance_ref()
		.put_field_value0(method_field_index(), Operand::Reference(value));
}

/// Injected `java.lang.invoke.MemberName#vmindex` field
///
/// **NOTE**: For [`Method`]s, this is an index into the [`VTable`]. For [`Field`]s, this is the [**byte offset**].
///
/// [`VTable`]: crate::objects::class::vtable::VTable
/// [`Field`]: crate::objects::field::Field
/// [**byte offset**]: crate::objects::field::Field::offset
pub fn vmindex<I: AsClassInstanceRef>(instance: I) -> jlong {
	instance
		.as_class_instance_ref()
		.get_field_value0(vmindex_field_index())
		.expect_long()
}

pub fn set_vmindex<I: AsClassInstanceRef>(instance: I, value: jlong) {
	instance
		.as_class_instance_ref()
		.put_field_value0(vmindex_field_index(), Operand::Long(value));
}

/// Attempt to get the target method of the `MemberName`
///
/// # Panics
///
/// Panics if called on a field `MemberName`
pub fn target_method<I: AsClassInstanceRef>(instance: I) -> Throws<&'static Method> {
	let flags = flags(instance);
	assert!(
		flags & MethodHandleNatives::MN_IS_METHOD != 0
			|| flags & MethodHandleNatives::MN_IS_CONSTRUCTOR != 0,
		"should only be called on methods"
	);

	let instance = instance.as_class_instance_ref();
	let vmindex = vmindex(instance);

	if vmindex == NON_VIRTUAL_METHOD {
		let method_name = method(instance);
		let Some(target) = super::ResolvedMethodName::vmtarget(method_name) else {
			throw!(@DEFER InternalError, "invalid MethodName");
		};

		Throws::Ok(target)
	} else {
		let defining_class_mirror = clazz(instance)?;
		let defining_class = defining_class_mirror.target_class();

		let Some(method) = defining_class.vtable().iter().nth(vmindex as usize) else {
			throw!(@DEFER LinkageError, "invalid MemberName, method not found");
		};

		Throws::Ok(method)
	}
}

crate::classes::field_module! {
	@CLASS java_lang_invoke_MemberName;

	@FIELDSTART
	/// `java.lang.invoke.MemberName#clazz` field offset
	///
	/// Expected field type: `Reference` to `java.lang.Class`
	@FIELD clazz: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/Class"),
	/// `java.lang.invoke.MemberName#name` field offset
	///
	/// Expected field type: `Reference` to `java.lang.String`
	@FIELD name: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/String"),
	/// `java.lang.invoke.MemberName#type` field offset
	///
	/// Expected field type: `Reference` to `java.lang.Object`
	@FIELD r#type: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/Object"),
	/// `java.lang.invoke.MemberName#flags` field offset
	///
	/// Expected field type: jint
	@FIELD flags: FieldType::Integer,
	/// `java.lang.invoke.MemberName#method` field offset
	///
	/// Expected field type: `Reference` to `java.lang.invoke.ResolvedMethodName`
	@FIELD method: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/invoke/ResolvedMethodName"),
	/// [`Method`] offset in target class [`VTable`] *or* [`Field`] offset
	///
	/// Expected type: `jlong`
	///
	/// [`VTable`]: crate::objects::class::vtable::VTable
	/// [`Field`]: crate::objects::field::Field
	@INJECTED vmindex: FieldType::Long => jni::sys::jlong,
}
