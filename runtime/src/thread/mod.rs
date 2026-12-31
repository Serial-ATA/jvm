pub mod exceptions;
pub mod frame;
use frame::stack::{FrameStack, StackFrame};
mod builder;
pub use builder::JavaThreadBuilder;
mod hash;
pub mod pool;
pub mod stack;

use crate::classes::java::lang::Thread::ThreadStatus;
use crate::interpreter::Interpreter;
use crate::logging::info;
use crate::native::jni::invocation_api::new_env;
use crate::native::jni::references::{JObjectExt, JniObjectStorage};
use crate::native::jvm::strings::StringInterner;
use crate::objects::instance::class::{ClassInstance, ClassInstanceRef};
use crate::objects::instance::object::Object;
use crate::objects::method::Method;
use crate::objects::reference::Reference;
use crate::symbols::sym;
use crate::thread::exceptions::{Exception, ExceptionKind, Throws};
use crate::thread::frame::Frame;
use crate::thread::stack::{ThreadStack, ThreadStackHandle};
use crate::{classes, enabled, globals, java_call};

use std::cell::{Cell, UnsafeCell};
use std::mem::DropGuard;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicIsize, AtomicPtr, AtomicU8, Ordering};

use ::jni::env::JniEnv;
use ::jni::sys::JNIEnv;
use classfile::FieldType;
use classfile::accessflags::MethodAccessFlags;
use instructions::{Operand, StackLike};

#[thread_local]
static CURRENT_JAVA_THREAD: Cell<Option<&'static JavaThread>> = Cell::new(None);

/// The state of a [`JavaThread`]
///
/// This is distinct from [`ThreadStatus`], which is the status on the `java.lang.Thread` instance.
///
/// [`ThreadStatus`]: classes::java::lang::Thread::ThreadStatus
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum JavaThreadState {
	/// Executing Java code
	Running = 0,
	/// Unwinding the frame stack to find an exception handler
	///
	/// See [`JavaThread::handle_pending_exception()`]
	Unwinding = 1,
	/// In the process of exiting, see [`JavaThread::exit()`]
	Exiting = 2,
	/// Thread has finished exiting, see [`JavaThread::exit()`]
	Terminated = 3,
}

#[derive(Copy, Clone, Debug)]
pub enum ControlFlow {
	Continue,
	Break,
	ExceptionThrown,
}

#[repr(C)]
pub struct JavaThread {
	env: JNIEnv,
	obj: UnsafeCell<Option<Reference>>,
	os_thread: OnceLock<std::thread::Thread>,

	hash_state: Cell<hash::HashState>,

	control_flow: UnsafeCell<ControlFlow>,

	// https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-2.html#jvms-2.5.1
	// Each Java Virtual Machine thread has its own pc (program counter) register [...]
	// the pc register contains the address of the Java Virtual Machine instruction currently being executed
	pub pc: AtomicIsize,
	operand_stack: UnsafeCell<ThreadStack>,
	frame_stack: FrameStack,

	remaining_operand: UnsafeCell<Option<Operand<Reference>>>,

	pending_exception: UnsafeCell<Option<Reference>>,
	state: AtomicU8,

	/// `java.lang.Thread#scopedValueCache()`
	scoped_value_cache: AtomicPtr<()>,

	/// Live JNI object references, local to this thread
	///
	/// See [`Self::jni_refs()`]
	jni_refs: JniObjectStorage,

	/// Used in tests to prevent this thread from actually running any Java code
	#[cfg(feature = "test-utils")]
	pub sealed: std::sync::atomic::AtomicBool,
}

// TODO: This isn't *actually* safe, but the way it's currently used is
unsafe impl Sync for JavaThread {}
unsafe impl Send for JavaThread {}

impl PartialEq for JavaThread {
	fn eq(&self, other: &Self) -> bool {
		self.env == other.env
	}
}

/// Global accessors
impl JavaThread {
	// Used in `JavaThreadBuilder::finish`
	fn new(obj: Option<Reference>, stack_size: usize) -> Throws<Self> {
		let operand_stack = UnsafeCell::new(ThreadStack::new(stack_size)?);

		Throws::Ok(JavaThread {
			env: unsafe { new_env() },
			obj: UnsafeCell::new(obj),
			os_thread: OnceLock::new(),

			hash_state: Cell::new(hash::HashState::new()),

			control_flow: UnsafeCell::new(ControlFlow::Continue),

			pc: AtomicIsize::new(0),
			operand_stack,
			frame_stack: FrameStack::new(),
			remaining_operand: UnsafeCell::new(None),

			pending_exception: UnsafeCell::new(None),
			state: AtomicU8::new(JavaThreadState::Running as u8),

			scoped_value_cache: AtomicPtr::null(),

			jni_refs: JniObjectStorage::default(),

			#[cfg(feature = "test-utils")]
			sealed: std::sync::atomic::AtomicBool::new(false),
		})
	}

