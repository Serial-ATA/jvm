use crate::classes::AsClassInstanceRef;
use crate::classes::java::lang::invoke::MethodHandleNatives::{
	MN_CALLER_SENSITIVE, MN_HIDDEN_MEMBER, MN_IS_CONSTRUCTOR, MN_IS_METHOD,
};
use crate::objects::instance::Instance;
use crate::objects::instance::class::ClassInstanceRef;
use crate::objects::instance::object::Object;
use crate::objects::method::Method;
use crate::objects::reference::Reference;
use crate::{classes, globals};

use classfile::FieldType;
use instructions::Operand;
use jni::sys::jint;

/// How to initialize the `java.lang.ClassFrameInfo#classOrMemberName` field
#[derive(Copy, Clone)]
pub enum FrameInfoTarget {
	/// Initialize with a `java.lang.Class`
	Class,
	/// Initialize with a `java.lang.invoke.ResolvedMethodName`
	MemberName,
}

/// Initialize an existing `ClassFrameInfo` instance for the given `method`
pub fn init(instance: ClassInstanceRef, method: &'static Method, target: FrameInfoTarget) {
	debug_assert!(
		instance
			.class()
			.is_subclass_of(globals::classes::java_lang_ClassFrameInfo())
	);

	match target {
		FrameInfoTarget::Class => {
			instance.put_field_value0(
				classOrMemberName_field_index(),
				Operand::Reference(Reference::mirror(method.class().mirror())),
			);
		},
		FrameInfoTarget::MemberName => {
			let member_name = classes::java::lang::invoke::ResolvedMethodName::new(method);
			instance.put_field_value0(
				classOrMemberName_field_index(),
				Operand::Reference(member_name),
			);
		},
	}

	let existing_flags = instance.get_field_value0(flags_field_index()).expect_int();
	let mut method_flags = jint::from(method.access_flags.as_u2());

	method_flags |= if method.is_constructor() {
		MN_IS_CONSTRUCTOR
	} else {
		MN_IS_METHOD
	};
	if method.is_caller_sensitive() {
		method_flags |= MN_CALLER_SENSITIVE;
	}
	if method.is_hidden() {
		method_flags |= MN_HIDDEN_MEMBER;
	}

	instance.put_field_value0(
		flags_field_index(),
		Operand::Int(existing_flags | method_flags),
	);
}

/// `java.lang.ClassFrameInfo#classOrMemberName` field
pub fn classOrMemberName<I: AsClassInstanceRef>(instance: I) -> Reference {
	instance
		.as_class_instance_ref()
		.get_field_value0(classOrMemberName_field_index())
		.expect_reference()
}

crate::classes::field_module! {
	@CLASS java_lang_ClassFrameInfo;

	@FIELDSTART
	/// `java.lang.ClassFrameInfo#classOrMemberName` field offset
	///
	/// Expected field type: `Reference` to `java.lang.Object`
	@FIELD classOrMemberName: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/Object"),
	/// `java.lang.ClassFrameInfo#flags` field offset
	///
	/// Expected field type: `int`
	@FIELD flags: FieldType::Integer,
}
