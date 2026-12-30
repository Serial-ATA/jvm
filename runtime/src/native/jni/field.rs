use super::convert_operand;
use super::references::{JObjectExt, field_ref_from_jfieldid};
use crate::native::jni::JniEnvExt;
use crate::objects::class::ClassPtr;
use crate::objects::instance::Instance;
use crate::symbols::Symbol;
use crate::thread::JavaThread;
use crate::thread::exceptions::{Throws, throw};

use core::ffi::c_char;
use std::ffi::CStr;

use ::jni::env::JniEnv;
use ::jni::sys::{
	JNIEnv, jboolean, jbyte, jchar, jclass, jdouble, jfieldID, jfloat, jint, jlong, jobject, jshort,
};
use common::unicode;
use instructions::Operand;

fn find_field(
	thread: &'static JavaThread,
	class: ClassPtr,
	name: *const c_char,
	sig: *const c_char,
	is_static: bool,
) -> Throws<jfieldID> {
	let name_c = unsafe { CStr::from_ptr(name) };
	let sig_c = unsafe { CStr::from_ptr(sig) };

	let Ok(name) = unicode::decode_to_string(name_c.to_bytes()) else {
		return Throws::Ok(std::ptr::null_mut());
	};
	let Ok(sig) = unicode::decode_to_string(sig_c.to_bytes()) else {
		return Throws::Ok(std::ptr::null_mut());
	};

	let name_sym = Symbol::intern(name);
	let sig_sym = Symbol::intern(sig);

	let ret = class.resolve_field(name_sym, sig_sym);
	if let Throws::Ok(ret) = &ret
		&& ret.is_static() != is_static
	{
		throw!(@DEFER NoSuchFieldError, "{name_sym}");
	}

	ret.map(|field| thread.jni_refs().allocate(field))
}

// --------------
//   NON-STATIC
// --------------

pub unsafe extern "system" fn GetFieldID(
	env: *mut JNIEnv,
	clazz: jclass,
	name: *const c_char,
	sig: *const c_char,
) -> jfieldID {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let Some(class) = (unsafe { clazz.to_reference() }) else {
		panic!("Invalid arguments to `GetFieldID`");
	};

	match find_field(thread, class.extract_target_class(), name, sig, false) {
		Throws::Ok(f) => f,
		Throws::Exception(e) => {
			e.throw(thread);
			std::ptr::null_mut()
		},
	}
}

macro_rules! impl_get_field {
    ($($name:ident,$static_name:ident |$value:ident| $transformer:block => $ret_ty:ty),* $(,)?) => {
        $(
            // --------------
            //   NON-STATIC
            // --------------

            #[allow(trivial_numeric_casts)]
            pub unsafe extern "system" fn $name(
                env: *mut JNIEnv,
                obj: jobject,
                fieldID: jfieldID,
            ) -> $ret_ty {
                let thread = unsafe { JniEnv::from_raw(env).thread() };

                let Some(obj) = (unsafe { obj.to_reference() }) else {
                    panic!("null object passed to `{}`", stringify!($name));
                };

                let Some(field) = (unsafe { field_ref_from_jfieldid(fieldID) }) else {
                    panic!("bad field ID");
                };

                let $value = convert_operand(thread, obj.get_field_value(field));
                $transformer
            }

            // --------------
            //     STATIC
            // --------------

            #[allow(trivial_numeric_casts)]
            pub unsafe extern "system" fn $static_name(
                env: *mut JNIEnv,
                clazz: jclass,
                fieldID: jfieldID,
            ) -> $ret_ty {
                let thread = unsafe { JniEnv::from_raw(env).thread() };

                let Some(field) = (unsafe { field_ref_from_jfieldid(fieldID) }) else {
                    panic!("bad field ID");
                };

                let mirror = field.class.mirror();

                let $value = convert_operand(thread, mirror.get_field_value(field));
                $transformer
            }
        )*
    }
}