	/// Get the `JavaThread` associated with `env`
	///
	/// # Safety
	///
	/// The caller must ensure that `env` is a pointer obtained from [`Self::env()`], and that it is
	/// valid for the current thread.
	pub unsafe fn for_env(env: *const JNIEnv) -> *mut JavaThread {
		unsafe {
			let ptr = env.sub(core::mem::offset_of!(JavaThread, env));
			ptr.cast::<Self>().cast_mut()
		}
	}

	/// Get a pointer to the current `JavaThread` for this thread
	pub fn current_ptr() -> *const JavaThread {
		match Self::current_opt() {
			None => std::ptr::null(),
			Some(thread) => thread,
		}
	}

	/// Get the current `JavaThread` for this thread
	///
	/// # Panics
	///
	/// This will panic if there is no `JavaThread` available, which is only possible on an
	/// uninitialized thread.
	#[cfg(not(feature = "test-utils"))] // Tests have a custom impl, see src/test_utils/thread.rs
	pub fn current() -> &'static JavaThread {
		Self::current_opt().expect("current JavaThread should be available")
	}

	/// Get the current `JavaThread` for this thread
	///
	/// This will return `None` if there is no `JavaThread` available.
	pub fn current_opt() -> Option<&'static JavaThread> {
		CURRENT_JAVA_THREAD.get()
	}

	/// Sets the current Java [`JavaThread`]
	///
	/// # Panics
	///
	/// This will panic if there is already a current thread set
	pub fn set_current_thread(thread: &'static JavaThread) {
		CURRENT_JAVA_THREAD.update(|current| {
			assert!(
				current.is_none(),
				"attempting to overwrite an existing JavaThread"
			);
			Some(thread)
		});
	}

	/// Remove the current [`JavaThread`] for this thread
	///
	/// # Safety
	///
	/// This must only be called when no active references to the thread exist.
	/// This is only to be used in [`DetachCurrentThread`].
	///
	/// [`DetachCurrentThread`]: crate::native::jni::invocation_api::DetachCurrentThread
	pub unsafe fn unset_current_thread() {
		CURRENT_JAVA_THREAD.update(|current| {
			assert!(
				current.is_some(),
				"JavaThread already unset (how was this called?)"
			);
			None
		});
	}
}

// Actions for the related `java.lang.Thread` instance
impl JavaThread {
	/// Spawn the thread and begin executing its Java code
	///
	/// This is used in [`JavaThreadBuilder::finish()`], which is called from the
	/// JNI `AttachCurrentThread`. The `main` thread does NOT ever call this.
	pub(crate) fn start(&'static self) {
		let obj = self.obj().expect("obj should exist");
		classes::java::lang::Thread::set_eetop(
			obj.extract_class(),
			std::ptr::from_ref(self) as jni::sys::jlong,
		);
		self.set_status(ThreadStatus::Runnable);

		std::thread::spawn(move || {
			self.os_thread
				.set(std::thread::current())
				.expect("should only be set once");

			JavaThread::set_current_thread(self);

			// Call `java.lang.Thread#run` with the obj associated with this `JavaThread`.
			let obj = self.obj().expect("obj should exist");

			let thread_class = globals::classes::java_lang_Thread();
			let run_method = thread_class
				.resolve_method_step_two(sym!(run_name), sym!(void_method_signature))
				.unwrap();

			let _ = java_call!(self, run_method, Operand::Reference(obj));

			self.exit(false);

			// SAFETY: No active references to the thread exist now
			unsafe { JavaThread::unset_current_thread() };
		});
	}

