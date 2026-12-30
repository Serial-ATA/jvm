use crate::accessflags::ClassAccessFlags;
use crate::attribute::resolved::{
	ResolvedBootstrapMethod, ResolvedEnclosingMethod, ResolvedInnerClass, ResolvedSignature,
};
use crate::attribute::{
	Attribute, AttributeType, RuntimeVisibleAnnotations, RuntimeVisibleTypeAnnotations, SourceFile,
};
use crate::constant_pool::types::{ClassNameEntry, ConstantPoolEntryError, raw as raw_types};
use crate::constant_pool::{self, ConstantPool};
use crate::fieldinfo::FieldInfo;
use crate::methodinfo::MethodInfo;
use crate::parse::error::Result;

use std::borrow::Cow;
use std::io::Read;

use common::int_types::{u1, u2};

// https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-4.html#jvms-4.1
#[derive(Debug, Clone, PartialEq)]
pub struct ClassFile {
	pub minor_version: u2,
	pub major_version: u2,
	pub constant_pool: ConstantPool,
	pub access_flags: ClassAccessFlags,
	pub this_class: u2,
	pub super_class: u2,
	pub interfaces: Vec<u2>,
	pub fields: Vec<FieldInfo>,
	pub methods: Vec<MethodInfo>,
	pub attributes: Vec<Attribute>,
}

impl ClassFile {
	pub fn read_from<R: Read>(reader: &mut R) -> Result<Self> {
		crate::parse::parse_class(reader)
	}

	/// The name of the superclass, if any
	///
	/// # Errors
	///
	/// See [`ConstantPool::get()`]
	pub fn super_class(
		&self,
	) -> std::result::Result<Option<Cow<'_, [u1]>>, ConstantPoolEntryError> {
		// For a class, the value of the super_class item either must be zero or must be a valid
		// index into the constant_pool table.
		let super_class_index = self.super_class;

		let mut super_class = None;

		// If the value of the super_class item is zero, then this class file must represent
		// the class Object, the only class or interface without a direct superclass.
		//
		// That verification isn't done here, though.
		if super_class_index != 0 {
			super_class = Some(
				self.constant_pool
					.get::<constant_pool::types::raw::RawClassName>(super_class_index)?,
			);
		}

		Ok(super_class.map(|class| class.name))
	}

	/// The names of all the superinterfaces of this class
	pub fn super_interfaces(
		&self,
	) -> impl Iterator<Item = std::result::Result<Cow<'_, [u1]>, ConstantPoolEntryError>> {
		self.interfaces
			.iter()
			.map(|index| self.constant_pool.get::<raw_types::RawClassName>(*index))
			.map(|class| class.map(|class| class.name))
	}

	/// The generic signature of the class, if applicable
	///
	/// # Errors
	///
	/// See [`ConstantPool::get()`]
	pub fn signature(
		&self,
	) -> std::result::Result<Option<ResolvedSignature<'_>>, ConstantPoolEntryError> {
		for attr in &self.attributes {
			let Some(signature) = attr.signature() else {
				continue;
			};

			return Ok(Some(ResolvedSignature::resolve_from(
				signature,
				&self.constant_pool,
			)?));
		}

		Ok(None)
	}

	pub fn source_file_index(&self) -> Option<u2> {
		for attr in &self.attributes {
			if let AttributeType::SourceFile(SourceFile { sourcefile_index }) = attr.info {
				return Some(sourcefile_index);
			}
		}

		None
	}

	pub fn enclosing_method(
		&self,
	) -> std::result::Result<Option<ResolvedEnclosingMethod<'_>>, ConstantPoolEntryError> {
		for attr in &self.attributes {
			let Some(enclosing_method) = attr.enclosing_method() else {
				continue;
			};

			return Ok(Some(ResolvedEnclosingMethod::resolve_from(
				enclosing_method,
				&self.constant_pool,
			)?));
		}

		Ok(None)
	}

	pub fn inner_classes(
		&self,
	) -> Option<
		impl ExactSizeIterator<
			Item = std::result::Result<ResolvedInnerClass<'_>, ConstantPoolEntryError>,
		> + use<'_>,
	> {
		for attr in &self.attributes {
			let Some(inner_classes) = attr.inner_classes() else {
				continue;
			};

			let iter = inner_classes
				.classes
				.iter()
				.copied()
				.map(move |inner_class| {
					ResolvedInnerClass::resolve_from(inner_class, &self.constant_pool)
				});

			return Some(iter);
		}

		None
	}

	pub fn nest_host_index(&self) -> Option<u2> {
		for attr in &self.attributes {
			let Some(nest_host) = attr.nest_host() else {
				continue;
			};

			return Some(nest_host.host_class_index);
		}

		None
	}

	pub fn nest_members(
		&self,
	) -> Option<
		impl Iterator<Item = std::result::Result<ClassNameEntry<'_>, ConstantPoolEntryError>> + use<'_>,
	> {
		for attr in &self.attributes {
			let Some(nest_members) = attr.nest_members() else {
				continue;
			};

			let iter = nest_members
				.classes
				.iter()
				.map(|index| self.constant_pool.get::<raw_types::RawClassName>(*index));

			return Some(iter);
		}

		None
	}

	pub fn bootstrap_methods(
		&self,
	) -> Option<
		impl Iterator<Item = std::result::Result<ResolvedBootstrapMethod, ConstantPoolEntryError>>
		+ use<'_>,
	> {
		for attr in &self.attributes {
			let Some(bootstrap_methods) = attr.bootstrap_methods() else {
				continue;
			};

			let iter = bootstrap_methods
				.bootstrap_methods
				.iter()
				.map(move |bsm| ResolvedBootstrapMethod::resolve_from(bsm, &self.constant_pool));

			return Some(iter);
		}

		None
	}

	/// All the runtime visible annotations of the class
	pub fn runtime_visible_annotations(&self) -> Option<&RuntimeVisibleAnnotations> {
		self.attributes
			.iter()
			.find_map(Attribute::runtime_visible_annotations)
	}

	/// All the runtime visible type annotations of the class
	pub fn runtime_visible_type_annotations(&self) -> Option<&RuntimeVisibleTypeAnnotations> {
		self.attributes
			.iter()
			.find_map(Attribute::runtime_visible_type_annotations)
	}

	/// The permitted subclasses for `sealed` classes
	pub fn permitted_subclasses(&self) -> Option<impl ExactSizeIterator<Item = u2>> {
		self.attributes.iter().find_map(|attr| {
			attr.permitted_subclasses()
				.map(|permitted_classes| permitted_classes.classes.iter().copied())
		})
	}
}
