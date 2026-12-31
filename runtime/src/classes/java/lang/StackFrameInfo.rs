use super::ClassFrameInfo;
use crate::classes::AsClassInstanceRef;
use crate::globals;
use crate::globals::classes;
use crate::objects::instance::Instance;
use crate::objects::instance::class::ClassInstanceRef;
use crate::objects::instance::object::Object;
use crate::objects::method::Method;
use crate::objects::reference::Reference;

use classfile::FieldType;
use instructions::Operand;
use jni::sys::jint;

/// Initialize an existing `java.lang.StackFrameInfo` instance for the given `method` and `bci`
pub fn init(instance: ClassInstanceRef, method: &'static Method, bci: jint) -> ClassInstanceRef {
	debug_assert!(
		instance
			.class()
			.is_subclass_of(globals::classes::java_lang_StackFrameInfo())
	);

	ClassFrameInfo::init(
		instance,
		method,
		ClassFrameInfo::FrameInfoTarget::MemberName,
	);

	instance.put_field_value0(bci_field_index(), Operand::Int(bci));

	// Just for completeness, continuation isn't actually supported
	instance.put_field_value0(
		contScope_field_index(),
		Operand::Reference(Reference::null()),
	);

	instance
}

/// `java.lang.StackFrameInfo#name` field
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

/// `java.lang.StackFrameInfo#type` field
pub fn r#type<I: AsClassInstanceRef>(instance: I) -> Reference {
	instance
		.as_class_instance_ref()
		.get_field_value0(type_field_index())
		.expect_reference()
}

pub fn set_type<I: AsClassInstanceRef>(instance: I, value: Reference) {
	instance
		.as_class_instance_ref()
		.put_field_value0(type_field_index(), Operand::Reference(value))
}

/// `java.lang.StackFrameInfo#bci` field
pub fn bci<I: AsClassInstanceRef>(instance: I) -> jint {
	instance
		.as_class_instance_ref()
		.get_field_value0(bci_field_index())
		.expect_int()
}

pub fn method<I: AsClassInstanceRef>(instance: I) -> &'static Method {
	let class_or_member_name = ClassFrameInfo::classOrMemberName(instance);
	assert!(
		class_or_member_name.is_instance_of(classes::java_lang_invoke_ResolvedMethodName()),
		"should refer to a method"
	);

	super::invoke::ResolvedMethodName::vmtarget(class_or_member_name)
		.expect("should be initialized")
}

crate::classes::field_module! {
	@CLASS java_lang_StackFrameInfo;

	@FIELDSTART
	/// `java.lang.StackFrameInfo#name` field offset
	///
	/// Expected field type: `Reference` to `java/lang/String`
	@FIELD name: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/String"),
	/// `java.lang.StackFrameInfo#type` field offset
	///
	/// Expected field type: `Reference` to `java/lang/Object`
	@FIELD r#type: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/Object"),
	/// `java.lang.StackFrameInfo#bci` field offset
	///
	/// Expected field type: `int`
	@FIELD bci: FieldType::Integer,
	/// `java.lang.StackFrameInfo#contScope` field offset
	///
	/// Expected field type: `Reference` to `jdk/internal/vm/ContinuationScope`
	@FIELD contScope: ty @ FieldType::Object(_) if ty.is_class(b"jdk/internal/vm/ContinuationScope"),
}
