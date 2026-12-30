use crate::native::jni::JniEnvExt;
use crate::native::jni::references::JObjectExt;
use crate::objects::instance::array::{Array, ObjectArrayInstance};
use crate::objects::monitor::MonitorMap;
use crate::objects::reference::Reference;
use crate::options::flags::IntFlag;
use crate::thread::exceptions::{Throws, handle_exception, throw, throw_with_ret};
use crate::thread::pool::ThreadPool;
use crate::thread::{JavaThread, JavaThreadBuilder};
use crate::{classes, globals};

use std::cmp;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

use ::jni::env::JniEnv;
use ::jni::objects::{JClass, JObject, JObjectArray, JString};
use ::jni::sys::{jboolean, jint, jlong};
use common::int_types::s8;
use native_macros::jni_call;

#[jni_call]
pub extern "C" fn JVM_StartThread(_env: JniEnv, this: JObject) {
	let Some(this) = (unsafe { this.to_reference() }) else {
		return; // TODO: Exception?
	};

	{
		if let Some(existing_thread) = ThreadPool::find_from_obj(this) {
			throw!(existing_thread, IllegalThreadStateException);
		}
	}

	let holder = classes::java::lang::Thread::holder(this.extract_class());
	let stack_size_raw = classes::java::lang::Thread::holder::stackSize(holder.extract_class());

	let mut thread_builder = JavaThreadBuilder::new().obj(this);

	if stack_size_raw > 0 {
		let stack_size = cmp::min(stack_size_raw as usize, u32::MAX as usize);
		thread_builder = thread_builder.stack_size(stack_size);
	}

	if let Throws::Exception(e) = thread_builder.finish(true) {
		e.throw(JavaThread::current())
	}
}

#[jni_call]
pub extern "C" fn JVM_SetThreadPriority(_env: JniEnv, this: JObject, priority: jint) {
	let Some(this) = (unsafe { this.to_reference() }) else {
		return; // TODO: Exception?
	};

	let holder = classes::java::lang::Thread::holder(this.extract_class());
	classes::java::lang::Thread::holder::set_priority(holder.extract_class(), priority);

	let java_thread = ThreadPool::find_from_obj(this);
	let Some(_thread) = java_thread else {
		return;
	};

	// Thread is alive...
	todo!("Set priority on JavaThread?")
}

#[jni_call]
pub extern "C" fn JVM_Yield(_env: JniEnv, _class: JClass) {
	std::thread::yield_now();
}

#[jni_call]
pub extern "C" fn JVM_SleepNanos(env: JniEnv, class: JClass, nanos: jlong) {
	let thread = unsafe { env.thread() };

	match nanos {
		_ if nanos < 0 => {
			throw!(
				thread,
				IllegalArgumentException,
				"nanosecond timeout value out of range"
			);
		},
		0 => JVM_Yield(env, class),
		_ => std::thread::sleep(Duration::from_nanos(nanos as u64)),
	}
}

#[jni_call]
pub extern "C" fn JVM_CurrentCarrierThread(env: JniEnv, _class: JClass) -> JObject {
	let thread = unsafe { env.thread() };

	let obj = thread.obj().expect("current thread should exist");
	thread.jni_refs().allocate_wrapped(obj)
}

#[jni_call]
pub extern "C" fn JVM_CurrentThread(env: JniEnv, _class: JClass) -> JObject {
	let thread = unsafe { env.thread() };

	let obj = thread.obj().expect("current thread should exist");

	thread.jni_refs().allocate_wrapped(obj)
}