	/// Allocates a new `java.lang.Thread` for this `JavaThread`
	///
	/// This is called from the JNI `AttachCurrentThread`/`AttachCurrentThreadAsDaemon`.
	pub fn attach_thread_obj(
		&'static self,
		name: Option<&str>,
		thread_group: Reference,
		daemon: bool,
	) -> Throws<()> {
		let thread_class = crate::globals::classes::java_lang_Thread();
		let thread_instance = Reference::class(ClassInstance::new(thread_class));

		// Set the obj early, since the java.lang.Thread constructor calls Thread#current.
		self.set_obj(thread_instance);
		let obj = self.obj().unwrap();

		classes::java::lang::Thread::set_eetop(
			obj.extract_class(),
			JavaThread::current_ptr() as jni::sys::jlong,
		);

		if let Some(name) = name {
			let name_obj = StringInterner::intern(name);
			let init_method = thread_class
				.vtable()
				.find(
					sym!(object_initializer_name),
					sym!(ThreadGroup_String_void_signature),
					MethodAccessFlags::NONE,
				)
				.unwrap();

			java_call!(
				self,
				init_method,
				Operand::Reference(thread_instance),
				Operand::Reference(thread_group),
				Operand::Reference(Reference::class(name_obj)),
			)?;
		} else {
			let init_method = thread_class
				.vtable()
				.find(
					sym!(object_initializer_name),
					sym!(ThreadGroup_Runnable_void_signature),
					MethodAccessFlags::NONE,
				)
				.unwrap();

			java_call!(
				self,
				init_method,
				Operand::Reference(thread_instance),
				Operand::Reference(thread_group),
				Operand::Reference(Reference::null())
			)?;
		}

		if daemon {
			unimplemented!("jni::AttachCurrentThreadAsDaemon");
		}

		classes::java::lang::Thread::init_current();
		self.os_thread
			.set(std::thread::current())
			.expect("should only be set once");

		Throws::Ok(())
	}

	pub fn set_obj(&self, obj: Reference) {
		let obj_ptr = self.obj.get();

		// SAFETY: The object is an `Option`, so it's always initialized with *something*
		let obj_opt = unsafe { &*obj_ptr };
		assert!(obj_opt.is_none());

		unsafe {
			*obj_ptr = Some(obj);
		}
	}

	pub fn obj(&self) -> Option<Reference> {
		let obj_ptr = self.obj.get();

		// SAFETY: The object is an `Option`, so it's always initialized with *something*
		let obj_opt = unsafe { &*obj_ptr };
		*obj_opt
	}

	pub fn name(&self) -> String {
		let Some(obj) = self.obj() else {
			return String::from("Unknown thread");
		};

		let name = classes::java::lang::Thread::name(obj.extract_class());
		if name.is_null() {
			return String::from("<un-named>");
		}

		classes::java::lang::String::extract(name.extract_class())
	}

	/// Set the thread status
	///
	/// See `java.lang.Thread$FieldHolder#threadStatus`
	pub fn set_status(&self, status: ThreadStatus) {
		let obj = self.obj().unwrap();
		classes::java::lang::Thread::holder::set_threadStatus(
			classes::java::lang::Thread::holder(obj.extract_class()).extract_class(),
			status,
		);
	}

	/// Get the thread status
	///
	/// See `java.lang.Thread$FieldHolder#threadStatus`
	pub fn status(&self) -> ThreadStatus {
		let obj = self.obj().unwrap();
		classes::java::lang::Thread::holder::threadStatus(
			classes::java::lang::Thread::holder(obj.extract_class()).extract_class(),
		)
	}

	/// Run `f`, under the thread status `status`
	///
	/// This will update the `java.lang.Thread$FieldHolder#threadStatus` for the duration of `f`,
	/// then restore the previous status.
	pub fn with_status<F, T>(&self, status: ThreadStatus, f: F) -> T
	where
		F: FnOnce(&Self) -> T,
	{
		let _guard = DropGuard::new(self.status(), |old| {
			self.set_status(old);
		});

		self.set_status(status);
		f(self)
	}

	/// Get a reference to the `scopedValueCache`
	///
	/// See `java.lang.Thread#scopedValueCache`
	pub fn scoped_value_cache(&self) -> Reference {
		let ptr = self.scoped_value_cache.load(Ordering::SeqCst);
		unsafe { Reference::from_raw(ptr) }
	}

	/// Set the `scopedValueCache`
	///
	/// See `java.lang.Thread#scopedValueCache`
	pub fn set_scoped_value_cache(&self, obj: Reference) {
		self.scoped_value_cache
			.store(obj.raw_tagged().cast_mut(), Ordering::SeqCst);
	}
}