#[rustfmt::skip]
impl_get_field!(
	GetObjectField,GetStaticObjectField   |value| { unsafe { value.l           } } => jobject,
	GetBooleanField,GetStaticBooleanField |value| { unsafe { value.i != 0      } } => jboolean,
	GetByteField,GetStaticByteField       |value| { unsafe { value.i as jbyte  } } => jbyte,
	GetCharField,GetStaticCharField       |value| { unsafe { value.i as jchar  } } => jchar,
	GetShortField,GetStaticShortField     |value| { unsafe { value.i as jshort } } => jshort,
	GetIntField,GetStaticIntField         |value| { unsafe { value.i           } } => jint,
	GetLongField,GetStaticLongField       |value| { unsafe { value.j           } } => jlong,
	GetFloatField,GetStaticFloatField     |value| { unsafe { value.f           } } => jfloat,
	GetDoubleField,GetStaticDoubleField   |value| { unsafe { value.d           } } => jdouble,
);

macro_rules! impl_set_field {
    (
        $($name:ident,$static_name:ident ($jni_ty:ty) |$value:ident| $transformer:block),* $(,)?
    ) => {
        $(
            // --------------
            //   NON-STATIC
            // --------------

            #[allow(trivial_numeric_casts)]
            pub unsafe extern "system" fn $name(
                env: *mut JNIEnv,
                obj: jobject,
                fieldID: jfieldID,
                $value: $jni_ty,
            ) {
                let thread = JavaThread::current();
                assert_eq!(thread.env().raw(), env);

                let Some(obj) = (unsafe { obj.to_reference() }) else {
                    panic!("null object passed to `{}`", stringify!($name));
                };

                let Some(field) = (unsafe { field_ref_from_jfieldid(fieldID) }) else {
                    panic!("bad field ID");
                };

                obj.put_field_value(field, $transformer)
            }

            // --------------
            //     STATIC
            // --------------

            pub unsafe extern "system" fn $static_name(
                env: *mut JNIEnv,
                _clazz: jclass,
                fieldID: jfieldID,
                $value: $jni_ty,
            ) {
                let Some(field) = (unsafe { field_ref_from_jfieldid(fieldID) }) else {
                    panic!("Invalid field ID");
                };

                let mirror = field.class.mirror();

                mirror.put_field_value(field, $transformer)
            }
        )*
    }
}

#[rustfmt::skip]
impl_set_field!(
	SetObjectField,SetStaticObjectField (jobject)    |val| { Operand::Reference(unsafe { val.to_reference_maybe_null() }) },
	SetBooleanField,SetStaticBooleanField (jboolean) |val| { Operand::Int(jint::from(val))                                },
	SetByteField,SetStaticByteField (jbyte)          |val| { Operand::Int(jint::from(val))                                },
	SetCharField,SetStaticCharField (jchar)          |val| { Operand::Int(jint::from(val))                                },
	SetShortField,SetStaticShortField (jshort)       |val| { Operand::Int(jint::from(val))                                },
	SetIntField,SetStaticIntField (jint)             |val| { Operand::Int(val)                                            },
	SetLongField,SetStaticLongField (jlong)          |val| { Operand::Long(val)                                           },
	SetFloatField,SetStaticFloatField (jfloat)       |val| { Operand::Float(val)                                          },
	SetDoubleField,SetStaticDoubleField (jdouble)    |val| { Operand::Double(val)                                         },
);

// --------------
//     STATIC
// --------------

pub unsafe extern "system" fn GetStaticFieldID(
	env: *mut JNIEnv,
	clazz: jclass,
	name: *const c_char,
	sig: *const c_char,
) -> jfieldID {
	let thread = JavaThread::current();
	assert_eq!(thread.env().raw(), env);

	let Some(class) = (unsafe { clazz.to_reference() }) else {
		panic!("Invalid arguments to `GetStaticFieldID`");
	};

	match find_field(thread, class.extract_target_class(), name, sig, true) {
		Throws::Ok(f) => f,
		Throws::Exception(e) => {
			e.throw(thread);
			std::ptr::null_mut()
		},
	}
}
