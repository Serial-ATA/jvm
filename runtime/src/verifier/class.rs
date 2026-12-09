use crate::objects::class::ClassPtr;
use crate::objects::method::Method;
use crate::verifier::accessors::{ClassAccessorExt, MethodAccessorExt};
use crate::verifier::method::MethodTypeCheckExt;

pub(super) trait ClassTypeCheckExt {
	fn final_method_not_overridden(self, method: &Method) -> bool;
}

impl ClassTypeCheckExt for ClassPtr {
	fn final_method_not_overridden(self, method: &Method) -> bool {
		let Some(local_method) =
			self.methods()
				.find_local(method.name, method.descriptor_sym(), method.access_flags())
		else {
			// finalMethodNotOverridden(Method, Superclass, SuperMethodList) :-
			//     methodName(Method, Name),
			//     methodDescriptor(Method, Descriptor),
			//     notMember(method(_, Name, Descriptor), SuperMethodList),
			//     doesNotOverrideFinalMethodOfSuperclass(Superclass, Method).
			return self.super_class.is_none_or(|super_class| {
				method.does_not_override_final_method_of_superclass(super_class)
			});
		};

		if local_method.is_final() {
			if local_method.is_private() || local_method.is_static() {
				// `final` methods that are `private` and/or `static` are unusual, as `private` methods
				// and `static` methods cannot be overridden per se. Therefore, if a `final` `private`
				// method or a `final` `static` method is found, it was logically not overridden by
				// another method.
				return true;
			}

			return false;
		}

		if !local_method.is_private() && !local_method.is_static() {
			// If a non-`final` `private` method or a non-`final` `static` method is found, skip
			// over it because it is orthogonal to overriding.
			return self.super_class.is_none_or(|super_class| {
				method.does_not_override_final_method_of_superclass(super_class)
			});
		}

		// If a non-`final`, non-`private`, non-`static` method is found, then indeed a `final` method
		// was not overridden.
		true
	}
}