impl JavaThread {
	/// Get a pointer to the associated [`JNIEnv`]
	pub fn env(&'static self) -> JniEnv {
		unsafe {
			JniEnv::from_raw(
				std::ptr::from_ref(self).add(core::mem::offset_of!(JavaThread, env)) as _,
			)
		}
	}

	/// Get the handle to this thread's OS thread, if it was started
	pub fn handle(&self) -> Option<std::thread::Thread> {
		self.os_thread.get().cloned()
	}

	/// Get the frame stack for this thread
	#[inline]
	pub fn frame_stack(&self) -> &FrameStack {
		&self.frame_stack
	}

	/// Get the operand stack for this thread
	#[inline]
	pub fn stack(&self) -> ThreadStackHandle {
		ThreadStackHandle::new(self.operand_stack.get())
	}

	/// Get the live JNI object references for this thread
	///
	/// NOTE: [`JniObjectStorage`] can only be used in `native/jni/references.rs`
	pub fn jni_refs(&self) -> &JniObjectStorage {
		&self.jni_refs
	}

	/// Get the current state of this thread
	pub fn state(&self) -> JavaThreadState {
		// SAFETY: The state is only ever set by `set_state`, which restrict the values to valid
		//         variants
		unsafe { std::mem::transmute(self.state.load(Ordering::Acquire)) }
	}

	/// Set the state of this thread
	pub fn set_state(&self, state: JavaThreadState) {
		self.state.store(state as u8, Ordering::Release);
	}

	/// Whether this thread has terminated
	pub fn is_terminated(&self) -> bool {
		self.state() == JavaThreadState::Terminated
	}

	/// Whether this thread is a daemon thread
	pub fn is_daemon(&self) -> bool {
		let Some(obj) = self.obj() else {
			return false;
		};

		classes::java::lang::Thread::isDaemon(obj)
	}

	pub fn set_remaining_operand(&self, operand: Option<Operand<Reference>>) {
		let remaining_operand_ptr = self.remaining_operand.get();

		let remaining_operand_opt = unsafe { &*remaining_operand_ptr };
		assert!(remaining_operand_opt.is_none());

		unsafe {
			*remaining_operand_ptr = operand;
		}
	}

	fn take_remaining_operand(&self) -> Option<Operand<Reference>> {
		let remaining_operand_ptr = self.remaining_operand.get();
		let remaining_operand_opt = unsafe { &mut *remaining_operand_ptr };
		remaining_operand_opt.take()
	}

	/// Manually invoke a method and get its return value
	///
	/// This will run the method on the current thread, separate from normal execution. This is used
	/// by [`java_call!`](crate::java_call) to allow us to manually invoke methods in the runtime.
	pub fn invoke_method_scoped(
		&'static self,
		method: &'static Method,
	) -> Option<Operand<Reference>> {
		#[cfg(feature = "test-utils")]
		{
			self.assert_not_sealed();
		}

		let saved_sp = self.stack().len() - method.parameter_stack_size();

		self.stash_and_reset_pc();
		self.frame_stack.push(StackFrame::Fake);

		self.invoke_method(method);

		if !method.is_native() {
			let mut interpreter = Interpreter::default();
			loop {
				match self.control_flow() {
					ControlFlow::Continue => {
						if let Some(current_frame) = self.frame_stack.current() {
							interpreter.instruction(current_frame.expect_java());
							continue;
						}

						// Thread finished execution normally
						break;
					},
					ControlFlow::ExceptionThrown => {
						self.on_exception();
						if self.has_pending_exception() {
							break; // Pass it back up to the caller
						}
					},
					ControlFlow::Break => {
						break;
					},
				}
			}
		}

		let ret = self.take_remaining_operand();
		// Will pop the dummy frame for us
		if self.has_pending_exception() {
			self.frame_stack.pop_dummy();
			self.stack().set_stack_pointer(saved_sp);
			self.restore_pc();
		} else {
			self.drop_to_previous_frame(None, true);
		}

		if self.frame_stack.current().is_none() {
			// End of invocation
			self.stash_and_reset_pc();
		}

		ret
	}

	pub fn invoke_method(&'static self, method: &'static Method) {
		#[cfg(feature = "test-utils")]
		{
			self.assert_not_sealed();
		}

		if method.is_abstract() {
			Exception::new(ExceptionKind::AbstractMethodError).throw(self);
			return;
		}

		if method.is_native() {
			self.invoke_native(method);
			return;
		}

		match Frame::new(self, method) {
			Throws::Ok(frame) => {
				self.stash_and_reset_pc();
				self.frame_stack.push(StackFrame::Real(frame));
			},
			Throws::Exception(exception) => {
				exception.throw(self);
			},
		}
	}

