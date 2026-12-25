use crate::classes;
use crate::native::jni::JniEnvExt;
use crate::native::jni::references::JObjectExt;
use crate::objects::instance::class::ClassInstanceRef;
use crate::objects::reference::Reference;
use crate::symbols::Symbol;

use std::borrow::Cow;
use std::collections::HashMap;
use std::ffi::c_char;
use std::sync::{LazyLock, RwLock};

use ::jni::env::JniEnv;
use ::jni::objects::JString;
use ::jni::sys::jbyte;
use byte_slice_cast::{AsByteSlice, AsSliceOf};
use common::int_types::{s1, u1, u2};
use native_macros::jni_call;

// TODO: This is controlled by a cli argument
// Compact strings are enabled by default
pub(crate) const COMPACT_STRINGS: bool = true;

pub const LATIN1: s1 = 0;
pub const UTF16: s1 = 1;

// TODO: Need to wipe the string pool when the instances fall out of scope

/// The collection of live, interned strings
///
/// This is a map of string hashes -> buckets of class instances. The reason being, [`StringHash`] is
/// modeled after `java.lang.String#hashCode()`, which is prone to collisions (e.g., `""` and `"\0"` produce equivalent hashes).
///
/// So the lookup is performed in two steps:
///
/// 1. Find the matching bucket by hash
/// 2. Find the matching string by content
static STRING_POOL: LazyLock<RwLock<HashMap<StringHash, Vec<ClassInstanceRef>>>> =
	LazyLock::new(|| RwLock::new(HashMap::new()));

fn lookup(hash: StringHash, eq: impl Fn(ClassInstanceRef) -> bool) -> Option<ClassInstanceRef> {
	let pool = STRING_POOL.read().unwrap();
	let bucket = pool.get(&hash)?;
	bucket.iter().copied().find(|&entry| eq(entry))
}

/// Compare a `java.lang.String` instance for equality with `bytes`
fn java_string_eq_latin1(instance: ClassInstanceRef, bytes: &[u1]) -> bool {
	let coder = classes::java::lang::String::coder(instance);
	let value = classes::java::lang::String::value(instance);
	let value_unsigned = value.as_slice::<jbyte>().as_byte_slice();

	match coder {
		LATIN1 => value_unsigned == bytes,
		UTF16 => {
			let utf16 = value_unsigned.as_slice_of::<u2>().unwrap();
			utf16.len() == bytes.len()
				&& utf16
					.iter()
					.zip(bytes.iter())
					.all(|(&u, &b)| u == u16::from(b))
		},
		_ => panic!("Invalid string coder `{coder}`"),
	}
}

/// Compare a `java.lang.String` instance for equality with `units`
fn java_string_eq_utf16(instance: ClassInstanceRef, units: &[u2]) -> bool {
	let coder = classes::java::lang::String::coder(instance);
	let value = classes::java::lang::String::value(instance);
	let value_unsigned = value.as_slice::<jbyte>().as_byte_slice();

	match coder {
		LATIN1 => {
			value_unsigned.len() == units.len()
				&& value_unsigned
					.iter()
					.zip(units.iter())
					.all(|(&b, &u)| u16::from(b) == u)
		},
		UTF16 => value_unsigned.as_slice_of::<u2>().unwrap() == units,
		_ => panic!("Invalid string coder `{coder}`"),
	}
}

/// Compare a `java.lang.String` instance for equality with `s`
fn java_string_eq_str(instance: ClassInstanceRef, s: &str) -> bool {
	let coder = classes::java::lang::String::coder(instance);
	let value = classes::java::lang::String::value(instance);
	let value_unsigned = value.as_slice::<jbyte>().as_byte_slice();

	match coder {
		LATIN1 => {
			if s.is_ascii() {
				value_unsigned == s.as_bytes()
			} else {
				s.chars().eq(value_unsigned.iter().map(|&b| char::from(b)))
			}
		},
		UTF16 => {
			let utf16 = value_unsigned.as_slice_of::<u2>().unwrap();
			s.encode_utf16().eq(utf16.iter().copied())
		},
		_ => panic!("Invalid string coder `{coder}`"),
	}
}

