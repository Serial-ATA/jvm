//! Utilities for interacting with `java.lang.Thread` instances

use crate::classes::AsClassInstanceRef;
use crate::objects::instance::Instance;
use crate::objects::instance::class::ClassInstanceRef;
use crate::objects::reference::Reference;
use crate::thread::JavaThread;

use classfile::FieldType;
use instructions::Operand;
use jni::sys::{jboolean, jlong};

/// Value for the `java.lang.Thread$FieldHolder#status` field
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ThreadStatus {
	New = 0,
	Runnable = 1,
	Sleeping = 2,
	InObjectWait = 3,
	InObjectWaitTimed = 4,
	Parked = 5,
	ParkedTimed = 6,
	BlockedOnMonitorEnter = 7,
	Terminated = 8,
}

impl ThreadStatus {
	const MAX: ThreadStatus = ThreadStatus::Terminated;
}

/// Initialize the `java.lang.Thread` object of the current thread
pub fn init_current() {
	let current_thread = JavaThread::current();
	let obj = current_thread
		.obj()
		.expect("current thread object should exist");

	set_eetop(
		obj.extract_class(),
		std::ptr::from_ref(current_thread) as jlong,
	);
	holder::set_threadStatus(
		holder(obj.extract_class()).extract_class(),
		ThreadStatus::Runnable,
	);
}

/// Wipe the thread's fields and mark it as terminated
pub fn terminate(thread: &'static JavaThread) {
	let obj = thread.obj().expect("thread object should exist");

	set_eetop(obj.extract_class(), 0);
	holder::set_threadStatus(
		holder(obj.extract_class()).extract_class(),
		ThreadStatus::Terminated,
	);
}

pub fn eetop<I: AsClassInstanceRef>(this: I) -> jlong {
	this.as_class_instance_ref()
		.get_field_value0(eetop_field_index())
		.expect_long()
}

pub fn set_eetop<I: AsClassInstanceRef>(this: I, value: jlong) {
	this.as_class_instance_ref()
		.put_field_value0(eetop_field_index(), Operand::Long(value))
}

/// `java.lang.Thread#name` field
pub fn name<I: AsClassInstanceRef>(this: I) -> Reference {
	this.as_class_instance_ref()
		.get_field_value0(name_field_index())
		.expect_reference()
}

pub fn set_name<I: AsClassInstanceRef>(this: I, value: ClassInstanceRef) {
	this.as_class_instance_ref().put_field_value0(
		name_field_index(),
		Operand::Reference(Reference::class(value)),
	)
}

/// `java.lang.Thread#holder` field
pub fn holder<I: AsClassInstanceRef>(this: I) -> Reference {
	this.as_class_instance_ref()
		.get_field_value0(holder_field_index())
		.expect_reference()
}

/// `java.lang.Thread#isDaemon()`
pub fn isDaemon<I: AsClassInstanceRef>(this: I) -> jboolean {
	holder::daemon(holder(this).extract_class())
}

crate::classes::field_module! {
	@CLASS java_lang_Thread;
	@SUBCLASS holder;

	@FIELDSTART
	/// `java.lang.Thread#eetop` field offset
	///
	/// Expected type: `jlong`
	@FIELD eetop: FieldType::Long,
	/// `java.lang.Thread#name` field offset
	///
	/// Expected type: `Reference` to `java.lang.String`
	@FIELD name: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/String"),
	/// `java.lang.Thread#holder` field offset
	///
	/// Expected type: `Reference` to `java.lang.Thread$FieldHolder`
	@FIELD holder: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/Thread$FieldHolder"),
}

pub mod holder {
	use super::*;
	use instructions::Operand;
	use jni::sys::{jint, jlong};

	pub fn stackSize<I: AsClassInstanceRef>(this: I) -> jlong {
		this.as_class_instance_ref()
			.get_field_value0(stackSize_field_index())
			.expect_long()
	}

	pub fn set_stackSize<I: AsClassInstanceRef>(this: I, stack_size: jlong) {
		this.as_class_instance_ref()
			.put_field_value0(stackSize_field_index(), Operand::Long(stack_size));
	}

	pub fn priority<I: AsClassInstanceRef>(this: I) -> jint {
		this.as_class_instance_ref()
			.get_field_value0(priority_field_index())
			.expect_int()
	}

	pub fn set_priority<I: AsClassInstanceRef>(this: I, priority: jint) {
		this.as_class_instance_ref()
			.put_field_value0(priority_field_index(), Operand::Int(priority));
	}

	pub fn daemon<I: AsClassInstanceRef>(this: I) -> bool {
		this.as_class_instance_ref()
			.get_field_value0(daemon_field_index())
			.expect_int()
			!= 0
	}

	pub fn set_daemon<I: AsClassInstanceRef>(this: I, daemon: bool) {
		this.as_class_instance_ref()
			.put_field_value0(daemon_field_index(), Operand::Int(jint::from(daemon)));
	}

	pub fn threadStatus<I: AsClassInstanceRef>(this: I) -> ThreadStatus {
		let value = this
			.as_class_instance_ref()
			.get_field_value0(threadStatus_field_index())
			.expect_int();

		// TODO: Would be nice to not panic here
		assert!(value <= ThreadStatus::MAX as jint);
		unsafe { std::mem::transmute(value) }
	}

	pub fn set_threadStatus<I: AsClassInstanceRef>(this: I, thread_status: ThreadStatus) {
		this.as_class_instance_ref().put_field_value0(
			threadStatus_field_index(),
			Operand::Int(thread_status as jint),
		);
	}

	crate::classes::field_module! {
		@CLASS java_lang_Thread_FieldHolder;

		@FIELDSTART
		/// `java.lang.Thread$FieldHolder#stackSize` field offset
		///
		/// Expected field type: `jlong`
		@FIELD stackSize: FieldType::Long,
		/// `java.lang.Thread$FieldHolder#priority` field offset
		///
		/// Expected field type: `jint`
		@FIELD priority: FieldType::Integer,
		/// `java.lang.Thread$FieldHolder#daemon` field offset
		///
		/// Expected field type: `jboolean`
		@FIELD daemon: FieldType::Boolean,
		/// `java.lang.Thread$FieldHolder#threadStatus` field offset
		///
		/// Expected field type: `jint`
		@FIELD threadStatus: FieldType::Integer,
	}
}