	#[cfg(not(feature = "libffi"))]
	fn invoke_native(&'static self, method: &'static Method) {
		unimplemented!("non-libffi native calls");
	}

	#[cfg(feature = "libffi")]
	fn invoke_native(&'static self, method: &'static Method) {
		use ::jni::sys::{
			jboolean, jbyte, jchar, jdouble, jfloat, jint, jlong, jobject, jshort, jvalue,
		};
		use libffi::low::CodePtr;
		use libffi::middle::Arg;

		// Try to lookup and set the method prior to calling. This _might_ call into Java code, so
		// we can't create or push the native frame just yet...
		let fn_ptr;
		match crate::native::lookup::lookup_native_method(method, self) {
			Throws::Ok(ptr) => fn_ptr = ptr,
			Throws::Exception(e) => {
				e.throw(self);
				return;
			},
		}

		match Frame::new(self, method) {
			Throws::Ok(frame) => {
				self.stash_and_reset_pc();
				self.frame_stack.push(StackFrame::Real(frame));
			},
			Throws::Exception(e) => {
				e.throw(self);
				return;
			},
		}

		let cif = method.prepare_cif();

		// + JniEnv + JObject/JClass
		let total_args = method.parameter_count() as usize + 2;

		// `Arg::new()` takes a reference to each argument, so we need to allocate two buffers: one
		// to hold the actual `jvalue`s, and another to hold the `Arg`s referencing them
		let mut args = Vec::with_capacity(total_args);

		// JniEnv
		args.push(jvalue {
			l: self.env().raw() as jobject,
		});

		let mut stack = self.stack();
		let new_sp = stack.len() - method.parameter_stack_size();

		let mut stack_args = stack
			.slice(new_sp..)
			.iter()
			// Drop empty slots for category 2 types
			.filter(|op| **op != Operand::Empty);

		// JClass/JObject
		let receiver = if method.is_static() {
			self.jni_refs().allocate(method.class())
		} else {
			let this_ref = stack_args
				.next()
				.expect("should have a receiver")
				.expect_reference();
			self.jni_refs().allocate(this_ref)
		};
		args.push(jvalue { l: receiver });

		for (ty, arg) in method.descriptor.parameters.iter().zip(stack_args) {
			let val = match (ty, arg) {
				(FieldType::Byte, Operand::Int(val)) => jvalue { b: *val as jbyte },
				(FieldType::Boolean, Operand::Int(val)) => jvalue { z: *val != 0 },
				(FieldType::Short, Operand::Int(val)) => jvalue { s: *val as jshort },
				(FieldType::Character, Operand::Int(val)) => jvalue { c: *val as jchar },
				(FieldType::Integer, Operand::Int(val)) => jvalue { i: *val },
				(FieldType::Float, Operand::Float(val)) => jvalue { f: *val },
				(FieldType::Double, Operand::Double(val)) => jvalue { d: *val },
				(FieldType::Long, Operand::Long(val)) => jvalue { j: *val },
				(FieldType::Object(_) | FieldType::Array(_), Operand::Reference(r)) => jvalue {
					l: self.jni_refs().allocate(*r),
				},
				_ => unreachable!("mismatched operand {arg:?} for parameter type {ty:?}"),
			};
			args.push(val);
		}

		// Now we can pop the parameters...
		stack.set_stack_pointer(new_sp);

		let ffi_args: Vec<Arg<'_>> = args.iter().map(Arg::new).collect();
		let code_ptr = CodePtr::from_ptr(fn_ptr.into());
		let ret = unsafe {
			match method.descriptor.return_type {
				FieldType::Byte => {
					Some(Operand::Int(cif.call::<jbyte>(code_ptr, &ffi_args).into()))
				},
				FieldType::Character => {
					Some(Operand::Int(cif.call::<jchar>(code_ptr, &ffi_args).into()))
				},
				FieldType::Double => {
					Some(Operand::Double(cif.call::<jdouble>(code_ptr, &ffi_args)))
				},
				FieldType::Float => Some(Operand::Float(cif.call::<jfloat>(code_ptr, &ffi_args))),
				FieldType::Integer => Some(Operand::Int(cif.call::<jint>(code_ptr, &ffi_args))),
				FieldType::Long => Some(Operand::Long(cif.call::<jlong>(code_ptr, &ffi_args))),
				FieldType::Short => {
					Some(Operand::Int(cif.call::<jshort>(code_ptr, &ffi_args).into()))
				},
				FieldType::Boolean => Some(Operand::Int(
					cif.call::<jboolean>(code_ptr, &ffi_args).into(),
				)),
				FieldType::Void => {
					cif.call::<()>(code_ptr, &ffi_args);
					None
				},
				FieldType::Object(_) | FieldType::Array(_) => {
					let jobject = cif.call::<jobject>(code_ptr, &ffi_args);
					let obj_ref = jobject.to_reference_maybe_null();
					Some(Operand::Reference(obj_ref))
				},
			}
		};

		// There's a chance that the native frame was consumed while handling an exception, otherwise
		// it should always be present.
		let popped_native_frame = self.frame_stack.pop_native().is_some();

		// Exception from native code, nothing left to do
		if self.has_pending_exception() {
			self.restore_pc();
			return;
		}

		assert!(popped_native_frame, "native frame consumed");

		self.drop_to_previous_frame(ret, false);
	}

