use super::cp_types;
use crate::objects::class::ClassPtr;
use crate::objects::constant_pool::cp_types::{InvokeDynamicEntry, MethodEntry};
use crate::objects::field::Field;
use crate::objects::reference::Reference;
use crate::symbols::Symbol;
use crate::thread::exceptions::{Exception, Throws, throw};

use std::sync::Mutex;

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
	pub string: Symbol,
}

enum ConstantPoolEntryValue {
	Failed(Exception),
	Resolved(ResolvedEntry),
	Pending,
}

pub(super) struct ConstantPoolEntry {
	value: Mutex<ConstantPoolEntryValue>,
}

impl ConstantPoolEntry {
	pub(super) fn new() -> Self {
		Self {
			value: Mutex::new(ConstantPoolEntryValue::Pending),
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
		let Ok(mut value) = self.value.try_lock() else {
			throw!(@DEFER VirtualMachineError, "re-entrant resolution")
		};

		match &*value {
			ConstantPoolEntryValue::Failed(e) => Throws::Exception(e.clone()),
			ConstantPoolEntryValue::Resolved(resolved) => Throws::Ok(T::resolved_entry(*resolved)),
			ConstantPoolEntryValue::Pending => match T::resolve(class, cp, index) {
				Throws::Ok(resolved) => {
					*value = ConstantPoolEntryValue::Resolved(resolved);
					Throws::Ok(T::resolved_entry(resolved))
				},
				Throws::Exception(e) => {
					*value = ConstantPoolEntryValue::Failed(e.clone());
					Throws::Exception(e)
				},
			},
		}
	}

	/// Attempt to overwrite the value in the entry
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
		let Ok(mut value_field) = self.value.try_lock() else {
			throw!(@DEFER VirtualMachineError, "re-entrant resolution")
		};

		match T::resolve_with(class, cp, index, value) {
			Throws::Ok(resolved) => {
				*value_field = ConstantPoolEntryValue::Resolved(resolved);
				Throws::Ok(T::resolved_entry(resolved))
			},
			Throws::Exception(e) => {
				*value_field = ConstantPoolEntryValue::Failed(e.clone());
				Throws::Exception(e)
			},
		}
	}

	/// Set a new value for this entry
	///
	/// # Safety
	///
	/// The caller must ensure that the `resolved` type matches the expected type of this entry.
	pub(super) unsafe fn set_resolved(&self, resolved: ResolvedEntry) {
		*self.value.lock().unwrap() = ConstantPoolEntryValue::Resolved(resolved);
	}
}
