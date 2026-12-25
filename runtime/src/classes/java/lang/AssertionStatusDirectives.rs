use crate::native::jvm::assertions::Assertions;
use crate::objects::instance::Instance;
use crate::objects::instance::array::{
	Array, ObjectArrayInstance, ObjectArrayInstanceRef, PrimitiveArrayInstance,
	PrimitiveArrayInstanceRef, TypeCode,
};
use crate::objects::instance::class::{ClassInstance, ClassInstanceRef};
use crate::objects::reference::Reference;
use crate::symbols::Symbol;
use crate::thread::exceptions::Throws;
use crate::{classes, globals};

use classfile::FieldType;
use common::int_types::u1;
use instructions::Operand;
use jni::sys::jint;

/// Create a new `java.lang.AssertionStatusDirectives` instance
pub(crate) fn new(assertions: &Assertions) -> Throws<ClassInstanceRef> {
	fn init_arrays(
		assertions: &[(Symbol, bool)],
	) -> Throws<(ObjectArrayInstanceRef, PrimitiveArrayInstanceRef)> {
		let names = ObjectArrayInstance::new(
			assertions.len() as jint,
			globals::classes::java_lang_String(),
		)?;
		let enabled_arr = PrimitiveArrayInstance::new_from_type(
			TypeCode::Boolean as u1,
			assertions.len() as jint,
		)?;
		for (index, (name, enabled)) in assertions.iter().enumerate() {
			let name = classes::java::lang::String::new(*name);

			// SAFETY: Guaranteed to be within bounds
			unsafe {
				names.store_unchecked(index, Reference::class(name));
				enabled_arr.store_unchecked(index, Operand::Int(jint::from(*enabled)));
			}
		}

		Throws::Ok((names, enabled_arr))
	}

	let instance = ClassInstance::new(globals::classes::java_lang_AssertionStatusDirectives());

	let (classes, classes_enabled) = init_arrays(&assertions.classes)?;
	let (packages, packages_enabled) = init_arrays(&assertions.classes)?;

	instance.put_field_value0(
		classes_field_index(),
		Operand::Reference(Reference::object_array(classes)),
	);
	instance.put_field_value0(
		classEnabled_field_index(),
		Operand::Reference(Reference::array(classes_enabled)),
	);

	instance.put_field_value0(
		packages_field_index(),
		Operand::Reference(Reference::object_array(packages)),
	);
	instance.put_field_value0(
		packageEnabled_field_index(),
		Operand::Reference(Reference::array(packages_enabled)),
	);

	instance.put_field_value0(
		deflt_field_index(),
		Operand::Int(jint::from(assertions.user_default)),
	);

	Throws::Ok(instance)
}

crate::classes::field_module! {
	@CLASS java_lang_AssertionStatusDirectives;

	@FIELDSTART
	/// `java.lang.AssertionStatusDirectives#classes` field offset
	///
	/// Expected type: `Reference` to `java.lang.String[]`
	@FIELD classes: FieldType::Array(component) if component.is_class(b"java/lang/String"),
	/// `java.lang.AssertionStatusDirectives#packages` field offset
	///
	/// Expected type: `Reference` to `java.lang.String[]`
	@FIELD packages: FieldType::Array(component) if component.is_class(b"java/lang/String"),
	/// `java.lang.AssertionStatusDirectives#classEnabled` field offset
	///
	/// Expected type: `jboolean`
	@FIELD classEnabled: FieldType::Array(component) if matches!(&**component, FieldType::Boolean),
	/// `java.lang.AssertionStatusDirectives#packageEnabled` field offset
	///
	/// Expected type: `jboolean[]`
	@FIELD packageEnabled: FieldType::Array(component) if matches!(&**component, FieldType::Boolean),
	/// `java.lang.AssertionStatusDirectives#deflt` field offset
	///
	/// Expected type: `jboolean`
	@FIELD deflt: FieldType::Boolean,
}
