use crate::classes::java::lang::invoke::MethodHandleNatives::{
	LM_TRUSTED, MN_CALLER_SENSITIVE, MN_IS_CONSTRUCTOR, MN_IS_FIELD, MN_IS_METHOD,
	MN_REFERENCE_KIND_SHIFT, MN_TRUSTED_FINAL,
};
use crate::native::java::lang::invoke::MethodHandleNatives;
use crate::native::jni::JniEnvExt;
use crate::native::jni::references::JObjectExt;
use crate::native::jvm::strings::StringInterner;
use crate::objects::boxing::Boxable;
use crate::objects::class::ClassPtr;
use crate::objects::field::Field;
use crate::objects::instance::array::{Array, ObjectArrayInstance};
use crate::objects::instance::class::{ClassInstance, ClassInstanceRef};
use crate::objects::instance::mirror::MirrorInstanceRef;
use crate::objects::instance::object::Object;
use crate::objects::method::Method;
use crate::objects::reference::Reference;
use crate::symbols::{Symbol, sym};
use crate::thread::exceptions::{Throws, handle_exception, throw, throw_with_ret};
use crate::{classes, globals};

use std::fmt::Write;

use ::jni::env::{JniEnv, JniNativeMethod};
use ::jni::objects::{JClass, JIntArray, JObject, JObjectArray};
use ::jni::sys::{jboolean, jint, jlong};
use classfile::accessflags::FieldAccessFlags;
use classfile::constant_pool::types::ReferenceKind;
use native_macros::jni_call;

pub fn new_member_name(
	name: Symbol,
	descriptor: Symbol,
	callee_class: ClassPtr,
	reference_kind: ReferenceKind,
) -> Throws<ClassInstanceRef> {
	let member_name = ClassInstance::new(globals::classes::java_lang_invoke_MemberName());

	classes::java::lang::invoke::MemberName::set_clazz(
		member_name,
		Reference::mirror(callee_class.mirror()),
	);
	classes::java::lang::invoke::MemberName::set_name(
		member_name,
		Reference::class(StringInterner::intern(name)),
	);
	classes::java::lang::invoke::MemberName::set_type(
		member_name,
		Reference::class(StringInterner::intern(descriptor)),
	);

	let mut flags = (reference_kind as jint) << MN_REFERENCE_KIND_SHIFT;
	match reference_kind {
		ReferenceKind::GetField
		| ReferenceKind::GetStatic
		| ReferenceKind::PutField
		| ReferenceKind::PutStatic => flags |= MN_IS_FIELD,
		ReferenceKind::InvokeVirtual
		| ReferenceKind::InvokeStatic
		| ReferenceKind::InvokeSpecial
		| ReferenceKind::InvokeInterface => flags |= MN_IS_METHOD,
		ReferenceKind::NewInvokeSpecial => flags |= MN_IS_CONSTRUCTOR,
	}

	classes::java::lang::invoke::MemberName::set_flags(member_name, flags);

	Throws::Ok(member_name)
}

pub fn method_type_signature(method_type: Reference) -> Throws<Symbol> {
	if !method_type.is_instance_of(globals::classes::java_lang_invoke_MethodType()) {
		throw!(@DEFER InternalError, "not a MethodType");
	}

	let method_type = method_type.extract_class();

	let mut signature = String::new();
	signature.push('(');

	let parameters = classes::java::lang::invoke::MethodType::ptypes(method_type);
	for param in parameters.as_slice() {
		if param.is_null() {
			signature.push_str("null");
			continue;
		}

		let mirror = param.extract_mirror();
		if mirror.is_primitive() {
			signature.push_str(&mirror.primitive_target().as_signature());
			continue;
		}

		if write!(signature, "{}", mirror.target_class().as_signature()).is_err() {
			throw!(@DEFER InternalError, "writing signature");
		}
	}

	signature.push(')');

	let return_type = classes::java::lang::invoke::MethodType::rtype(method_type);

	if return_type.is_null() {
		signature.push_str("null");
	} else {
		let mirror = return_type.extract_mirror();

		let result;
		if mirror.is_primitive() {
			result = write!(signature, "{}", mirror.primitive_target().as_signature());
		} else {
			result = write!(signature, "{}", mirror.target_class().as_signature());
		}

		if result.is_err() {
			throw!(@DEFER InternalError, "writing signature");
		}
	}

	Throws::Ok(Symbol::intern(signature))
}