/// Compare two `java.lang.String` instances for equality
fn java_string_eq(a: ClassInstanceRef, b: ClassInstanceRef) -> bool {
	if a == b {
		return true;
	}

	let a_coder = classes::java::lang::String::coder(a);
	let a_value = classes::java::lang::String::value(a);
	let a_bytes = a_value.as_slice::<jbyte>().as_byte_slice();

	match a_coder {
		LATIN1 => java_string_eq_latin1(b, a_bytes),
		UTF16 => java_string_eq_utf16(b, a_bytes.as_slice_of::<u2>().unwrap()),
		_ => panic!("Invalid string coder `{a_coder}`"),
	}
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub struct StringHash(i32);

pub trait StringHashDerivable<T> {
	fn string_hash(value: &T) -> StringHash;
	fn equals_java_string(value: &T, instance: ClassInstanceRef) -> bool;
}

impl StringHashDerivable<String> for String {
	fn string_hash(value: &String) -> StringHash {
		<&str as StringHashDerivable<&str>>::string_hash(&value.as_str())
	}

	fn equals_java_string(value: &String, instance: ClassInstanceRef) -> bool {
		java_string_eq_str(instance, value.as_str())
	}
}
impl<'a> StringHashDerivable<&'a str> for &'a str {
	fn string_hash(value: &Self) -> StringHash {
		if value.is_ascii() {
			return <&[u1] as StringHashDerivable<&[u1]>>::string_hash(&value.as_bytes());
		}

		let mut h = 0_u32;
		for u in value.encode_utf16() {
			h = (31_u32.wrapping_mul(h)).wrapping_add(u32::from(u));
		}
		StringHash(h as i32)
	}

	fn equals_java_string(value: &Self, instance: ClassInstanceRef) -> bool {
		java_string_eq_str(instance, value)
	}
}
impl<'a> StringHashDerivable<Cow<'a, str>> for Cow<'a, str> {
	fn string_hash(value: &Cow<'a, str>) -> StringHash {
		<&str as StringHashDerivable<&str>>::string_hash(&&**value)
	}

	fn equals_java_string(value: &Cow<'a, str>, instance: ClassInstanceRef) -> bool {
		java_string_eq_str(instance, value)
	}
}
impl<'a> StringHashDerivable<&'a [u1]> for &'a [u1] {
	fn string_hash(value: &Self) -> StringHash {
		let mut h = 0_u32;
		for b in *value {
			h = (31_u32.wrapping_mul(h)).wrapping_add(u32::from(*b));
		}
		StringHash(h as i32)
	}

	fn equals_java_string(value: &Self, instance: ClassInstanceRef) -> bool {
		java_string_eq_latin1(instance, value)
	}
}
impl<'a> StringHashDerivable<&'a [u2]> for &'a [u2] {
	fn string_hash(value: &Self) -> StringHash {
		let mut h = 0_u32;
		for b in *value {
			h = (31_u32.wrapping_mul(h)).wrapping_add(u32::from(*b));
		}
		StringHash(h as i32)
	}

	fn equals_java_string(value: &Self, instance: ClassInstanceRef) -> bool {
		java_string_eq_utf16(instance, value)
	}
}

impl StringHashDerivable<Symbol> for Symbol {
	fn string_hash(value: &Self) -> StringHash {
		<&str as StringHashDerivable<&str>>::string_hash(&value.as_str())
	}

	fn equals_java_string(value: &Self, instance: ClassInstanceRef) -> bool {
		java_string_eq_str(instance, value.as_str())
	}
}

pub struct StringInterner<T>(T);

impl<T> StringInterner<T>
where
	T: StringHashDerivable<T>,
	T: Into<Symbol>,
{
	pub fn intern(string: T) -> ClassInstanceRef {
		let hash = <T as StringHashDerivable<T>>::string_hash(&string);

		if let Some(entry) = lookup(hash, |entry| {
			<T as StringHashDerivable<T>>::equals_java_string(&string, entry)
		}) {
			return entry;
		}

		let symbol: Symbol = string.into();
		let string = classes::java::lang::String::new(symbol);
		do_intern(hash, string)
	}
}

fn do_intern(hash: StringHash, string: ClassInstanceRef) -> ClassInstanceRef {
	// There's a chance that an equal string already exists in the pool, so now that we computed
	// the hash on string, we can return either the existing string or the new one.
	let mut pool = STRING_POOL.write().unwrap();
	let bucket = pool.entry(hash).or_default();
	if let Some(&existing) = bucket.iter().find(|&&entry| java_string_eq(entry, string)) {
		return existing;
	}

	bucket.push(string);
	string
}

#[jni_call]
pub extern "C" fn JVM_InternString(env: JniEnv, string: JString) -> JString {
	let thread = unsafe { env.thread() };

	if string.is_null() {
		return JString::null();
	}

	let string = unsafe { string.to_reference() }
		.expect("should be valid")
		.extract_class();

	let hash = classes::java::lang::String::hash(string);
	let hash_is_zero = classes::java::lang::String::hashIsZero(string);
	if (hash != 0 || hash_is_zero)
		&& let Some(interned_string) =
			lookup(StringHash(hash), |entry| java_string_eq(entry, string))
	{
		let ptr = thread
			.jni_refs()
			.allocate(Reference::class(interned_string));
		return unsafe { JString::from_raw(ptr) };
	}

	// Otherwise something's off, recompute the hash...

	let coder = classes::java::lang::String::coder(string);
	let value = classes::java::lang::String::value(string);

	let value = value.as_slice::<jbyte>();
	let value_unsigned = value.as_byte_slice();

	let computed_hash;
	if value_unsigned.is_empty() {
		classes::java::lang::String::set_hash(string, 0);
		classes::java::lang::String::set_hashIsZero(string, true);
		computed_hash = StringHash(0);
	} else {
		let hash = match coder {
			LATIN1 => <&[u1] as StringHashDerivable<&[u1]>>::string_hash(&value_unsigned),
			UTF16 => <&[u2] as StringHashDerivable<&[u2]>>::string_hash(
				&value_unsigned.as_slice_of::<u2>().unwrap(),
			),
			_ => panic!("Invalid string coder `{coder}`"),
		};

		classes::java::lang::String::set_hash(string, hash.0);
		classes::java::lang::String::set_hashIsZero(string, hash.0 == 0);
		computed_hash = hash;
	}

	let ptr = thread
		.jni_refs()
		.allocate(Reference::class(do_intern(computed_hash, string)));
	unsafe { JString::from_raw(ptr) }
}

#[jni_call(no_env, no_strict_types)]
pub extern "C" fn JVM_ReleaseUTF(_utf: *const c_char) {
	todo!()
}