#[jni_call]
pub extern "C" fn JVM_SetCurrentThread(_env: JniEnv, _this: JObject, _thread: JObject) {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_GetNextThreadIdOffset(_env: JniEnv, _class: JClass) -> jlong {
	// https://github.com/openjdk/jdk/blob/a3b58ee5cd1ec0ea78649d4128d272458b05eb13/src/java.base/share/classes/java/lang/Thread.java#L624-L627
	const INITIAL_THREAD_ID: usize = 3;
	static NEXT_THREAD_ID: AtomicUsize = AtomicUsize::new(INITIAL_THREAD_ID);

	NEXT_THREAD_ID.as_ptr() as jlong
}

#[jni_call]
pub extern "C" fn JVM_Interrupt(_env: JniEnv, _thread: JObject) {
	todo!()
}

/// Whether the current thread holds the lock for the given object
#[jni_call]
pub extern "C" fn JVM_HoldsLock(env: JniEnv, _class: JClass, obj: JObject) -> jboolean {
	let thread = unsafe { env.thread() };

	let Some(obj) = (unsafe { obj.to_reference() }) else {
		throw_with_ret!(false, thread, NullPointerException);
	};

	match MonitorMap::find(&obj, thread) {
		Some(monitor) => monitor.owner() == Some(thread),
		None => false,
	}
}

#[jni_call]
pub extern "C" fn JVM_GetStackTrace(env: JniEnv, thread_obj: JObject) -> JObjectArray {
	classes::java::lang::StackTraceElement::init();

	let thread = unsafe { env.thread() };

	let Some(thread_obj) = (unsafe { thread_obj.to_reference() }) else {
		throw_with_ret!(JObjectArray::null(), thread, NullPointerException);
	};

	let Some(target_thread) = ThreadPool::find_from_obj(thread_obj) else {
		return JObjectArray::null();
	};

	let max = IntFlag::MaxJavaStackTraceDepth.get();
	let frames = target_thread
		.frame_stack()
		.iter()
		.filter(|frame| frame.method().is_hidden())
		.take(if max == 0 { usize::MAX } else { max as usize })
		.collect::<Vec<_>>();

	let ret = handle_exception!(
		JObjectArray::null(),
		thread,
		ObjectArrayInstance::new(
			frames.len() as jint,
			globals::classes::java_lang_StackTraceElement()
		)
	);

	for (index, frame) in frames.into_iter().enumerate() {
		let element = classes::java::lang::StackTraceElement::new(
			frame.method(),
			frame.bci().unwrap_or(0) as s8,
		);

		// SAFETY: Guaranteed to be within bounds
		unsafe {
			ret.store_unchecked(index, Reference::class(element));
		}
	}

	thread.jni_refs().allocate_wrapped(ret)
}

#[jni_call]
pub extern "C" fn JVM_CreateThreadSnapshot(_env: JniEnv, _thread: JObject) -> JObject {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_SetNativeThreadName(env: JniEnv, thread_obj: JObject, name: JString) {
	let thread = unsafe { env.thread() };

	let Some(thread_obj) = (unsafe { thread_obj.to_reference() }) else {
		throw!(thread, NullPointerException);
	};

	let Some(name) = (unsafe { name.to_reference() }) else {
		throw!(thread, NullPointerException);
	};

	if thread.obj().is_none_or(|obj| obj != thread_obj) {
		return;
	}

	let name = classes::java::lang::String::extract(name);
	platform::thread::rename(&name);
}

#[jni_call]
pub extern "C" fn JVM_ScopedValueCache(env: JniEnv, _class: JClass) -> JObject {
	let thread = unsafe { env.thread() };

	let cache = thread.scoped_value_cache();
	thread.jni_refs().allocate_wrapped(cache)
}

#[jni_call]
pub extern "C" fn JVM_SetScopedValueCache(env: JniEnv, _class: JClass, cache: JObject) {
	let thread = unsafe { env.thread() };
	let cache = unsafe { cache.to_reference_maybe_null() };

	thread.set_scoped_value_cache(cache);
}

#[jni_call]
pub extern "C" fn JVM_GetAllThreads(env: JniEnv, _dummy: JClass) -> JObjectArray {
	let thread = unsafe { env.thread() };

	// Filter out any attaching threads
	let threads = ThreadPool::iter()
		.filter_map(JavaThread::obj)
		.collect::<Vec<_>>();

	let ret = handle_exception!(
		JObjectArray::null(),
		thread,
		ObjectArrayInstance::new(threads.len() as jint, globals::classes::java_lang_Thread())
	);

	for (index, thread) in threads.iter().copied().enumerate() {
		// SAFETY: Guaranteed to be within bounds
		unsafe {
			ret.store_unchecked(index, thread);
		}
	}

	thread.jni_refs().allocate_wrapped(ret)
}

#[jni_call]
pub extern "C" fn JVM_DumpThreads(
	_env: JniEnv,
	_thread_class: JClass,
	_threads: JObjectArray,
) -> JObjectArray {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_VirtualThreadEndFirstTransition(_env: JniEnv, _vthread: JObject) {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_VirtualThreadStartFinalTransition(_env: JniEnv, _vthread: JObject) {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_VirtualThreadStartTransition(
	_env: JniEnv,
	_vthread: JObject,
	_is_mount: jboolean,
) {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_VirtualThreadEndTransition(
	_env: JniEnv,
	_vthread: JObject,
	_is_mount: jboolean,
) {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_VirtualThreadDisableSuspend(_env: JniEnv, _class: JClass, _enter: jboolean) {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_VirtualThreadPinnedEvent(_env: JniEnv, _class: JClass, _op: JString) {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_TakeVirtualThreadListToUnblock(_env: JniEnv, _class: JClass) -> JObject {
	todo!()
}

#[jni_call]
pub extern "C" fn JVM_EnsureMaterializedForStackWalk_func(
	_env: JniEnv,
	_vthread: JObject,
	_value: JObject,
) {
	// Nothing to do
}