pub fn resolve_member_name(
	member_name: ClassInstanceRef,
	ref_kind: ReferenceKind,
	calling_class: Option<ClassPtr>,
	lookup_mode: jint,
) -> Throws<()> {
	if calling_class.is_none() {
		assert_eq!(
			lookup_mode & LM_TRUSTED,
			LM_TRUSTED,
			"untrusted member resolution requires a calling class"
		);
	}

	let mut is_valid;
	let mut flags;

	let defining_class_field = classes::java::lang::invoke::MemberName::clazz(member_name)?;
	if defining_class_field.is_primitive() {
		throw!(@DEFER InternalError, "primitive class");
	}

	let defining_class = defining_class_field.target_class();

	let name_field = classes::java::lang::invoke::MemberName::name(member_name);
	let name_str = classes::java::lang::String::extract(name_field.extract_class());
	let name = Symbol::intern(name_str);

	let type_field = classes::java::lang::invoke::MemberName::type_(member_name);

	let descriptor: Symbol;
	if type_field.is_instance_of(globals::classes::java_lang_String()) {
		let descriptor_str = classes::java::lang::String::extract(type_field.extract_class());
		descriptor = Symbol::intern(descriptor_str);
	} else if type_field.is_instance_of(globals::classes::java_lang_Class()) {
		descriptor = type_field.extract_mirror().as_signature();
	} else if type_field.is_instance_of(globals::classes::java_lang_invoke_MethodType()) {
		descriptor = method_type_signature(type_field)?;
	} else {
		throw!(@DEFER InternalError, "unrecognized field");
	}

	match ref_kind {
		ReferenceKind::GetField
		| ReferenceKind::GetStatic
		| ReferenceKind::PutField
		| ReferenceKind::PutStatic => {
			// Already default initialized to `null`, just being explicit
			classes::java::lang::invoke::MemberName::set_method(member_name, Reference::null());

			let field = defining_class.resolve_field(name, descriptor)?;

			flags = jint::from(field.access_flags.as_u2());
			flags |= MN_IS_FIELD;
			flags |= (ref_kind as jint) << MN_REFERENCE_KIND_SHIFT;

			if field.is_trusted_final() {
				flags |= MN_TRUSTED_FINAL;
			}

			match ref_kind {
				ReferenceKind::GetField | ReferenceKind::PutField => {
					// TODO: This isn't the full check
					is_valid = !field.is_static();
				},
				ReferenceKind::GetStatic | ReferenceKind::PutStatic => {
					// TODO: This isn't the full check
					is_valid = field.is_static();
				},
				_ => unreachable!(),
			}

			if !is_valid {
				throw!(@DEFER IllegalAccessError);
			}

			classes::java::lang::invoke::MemberName::set_vmindex(
				member_name,
				field.offset() as jlong,
			);
			classes::java::lang::invoke::MemberName::set_clazz(
				member_name,
				Reference::mirror(field.class.mirror()),
			);

			classes::java::lang::invoke::MemberName::set_name(
				member_name,
				Reference::class(StringInterner::intern(field.name)),
			);
			classes::java::lang::invoke::MemberName::set_type(
				member_name,
				Reference::class(StringInterner::intern(&*field.descriptor.as_signature())),
			);
		},
		ReferenceKind::InvokeVirtual
		| ReferenceKind::NewInvokeSpecial
		| ReferenceKind::InvokeStatic
		| ReferenceKind::InvokeSpecial
		| ReferenceKind::InvokeInterface => {
			let interface_resolution = ref_kind == ReferenceKind::InvokeInterface
				|| (defining_class.is_interface()
					&& (ref_kind == ReferenceKind::InvokeStatic
						|| ref_kind == ReferenceKind::InvokeSpecial));

			let method = if interface_resolution {
				defining_class.resolve_interface_method(name, descriptor)?
			} else {
				defining_class.resolve_method(name, descriptor)?
			};

			flags = jint::from(method.access_flags.as_u2());
			flags |= MN_IS_METHOD;
			flags |= (ref_kind as jint) << MN_REFERENCE_KIND_SHIFT;

			match ref_kind {
				ReferenceKind::InvokeSpecial => {
					is_valid = !method.is_static();
					if let Some(calling_class) = calling_class {
						is_valid &= method.class() == calling_class
							|| calling_class
								.parent_iter()
								.any(|super_class| super_class == calling_class)
							|| calling_class.interfaces().contains(&defining_class)
							|| method.class() == globals::classes::java_lang_Object();
					}
				},
				ReferenceKind::NewInvokeSpecial => {
					flags |= MN_IS_CONSTRUCTOR;

					is_valid = method.name == sym!(object_initializer_name);
					if let Some(calling_class) = calling_class
						&& method.is_protected()
					{
						is_valid &= method.class().shares_package_with(calling_class);
					}
				},
				ReferenceKind::InvokeStatic => {
					is_valid = method.is_static();
				},
				ReferenceKind::InvokeVirtual => {
					is_valid = !method.is_static();
					if let Some(calling_class) = calling_class
						&& method.is_protected()
						&& !method.class().shares_package_with(calling_class)
					{
						is_valid &= method.class().is_subclass_of(calling_class);
					}
				},
				ReferenceKind::InvokeInterface => {
					is_valid = !method.is_static();
				},
				_ => unreachable!(),
			}

			if !is_valid {
				throw!(@DEFER IllegalAccessError);
			}

			if method.is_caller_sensitive() {
				flags |= MethodHandleNatives::MN_CALLER_SENSITIVE;
			}

			// Create the java.lang.invoke.ResolvedMethodName instance
			let resolved_method_name = classes::java::lang::invoke::ResolvedMethodName::new(method);

			classes::java::lang::invoke::MemberName::set_method(member_name, resolved_method_name);

			let vmindex = if ref_kind == ReferenceKind::InvokeVirtual
				|| ref_kind == ReferenceKind::InvokeInterface
			{
				method
					.class()
					.vtable()
					.iter()
					.position(|m| m == method)
					.expect("method must exist in vtable") as jlong
			} else {
				classes::java::lang::invoke::MemberName::NON_VIRTUAL_METHOD
			};
			classes::java::lang::invoke::MemberName::set_vmindex(member_name, vmindex);

			classes::java::lang::invoke::MemberName::set_clazz(
				member_name,
				Reference::mirror(method.class().mirror()),
			);
		},
	}

	classes::java::lang::invoke::MemberName::set_flags(member_name, flags);

	Throws::Ok(())
}