	fn stash_and_reset_pc(&self) {
		if let Some(current_frame) = self.frame_stack.current().and_then(|f| f.as_java()) {
			current_frame.stash()
		}

		self.pc.store(0, Ordering::Relaxed);
	}

	fn restore_pc(&self) {
		if let Some(current_frame) = self.frame_stack.current().and_then(|f| f.as_java()) {
			self.pc.store(current_frame.stashed_pc(), Ordering::Relaxed);
		}
	}

	/// Return from the current frame and drop to the previous one
	pub fn drop_to_previous_frame(&self, return_value: Option<Operand<Reference>>, do_pop: bool) {
		if do_pop {
			let _ = self.frame_stack.pop();
		}

		match self.frame_stack.current().filter(|f| f.is_java()) {
			Some(current_frame) => {
				let current_frame = current_frame.expect_java();
				unsafe { current_frame.apply_stash() }

				// Push the return value of the previous frame if there is one
				if let Some(return_value) = return_value {
					current_frame.push_op(return_value);
				}
			},
			// If there's no current frame, it either means:
			//
			// 1. We've reached the end of a manual method invocation and need to pop the dummy frame
			// 2. We've reached the end of the program
			//
			// Either way, the remaining operand ends up in the hands of the caller.
			None => {
				self.set_remaining_operand(return_value);
				return;
			},
		}
	}

	pub fn control_flow(&self) -> ControlFlow {
		unsafe { *self.control_flow.get() }
	}

	pub fn set_control_flow(&self, control_flow: ControlFlow) {
		unsafe { *self.control_flow.get() = control_flow }
	}

	pub fn exit(&'static self, destroy_vm: bool) {
		if destroy_vm {
			pool::ThreadPool::wait_for_non_daemon_threads(self);
			pool::ThreadPool::terminate(self);
			return;
		}

		self.set_state(JavaThreadState::Exiting);

		let obj = self.obj().expect("thread object should exist");

		if let Some(exception) = self.take_pending_exception() {
			let dispatch_uncaught_exception_method = globals::classes::java_lang_Thread()
				.resolve_method(
					sym!(dispatchUncaughtException),
					sym!(Throwable_void_signature),
				)
				.expect("dispatchUncaughtException method should exist");

			if let Throws::Exception(_) = java_call!(
				self,
				dispatch_uncaught_exception_method,
				Operand::Reference(obj),
				Operand::Reference(exception)
			) {
				let exception = self.take_pending_exception().unwrap();
				eprintln!(
					"Exception: {} thrown from the UncaughtExceptionHandler in thread \"{}\"",
					exception.extract_target_class().name(),
					self.name()
				);
			}
		}

		let exit_method = globals::classes::java_lang_Thread()
			.resolve_method(sym!(exit_name), sym!(void_method_signature))
			.expect("exit method should exist");
		let _result = java_call!(&self, exit_method, Operand::Reference(obj));

		obj.synchronized(self, |obj| {
			pool::ThreadPool::terminate(self);
			let _ = obj.notify_all(self);
		});
	}
}

