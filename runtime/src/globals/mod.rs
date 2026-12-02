pub mod classes;
pub mod mirrors;
pub mod threads;

use crate::objects::instance::array::TypeCode;
use crate::symbols::{Symbol, sym};

use classfile::FieldType;

/// Primitive type names, as they would appear in Java source code
///
/// <https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-2.html#jvms-2.3>
pub const PRIMITIVE_TYPE_NAMES_TO_FIELD_TYPES: &[(&str, FieldType)] = &[
	("boolean", FieldType::Boolean),
	("char", FieldType::Character),
	("float", FieldType::Float),
	("double", FieldType::Double),
	("byte", FieldType::Byte),
	("short", FieldType::Short),
	("int", FieldType::Integer),
	("long", FieldType::Long),
	("void", FieldType::Void),
];

/// A `BaseType`, as in a primitive type as it would appear in a descriptor string
///
/// <https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-4.html#jvms-BaseType>
pub const BASE_TYPES_TO_FIELD_TYPES: &[(&str, FieldType)] = &[
	("Z", FieldType::Boolean),
	("C", FieldType::Character),
	("F", FieldType::Float),
	("D", FieldType::Double),
	("B", FieldType::Byte),
	("S", FieldType::Short),
	("I", FieldType::Integer),
	("J", FieldType::Long),
	("V", FieldType::Void),
];

/// Same as [`BASE_TYPES_TO_FIELD_TYPES`], but with symbols
pub const BASE_TYPE_SYMBOLS_TO_FIELD_TYPES: &[(Symbol, FieldType)] = &[
	(sym!(bool_code), FieldType::Boolean),
	(sym!(char_code), FieldType::Character),
	(sym!(float_code), FieldType::Float),
	(sym!(double_code), FieldType::Double),
	(sym!(byte_code), FieldType::Byte),
	(sym!(short_code), FieldType::Short),
	(sym!(int_code), FieldType::Integer),
	(sym!(long_code), FieldType::Long),
	(sym!(void_code), FieldType::Void),
];

/// The type _codes_ of all the primitives (e.g., `I`, `J`, etc.)
pub const PRIMITIVE_TYPE_CODES: &[Symbol] = &[
	sym!(bool_code),
	sym!(byte_code),
	sym!(char_code),
	sym!(double_code),
	sym!(float_code),
	sym!(int_code),
	sym!(long_code),
	sym!(short_code),
];

/// Mapping of primitive type codes to [`TypeCode`]s (e.g., `I` -> [`TypeCode::Int`])
pub const PRIMITIVE_TYPE_CODES_TO_ARRAY_CODES: &[(Symbol, TypeCode)] = &[
	(sym!(bool_code), TypeCode::Boolean),
	(sym!(byte_code), TypeCode::Byte),
	(sym!(char_code), TypeCode::Char),
	(sym!(double_code), TypeCode::Double),
	(sym!(float_code), TypeCode::Float),
	(sym!(int_code), TypeCode::Int),
	(sym!(long_code), TypeCode::Long),
	(sym!(short_code), TypeCode::Short),
];
