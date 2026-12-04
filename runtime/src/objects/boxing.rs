use crate::java_call;
use crate::objects::class::ClassPtr;
use crate::objects::reference::Reference;
use crate::symbols::{Symbol, sym};
use crate::thread::JavaThread;
use crate::thread::exceptions::Throws;

use classfile::FieldType;
use instructions::Operand;
use jni::sys::{jboolean, jbyte, jchar, jdouble, jfloat, jint, jlong, jshort};

/// Box primitives into their object form (ex. `jint` -> `java.lang.Integer`)
pub trait Boxable: Sized
where
	Operand<Reference>: From<Self>,
{
	const VALUE_OF_SIGNATURE: Symbol;

	fn class() -> ClassPtr;

	fn into_box(self, thread: &'static JavaThread) -> Throws<Reference> {
		let value_of_method =
			Self::class().resolve_method(sym!(valueOf_name), Self::VALUE_OF_SIGNATURE)?;
		let result = java_call!(thread, value_of_method, self)?;
		Throws::Ok(result.expect("method should return").expect_reference())
	}
}

impl Boxable for jboolean {
	const VALUE_OF_SIGNATURE: Symbol = sym!(Boolean_valueOf_signature);

	fn class() -> ClassPtr {
		crate::globals::classes::java_lang_Boolean()
	}
}

impl Boxable for jbyte {
	const VALUE_OF_SIGNATURE: Symbol = sym!(Byte_valueOf_signature);

	fn class() -> ClassPtr {
		crate::globals::classes::java_lang_Byte()
	}
}

impl Boxable for jshort {
	const VALUE_OF_SIGNATURE: Symbol = sym!(Short_valueOf_signature);

	fn class() -> ClassPtr {
		crate::globals::classes::java_lang_Short()
	}
}

impl Boxable for jchar {
	const VALUE_OF_SIGNATURE: Symbol = sym!(Character_valueOf_signature);

	fn class() -> ClassPtr {
		crate::globals::classes::java_lang_Character()
	}
}

impl Boxable for jint {
	const VALUE_OF_SIGNATURE: Symbol = sym!(Integer_valueOf_signature);

	fn class() -> ClassPtr {
		crate::globals::classes::java_lang_Integer()
	}
}

impl Boxable for jlong {
	const VALUE_OF_SIGNATURE: Symbol = sym!(Long_valueOf_signature);

	fn class() -> ClassPtr {
		crate::globals::classes::java_lang_Long()
	}
}

impl Boxable for jdouble {
	const VALUE_OF_SIGNATURE: Symbol = sym!(Double_valueOf_signature);

	fn class() -> ClassPtr {
		crate::globals::classes::java_lang_Double()
	}
}

impl Boxable for jfloat {
	const VALUE_OF_SIGNATURE: Symbol = sym!(Float_valueOf_signature);

	fn class() -> ClassPtr {
		crate::globals::classes::java_lang_Float()
	}
}

/// Box primitives into objects
///
/// See [`Boxable`]
pub trait OperandBoxExt {
	/// Same as [`Boxable::into_box()`], but requires a [`FieldType`] to narrow [`Operand::Int`]s
	fn into_box(self, target_ty: &FieldType, thread: &'static JavaThread) -> Throws<Reference>;
}

impl OperandBoxExt for Operand<Reference> {
	fn into_box(self, target_ty: &FieldType, thread: &'static JavaThread) -> Throws<Reference> {
		match self {
			Operand::Reference(reference) => {
				debug_assert!(matches!(
					target_ty,
					FieldType::Object(_) | FieldType::Array(_)
				));
				Throws::Ok(reference)
			},
			Operand::Int(value) => match target_ty {
				FieldType::Byte => jbyte::into_box(value as jbyte, thread),
				FieldType::Character => jchar::into_box(value as jchar, thread),
				FieldType::Integer => jint::into_box(value, thread),
				FieldType::Short => jshort::into_box(value as jshort, thread),
				FieldType::Boolean => jboolean::into_box(value != 0, thread),
				_ => unreachable!(),
			},
			Operand::Long(value) => {
				debug_assert!(matches!(target_ty, FieldType::Long));
				jlong::into_box(value, thread)
			},
			Operand::Double(value) => {
				debug_assert!(matches!(target_ty, FieldType::Double));
				jdouble::into_box(value, thread)
			},
			Operand::Float(value) => {
				debug_assert!(matches!(target_ty, FieldType::Float));
				jfloat::into_box(value, thread)
			},
			Operand::Empty => unreachable!(),
		}
	}
}