/// Verify the `exception` and extract its class instance
fn unwrap_exception(exception: Reference) -> ClassInstanceRef {
	// https://docs.oracle.com/javase/specs/jvms/se20/html/jvms-6.html#jvms-6.5.athrow
	// The objectref must be of type reference and must refer to an object that is an instance of class Throwable or of a subclass of Throwable.
	assert!(!exception.is_null(), "failed to construct exception?");

	let class_instance = exception.extract_class();

	let throwable_class = globals::classes::java_lang_Throwable();
	assert!(
		class_instance.class() == throwable_class || class_instance.is_subclass_of(throwable_class)
	);

	class_instance
}

// Exceptions
impl JavaThread {
	/// Throw an exception on this thread
	pub fn set_pending_exception(&self, exception: Reference) {
		self.set_control_flow(ControlFlow::ExceptionThrown);

		// TODO: Include the method name
		if enabled!(TARGETS: (Exceptions), Info) {
			let class_instance = unwrap_exception(exception);

			match classes::java::lang::Throwable::detail_message_str(class_instance) {
				Some(detail_message) => {
					info!(
						TARGETS: (Exceptions),
						"Exception <{}: {detail_message}> thrown",
						class_instance.class().name(),
					);
				},
				None => {
					info!(
						TARGETS: (Exceptions),
						"Exception <{}> thrown",
						class_instance.class().name(),
					);
				},
			}
		}

		unsafe { *self.pending_exception.get() = Some(exception) }
	}

	/// Whether the thread has a (currently) uncaught exception
	pub fn has_pending_exception(&self) -> bool {
		unsafe { (*self.pending_exception.get()).is_some() }
	}

	/// Get the pending exception for this thread, if one exists
	pub fn pending_exception(&self) -> Option<Reference> {
		unsafe { *self.pending_exception.get() }
	}

	/// Take the pending exception for this thread, and allow execution to continue as normal
	pub fn take_pending_exception(&self) -> Option<Reference> {
		self.set_control_flow(ControlFlow::Continue);
		unsafe { std::ptr::replace(self.pending_exception.get(), None) }
	}

	/// Same as [`Self::take_pending_exception()`], but discards the result
	pub fn discard_pending_exception(&self) {
		let _ = self.take_pending_exception();
	}

	fn on_exception(&'static self) {
		self.handle_pending_exception();
		if self.has_pending_exception() {
			// Uncaught, leave it pending to throw back up to the outer scope
			self.set_control_flow(ControlFlow::ExceptionThrown);
			return;
		}

		// Exception handled, good to continue
		self.set_control_flow(ControlFlow::Continue);
	}

	/// Handle the pending exception on this thread
	pub fn handle_pending_exception(&'static self) {
		let Some(mut exception) = self.take_pending_exception() else {
			return;
		};

		let mut class_instance = unwrap_exception(exception);

		// Search each frame for an exception handler
		self.stash_and_reset_pc();
		while let Some((method, current_frame_pc)) = self
			.frame_stack
			.current()
			.and_then(|frame| frame.as_java())
			.map(|frame| (frame.method(), frame.stashed_pc()))
		{
			// If an exception handler that matches objectref is found, it contains the location of the code intended to handle this exception.
			match method.find_exception_handler(class_instance.class(), current_frame_pc) {
				Throws::Ok(Some(handler_pc)) => {
					let current_frame = self
						.frame_stack
						.current()
						.map(Frame::expect_java)
						.expect("frame should still be on stack");
					// The pc register is reset to that location, the operand stack of the current frame is cleared, objectref
					// is pushed back onto the operand stack, and execution continues.
					self.pc.store(handler_pc, Ordering::Relaxed);
					let _ = current_frame.take_cached_depth();

					current_frame.clear();
					current_frame.push_reference(exception);

					self.set_state(JavaThreadState::Running);

					// The exception was caught
					return;
				},
				Throws::Ok(None) => {},
				Throws::Exception(e) => {
					// Resolution threw an exception, so it'll take precedence. unwind out of this frame...
					e.throw(self);
					exception = self
						.take_pending_exception()
						.expect("exception was just thrown");
					class_instance = unwrap_exception(exception);
				},
			}

			self.set_state(JavaThreadState::Unwinding);
			let _ = self.frame_stack.pop();
			self.set_state(JavaThreadState::Running);
		}

		// Wasn't caught, restore it as the pending exception to bubble up to the caller
		self.set_control_flow(ControlFlow::ExceptionThrown);
		unsafe { *self.pending_exception.get() = Some(exception) }
	}
}