#[derive(Copy, Clone)]
enum FieldOrMethod {
	Field(&'static Field),
	Method(&'static Method),
}

fn init_member_name(member_name: ClassInstanceRef, member: FieldOrMethod) {
	let mut flags = 0;
	let resolved_method;
	let vmindex;
	let class;
	match member {
		FieldOrMethod::Field(field) => {
			flags |= MN_IS_FIELD;
			flags |= jint::from(field.access_flags.as_u2());

			if field.is_trusted_final() {
				flags |= MN_TRUSTED_FINAL;
			}

			let ref_kind = if field.is_static() {
				ReferenceKind::GetStatic
			} else {
				ReferenceKind::GetField
			};
			flags |= (ref_kind as jint) << MN_REFERENCE_KIND_SHIFT;

			let name = classes::java::lang::String::new(field.name);
			classes::java::lang::invoke::MemberName::set_name(member_name, Reference::class(name));

			let ty = classes::java::lang::String::new(field.descriptor_sym);
			classes::java::lang::invoke::MemberName::set_type(member_name, Reference::class(ty));

			// Not applicable for fields.
			resolved_method = Reference::null();
			vmindex = field.offset() as jlong;
			class = field.class.mirror();
		},
		FieldOrMethod::Method(method) => {
			flags |= jint::from(method.access_flags.as_u2());

			if method.is_constructor() {
				flags |= MN_IS_CONSTRUCTOR;
				flags |= (ReferenceKind::NewInvokeSpecial as jint) << MN_REFERENCE_KIND_SHIFT;
			} else {
				flags |= MN_IS_METHOD;

				if method.is_static() {
					flags |= (ReferenceKind::InvokeStatic as jint) << MN_REFERENCE_KIND_SHIFT;
				} else if method.is_final() || method.is_private() {
					flags |= (ReferenceKind::InvokeSpecial as jint) << MN_REFERENCE_KIND_SHIFT;
				} else if method.class().is_interface() {
					flags |= (ReferenceKind::InvokeInterface as jint) << MN_REFERENCE_KIND_SHIFT;
				} else {
					flags |= (ReferenceKind::InvokeVirtual as jint) << MN_REFERENCE_KIND_SHIFT;
				}
			}

			if method.is_caller_sensitive() {
				flags |= MN_CALLER_SENSITIVE;
			}

			resolved_method = classes::java::lang::invoke::ResolvedMethodName::new(method);
			vmindex = method
				.class()
				.vtable()
				.iter()
				.position(|m| m == method)
				.expect("method must exist in vtable") as jlong;
			class = method.class().mirror();
		},
	}

	classes::java::lang::invoke::MemberName::set_flags(member_name, flags);
	classes::java::lang::invoke::MemberName::set_method(member_name, resolved_method);
	classes::java::lang::invoke::MemberName::set_vmindex(member_name, vmindex);
	classes::java::lang::invoke::MemberName::set_clazz(member_name, Reference::mirror(class));
}

// -- MemberName support --

#[jni_call]
extern "C" fn init(
	env: JniEnv,
	_class: JClass,
	self_: JObject, // java.lang.invoke.MemberName
	ref_: JObject,  // java.lang.Object
) {
	let thread = unsafe { env.thread() };

	let Some(self_) = (unsafe { self_.to_reference() }) else {
		throw!(thread, InternalError, "mname is null");
	};

	let Some(ref_) = (unsafe { ref_.to_reference() }) else {
		throw!(thread, InternalError, "target is null");
	};

	let target = ref_.extract_class();
	let target_class = target.class();
	if target_class == globals::classes::java_lang_reflect_Field() {
		let class = classes::java::lang::reflect::Field::clazz(target);
		let slot = classes::java::lang::reflect::Field::slot(target);

		let Some(field) = class.target_class().fields().nth(slot as usize) else {
			throw!(thread, InternalError, "target field does not exist");
		};

		init_member_name(self_.extract_class(), FieldOrMethod::Field(field))
	}

	if target_class == globals::classes::java_lang_reflect_Method() {
		let class = classes::java::lang::reflect::Method::clazz(target);
		let slot = classes::java::lang::reflect::Method::slot(target);

		let method = &class.target_class().vtable()[slot as usize];
		if method.is_signature_polymorphic() {
			return;
		}

		init_member_name(self_.extract_class(), FieldOrMethod::Method(method))
	}

	if target_class == globals::classes::java_lang_reflect_Constructor() {
		let class = classes::java::lang::reflect::Constructor::clazz(target);
		let slot = classes::java::lang::reflect::Constructor::slot(target);

		let method = &class.target_class().vtable()[slot as usize];
		init_member_name(self_.extract_class(), FieldOrMethod::Method(method))
	}
}

#[jni_call]
extern "C" fn expand(
	_env: JniEnv,
	_class: JClass,
	_self_: JObject, // java.lang.invoke.MemberName
) {
	unimplemented!("java.lang.invoke.MethodHandleNatives#expand");
}

// throws LinkageError, ClassNotFoundException
#[jni_call]
extern "C" fn resolve(
	env: JniEnv,
	_class: JClass,
	self_: JObject, // java.lang.invoke.MemberName
	caller: JClass, // java.lang.Class<?>
	lookup_mode: jint,
	speculative_resolve: jboolean,
) -> JObject /* java.lang.invoke.MemberName */ {
	let thread = unsafe { env.thread() };

	let Some(self_) = (unsafe { self_.to_reference() }) else {
		throw_with_ret!(JObject::null(), thread, NullPointerException);
	};

	let class_instance = self_.extract_class();

	if !classes::java::lang::invoke::MemberName::method(class_instance).is_null() {
		// Already resolved, nothing to do
		return thread.jni_refs().allocate_wrapped(self_);
	}

	let flags = classes::java::lang::invoke::MemberName::flags(class_instance);
	let Some(reference_kind) = ReferenceKind::from_u8((flags >> MN_REFERENCE_KIND_SHIFT) as u8)
	else {
		throw_with_ret!(
			JObject::null(),
			thread,
			InternalError,
			"obsolete MemberName format"
		);
	};

	// `LM_TRUSTED` implies a `null` `calling_class`
	let calling_class;
	if (lookup_mode & LM_TRUSTED) == LM_TRUSTED {
		calling_class = None;
	} else {
		let Some(caller) = (unsafe { caller.to_reference() }) else {
			throw_with_ret!(JObject::null(), thread, NullPointerException);
		};

		calling_class = Some(caller.extract_target_class());
	}

	if let Throws::Exception(_e) =
		resolve_member_name(class_instance, reference_kind, calling_class, lookup_mode)
	{
		if speculative_resolve {
			// Speculative resolution is allowed to fail
			return JObject::null();
		}

		if reference_kind.is_field() {
			throw_with_ret!(
				JObject::null(),
				thread,
				NoSuchFieldError,
				"field resolution failed"
			);
		}

		throw_with_ret!(
			JObject::null(),
			thread,
			NoSuchMethodError,
			"method resolution failed"
		);
	}

	thread.jni_refs().allocate_wrapped(self_)
}

// -- Field layout queries parallel to jdk.internal.misc.Unsafe --

fn find_member_offset(self_: JObject, is_static: bool) -> Throws<(jlong, MirrorInstanceRef)> {
	let Some(self_) = (unsafe { self_.to_reference() }) else {
		throw!(@DEFER InternalError, "mname not resolved");
	};

	let clazz = classes::java::lang::invoke::MemberName::clazz(self_.extract_class())?;
	let flags = classes::java::lang::invoke::MemberName::flags(self_.extract_class());

	let acc_static = jint::from(FieldAccessFlags::ACC_STATIC.as_u2());
	if flags & MN_IS_FIELD != 0
		&& ((is_static && flags & acc_static != 0) || (!is_static && flags & acc_static == 0))
	{
		return Throws::Ok((
			classes::java::lang::invoke::MemberName::vmindex(self_.extract_class()),
			clazz,
		));
	}

	if is_static {
		throw!(@DEFER InternalError, "static field required");
	}

	throw!(@DEFER InternalError, "non-static field required");
}

#[jni_call]
extern "C" fn objectFieldOffset(
	env: JniEnv,
	_class: JClass,
	self_: JObject, // java.lang.invoke.MemberName
) -> jlong {
	let thread = unsafe { env.thread() };

	let (index, _) = handle_exception!(0, thread, find_member_offset(self_, false));
	index
}

#[jni_call]
extern "C" fn staticFieldOffset(
	env: JniEnv,
	_class: JClass,
	self_: JObject, // java.lang.invoke.MemberName
) -> jlong {
	let thread = unsafe { env.thread() };

	let (index, clazz) = handle_exception!(0, thread, find_member_offset(self_, true));
	(clazz.static_field_offset() as jlong) + index
}

#[jni_call]
extern "C" fn staticFieldBase(
	env: JniEnv,
	_class: JClass,
	self_: JObject, // java.lang.invoke.MemberName
) -> JObject /* java.lang.Object */ {
	let thread = unsafe { env.thread() };

	let (_, clazz) = handle_exception!(JObject::null(), thread, find_member_offset(self_, true));
	thread.jni_refs().allocate_wrapped(Reference::mirror(clazz))
}

#[jni_call]
extern "C" fn getMemberVMInfo(
	env: JniEnv,
	_class: JClass,
	self_: JObject, // java.lang.invoke.MemberName
) -> JObject /* java.lang.Object */ {
	let thread = unsafe { env.thread() };

	let Some(self_) = (unsafe { self_.to_reference() }) else {
		return JObject::null();
	};
	let self_ = self_.extract_class();

	let vminfo = handle_exception!(
		JObject::null(),
		thread,
		ObjectArrayInstance::new(2, globals::classes::java_lang_Object())
	);

	let vm_index = classes::java::lang::invoke::MemberName::vmindex(self_);
	let vm_index_box = handle_exception!(JObject::null(), thread, vm_index.into_box(thread));

	// SAFETY: Guaranteed to be within bounds
	unsafe {
		vminfo.store_unchecked(0, vm_index_box);
	}

	let vm_target;
	if classes::java::lang::invoke::MemberName::flags(self_) & MN_IS_FIELD != 0 {
		vm_target = handle_exception!(
			JObject::null(),
			thread,
			classes::java::lang::invoke::MemberName::clazz(self_).map(Reference::mirror)
		);
	} else {
		classes::java::lang::invoke::MemberName::target_method(self_)
			.expect("method should be present");
		vm_target = Reference::class(self_);
	}

	// SAFETY: Guaranteed to be within bounds
	unsafe {
		vminfo.store_unchecked(1, vm_target);
	}
	thread
		.jni_refs()
		.allocate_wrapped(Reference::object_array(vminfo))
}

// -- CallSite support --

#[jni_call]
extern "C" fn setCallSiteTargetNormal(
	_env: JniEnv,
	_class: JClass,
	_site: JObject,   // java.lang.invoke.CallSite
	_target: JObject, // java.lang.invoke.MethodHandle
) {
	unimplemented!("java.lang.invoke.MethodHandleNatives#setCallSiteTargetNormal");
}

#[jni_call]
extern "C" fn setCallSiteTargetVolatile(
	_env: JniEnv,
	_class: JClass,
	_site: JObject,   // java.lang.invoke.CallSite
	_target: JObject, // java.lang.invoke.MethodHandle
) {
	unimplemented!("java.lang.invoke.MethodHandleNatives#setCallSiteTargetVolatile");
}

#[jni_call]
extern "C" fn copyOutBootstrapArguments(
	_env: JniEnv,
	_class: JClass,
	_caller: JClass, // java.lang.Class<?>
	_index_info: JIntArray,
	_start: jint,
	_end: jint,
	_buf: JObjectArray, // java.lang.Object[]
	_pos: jint,
	_resolve: jboolean,
	_if_not_available: JObject, // java.lang.Object
) {
	unimplemented!("java.lang.invoke.MethodHandleNatives#copyOutBootstrapArguments");
}

#[jni_call]
extern "C" fn clearCallSiteContext(
	_env: JniEnv,
	_class: JClass,
	_context: JObject, // java.lang.invoke.CallSiteContext
) {
	unimplemented!("java.lang.invoke.MethodHandleNatives#clearCallSiteContext");
}

#[jni_call]
extern "C" fn getNamedCon(
	_env: JniEnv,
	_class: JClass,
	_which: jint,
	_name: JObjectArray, // java.lang.Object[]
) -> jint {
	0 // TODO: Implement this eventually. This is a safe return value, but this is probably a good assertion to enable
}

#[jni_call]
#[unsafe(export_name = "Java_java_lang_invoke_MethodHandleNatives_registerNatives")]
pub extern "C" fn registerNatives(env: JniEnv, class: JClass) {
	let thread = unsafe { env.thread() };

	// java.lang.invoke.VarHandle
	{
		let var_handle_class = globals::classes::java_lang_invoke_VarHandle();
		let var_handle_jclass = thread.jni_refs().allocate_wrapped(var_handle_class);
		env.register_natives(var_handle_jclass, &super::VarHandle::methods())
			.expect("should register");
	}

	// java.lang.invoke.MethodHandleNatives
	#[rustfmt::skip]
    #[allow(trivial_casts)]
    let methods = [
        JniNativeMethod::from("init",                      "(Ljava/lang/invoke/MemberName;Ljava/lang/Object;)V",                              init as extern "C" fn(_, _, _, _)),
        JniNativeMethod::from("expand",                    "(Ljava/lang/invoke/MemberName;)V",                                                expand as extern "C" fn(_, _, _)),
        JniNativeMethod::from("resolve",                   "(Ljava/lang/invoke/MemberName;Ljava/lang/Class;IZ)Ljava/lang/invoke/MemberName;", resolve as extern "C" fn(_, _, _, _, _, _) -> JObject),
        JniNativeMethod::from("getNamedCon",               "(I[Ljava/lang/Object;)I",                                                         getNamedCon as extern "C" fn(_, _, _, _) -> jint),
        JniNativeMethod::from("objectFieldOffset",         "(Ljava/lang/invoke/MemberName;)J",                                                objectFieldOffset as extern "C" fn(_, _, _) -> jlong),
        JniNativeMethod::from("setCallSiteTargetNormal",   "(Ljava/lang/invoke/CallSite;Ljava/lang/invoke/MethodHandle;)V",                   setCallSiteTargetNormal as extern "C" fn(_, _, _, _)),
        JniNativeMethod::from("setCallSiteTargetVolatile", "(Ljava/lang/invoke/CallSite;Ljava/lang/invoke/MethodHandle;)V",                   setCallSiteTargetVolatile as extern "C" fn(_, _, _, _)),
        JniNativeMethod::from("copyOutBootstrapArguments", "(Ljava/lang/Class;[III[Ljava/lang/Object;IZLjava/lang/Object;)V",                 copyOutBootstrapArguments as extern "C" fn(_, _, _, _, _, _, _, _, _, _)),
        JniNativeMethod::from("staticFieldOffset",         "(Ljava/lang/invoke/MemberName;)J",                                                staticFieldOffset as extern "C" fn(_, _, _) -> jlong),
        JniNativeMethod::from("staticFieldBase",           "(Ljava/lang/invoke/MemberName;)Ljava/lang/Object;",                               staticFieldBase as extern "C" fn(_, _, _) -> JObject),
        JniNativeMethod::from("getMemberVMInfo",           "(Ljava/lang/invoke/MemberName;)Ljava/lang/Object;",                               getMemberVMInfo as extern "C" fn(_, _, _) -> JObject),
    ];

	env.register_natives(class, &methods)
		.expect("should register");
}
