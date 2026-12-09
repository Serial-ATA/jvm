#![expect(unused, reason = "the verifier isn't enabled yet")]

mod accessors;
mod class;
pub mod error;
mod frame;
mod instruction;
mod method;
mod type_system;

use crate::objects::class::ClassPtr;
use crate::symbols::sym;
use crate::verifier::accessors::ClassAccessorExt;
use crate::verifier::error::ClassError;
use crate::verifier::method::MethodTypeCheckExt;

use error::{Error, Result};

// classIsTypeSafe(Class) :-
//     classClassName(Class, Name),
//     classDefiningLoader(Class, L),
//     superclassChain(Name, L, Chain),
//     Chain \= [],
//     classSuperClassName(Class, SuperclassName),
//     loadedClass(SuperclassName, L, Superclass),
//     classIsNotFinal(Superclass),
//     classMethods(Class, Methods),
//     checklist(methodIsTypeSafe(Class), Methods).
pub fn class_is_type_safe(class: ClassPtr) -> Result<()> {
	let name = class.class_name();

	if name == sym!(java_lang_Object) {
		return object_class_is_type_safe(class);
	}

	let super_class = class
		.super_class
		.as_ref()
		.expect("super class should exist");
	if !super_class.is_not_final() {
		return Err(Error::Class(ClassError::SuperClassFinal));
	}

	for method in class.methods() {
		method.is_type_safe()?;
	}

	Ok(())
}

// classIsTypeSafe(Class) :-
//     classClassName(Class, 'java/lang/Object'),
//     classDefiningLoader(Class, L),
//     isBootstrapLoader(L),
//     classMethods(Class, Methods),
//     checklist(methodIsTypeSafe(Class), Methods).
fn object_class_is_type_safe(class: ClassPtr) -> Result<()> {
	if !class.is_bootstrap_loader() {
		return Err(Error::Class(ClassError::NotBootstrapLoader));
	}

	for method in class.methods() {
		method.is_type_safe()?;
	}

	Ok(())
}
