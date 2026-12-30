use super::cp_types;
use crate::objects::class::ClassPtr;
use crate::objects::constant_pool::cp_types::{InvokeDynamicEntry, MethodEntry};
use crate::objects::field::Field;
use crate::objects::instance::class::ClassInstanceRef;
use crate::objects::reference::Reference;
use crate::symbols::Symbol;
use crate::thread::exceptions::{Exception, Throws};

use std::sync::RwLock;

use classfile::constant_pool::types::CpEntry;
use common::int_types::{s4, s8, u2};

#[derive(Copy, Clone)]
#[repr(C)]
pub union ResolvedEntry {
	pub integer: s4,
	pub double: f64,
	pub float: f32,
	pub long: s8,
	pub class: ClassPtr,
	pub class_name: Symbol,
	pub name_and_type: (Symbol, Symbol),
	pub constant_utf8: Symbol,
	pub field_ref: &'static Field,
	pub invoke_dynamic: InvokeDynamicEntry,
	pub method_ref: MethodEntry,
	pub method_handle: Reference,
	pub string: ClassInstanceRef,
}

enum ConstantPoolEntryValue {
	Failed(Exception),
	Resolved(ResolvedEntry),
	Pending,
}

pub(super) struct ConstantPoolEntry {
	value: RwLock<ConstantPoolEntryValue>,
}

impl ConstantPoolEntry {
	pub(super) fn new() -> Self {
		Self {
			value: RwLock::new(ConstantPoolEntryValue::Pending),
		}
	}

	fn get_or_resolve<T: cp_types::EntryType>(
		&self,
		resolver: impl FnOnce() -> Throws<ResolvedEntry>,
	) -> Throws<T::Resolved> {
		{
			let value = self.value.read().unwrap();
			match &*value {
				ConstantPoolEntryValue::Failed(e) => return Throws::Exception(e.clone()),
				ConstantPoolEntryValue::Resolved(resolved) => {
					return Throws::Ok(T::resolved_entry(*resolved));
				},
				ConstantPoolEntryValue::Pending => {},
			}
		}

		let result = resolver();

		let mut value = self.value.write().unwrap();
		match &*value {
			ConstantPoolEntryValue::Pending => match result {
				Throws::Ok(resolved) => {
					*value = ConstantPoolEntryValue::Resolved(resolved);
					Throws::Ok(T::resolved_entry(resolved))
				},
				Throws::Exception(e) => {
					*value = ConstantPoolEntryValue::Failed(e.clone());
					Throws::Exception(e)
				},
			},
			// Already resolved, just return the existing value
			ConstantPoolEntryValue::Failed(e) => Throws::Exception(e.clone()),
			ConstantPoolEntryValue::Resolved(resolved) => Throws::Ok(T::resolved_entry(*resolved)),
		}
	}

	/// Attempt to resolve this entry
	///
	/// # Exceptions
	///
	/// This will bubble up any exceptions from resolution. Any future interaction with this entry
	/// (unless overwritten) will produce the same exception.
	pub(super) fn resolve<T: cp_types::EntryType>(
		&self,
		class: ClassPtr,
		cp: &super::ConstantPool,
		index: u2,
	) -> Throws<T::Resolved> {
		self.get_or_resolve::<T>(|| T::resolve(class, cp, index))
	}

	/// Attempt to resolve this entry using a pre-extracted raw value
	///
	/// # Safety
	///
	/// The caller must ensure that the `value` is well-formed for this entry
	///
	/// # Exceptions
	///
	/// This will bubble up any exceptions from resolution. Any future interaction with this entry
	/// (unless overwritten) will produce the same exception.
	pub(super) unsafe fn resolve_with<T: cp_types::EntryType>(
		&self,
		class: ClassPtr,
		cp: &super::ConstantPool,
		index: u2,
		value: <T::RawEntryType as CpEntry<'_>>::Entry,
	) -> Throws<T::Resolved> {
		self.get_or_resolve::<T>(|| T::resolve_with(class, cp, index, value))
	}

	/// Set a new value for this entry
	///
	/// # Safety
	///
	/// The caller must ensure that the `resolved` type matches the expected type of this entry.
	pub(super) unsafe fn set_resolved(&self, resolved: ResolvedEntry) {
		*self.value.write().unwrap() = ConstantPoolEntryValue::Resolved(resolved);
	}
}
