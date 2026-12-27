use super::JavaThread;
use crate::classpath::loader::ClassLoader;
use crate::java_call;
use crate::native::jvm::strings::StringInterner;
use crate::objects::class::ClassPtr;
use crate::objects::instance::class::ClassInstance;
use crate::objects::reference::Reference;
use crate::symbols::{Symbol, sym};

use std::fmt::Display;
use std::ops::{ControlFlow, FromResidual, Residual, Try};

use classfile::accessflags::MethodAccessFlags;
use instructions::Operand;

#[must_use]
#[derive(Debug)]
pub enum Throws<T> {
	Ok(T),
	Exception(Exception),
}

impl<T> Throws<T> {
	/// Used to indicate that an exception is pending on the current thread. For when we want to use
	/// our exception control flow, but exceptions occur that are out of our control.
	pub const PENDING_EXCEPTION: Self = Self::Exception(Exception {
		kind: ExceptionKind::PendingException,
		message: None,
	});

	/// Whether an exception was thrown
	pub fn threw_exception(&self) -> bool {
		matches!(self, Throws::Exception(_))
	}

	pub fn map<U, F>(self, f: F) -> Throws<U>
	where
		F: FnOnce(T) -> U,
	{
		match self {
			Throws::Ok(x) => Throws::Ok(f(x)),
			Throws::Exception(e) => Throws::Exception(e),
		}
	}

	pub fn and_then<U, F>(self, op: F) -> Throws<U>
	where
		F: FnOnce(T) -> Throws<U>,
	{
		match self {
			Throws::Ok(t) => op(t),
			Throws::Exception(e) => Throws::Exception(e),
		}
	}

	pub fn expect(self, msg: &str) -> T {
		match self {
			Throws::Ok(t) => t,
			Throws::Exception(e) => panic!(
				"{msg}: thread threw {:?} with message: {:?}",
				e.kind, e.message
			),
		}
	}

	pub fn unwrap(self) -> T {
		match self {
			Throws::Ok(t) => t,
			Throws::Exception(e) => panic!("unwrapped exception: {:?}", e),
		}
	}
}

impl<T> Try for Throws<T> {
	type Output = T;
	type Residual = Exception;

	fn from_output(output: Self::Output) -> Self {
		Self::Ok(output)
	}

	fn branch(self) -> ControlFlow<Self::Residual, Self::Output> {
		match self {
			Throws::Ok(val) => ControlFlow::Continue(val),
			Throws::Exception(val) => ControlFlow::Break(val),
		}
	}
}

impl<T> FromResidual<Exception> for Throws<T> {
	fn from_residual(residual: Exception) -> Self {
		Self::Exception(residual)
	}
}

impl<T> From<Throws<T>> for Result<T, Exception> {
	fn from(throws: Throws<T>) -> Self {
		match throws {
			Throws::Ok(val) => Ok(val),
			Throws::Exception(val) => Err(val),
		}
	}
}

// Roundabout impl, since the impl for Result does a decent amount of work and uses private types/methods
impl<A, V: FromIterator<A>> FromIterator<Throws<A>> for Throws<V> {
	fn from_iter<I: IntoIterator<Item = Throws<A>>>(iter: I) -> Self {
		match iter
			.into_iter()
			.map(Into::<Result<A, _>>::into)
			.collect::<Result<V, Exception>>()
		{
			Ok(val) => Throws::Ok(val),
			Err(exception) => Throws::Exception(exception),
		}
	}
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ExceptionKind {
	/// java.lang.ClassCircularityError
	ClassCircularityError,
	/// java.lang.ClassFormatError
	ClassFormatError,
	/// java.lang.UnsupportedClassVersionError
	UnsupportedClassVersionError,
	/// java.lang.NoClassDefFoundError
	NoClassDefFoundError,
	/// java.lang.ClassNotFoundException
	ClassNotFoundException,
	/// java.lang.ClassCastException
	ClassCastException,
	/// java.lang.InstantiationError
	InstantiationError,
	/// java.lang.VerifyError
	VerifyError,

	/// java.lang.LinkageError
	LinkageError,
	/// java.lang.UnsatisfiedLinkError
	UnsatisfiedLinkError,
	/// java.lang.IncompatibleClassChangeError
	IncompatibleClassChangeError,
	/// java.lang.NoSuchFieldError
	NoSuchFieldError,
	/// java.lang.NoSuchMethodError
	NoSuchMethodError,
	/// java.lang.AbstractMethodError
	AbstractMethodError,

	/// java.lang.NegativeArraySizeException
	NegativeArraySizeException,
	/// java.lang.ArrayIndexOutOfBoundsException
	ArrayIndexOutOfBoundsException,
	/// java.lang.ArrayStoreException
	ArrayStoreException,

	/// java.lang.StringIndexOutOfBoundsException
	StringIndexOutOfBoundsException,

	/// java.lang.CloneNotSupportedException
	CloneNotSupportedException,

	/// java.lang.InvalidClassException
	InvalidClassException,

	/// java.lang.NullPointerException
	NullPointerException,
	/// java.lang.IllegalArgumentException
	IllegalArgumentException,
	/// java.lang.IllegalStateException
	IllegalStateException,
	/// java.lang.IllegalAccessError
	IllegalAccessError,
	/// java.lang.IndexOutOfBoundsException
	IndexOutOfBoundsException,
	/// java.lang.IllegalThreadStateException
	IllegalThreadStateException,
	/// java.lang.IllegalMonitorStateException
	IllegalMonitorStateException,
	/// java.lang.OutOfMemoryError
	OutOfMemoryError,
	/// java.lang.StackOverflowError
	StackOverflowError,

	/// java.io.IOException
	IOException,

	/// java.lang.UnsupportedOperationException
	UnsupportedOperationException,
	/// java.lang.InternalError
	InternalError,
	/// java.lang.VirtualMachineError
	VirtualMachineError,

	/// Used to indicate an exception is pending on the current thread. For when we want to use our
	/// exception control flow, but exceptions occur that are out of our control.
	PendingException,
}

impl ExceptionKind {
	fn class_name(self) -> Symbol {
		match self {
			ExceptionKind::ClassCircularityError => sym!(java_lang_ClassCircularityError),
			ExceptionKind::ClassFormatError => sym!(java_lang_ClassFormatError),
			ExceptionKind::UnsupportedClassVersionError => {
				sym!(java_lang_UnsupportedClassVersionError)
			},
			ExceptionKind::NoClassDefFoundError => sym!(java_lang_NoClassDefFoundError),
			ExceptionKind::ClassNotFoundException => sym!(java_lang_ClassNotFoundException),
			ExceptionKind::ClassCastException => sym!(java_lang_ClassCastException),
			ExceptionKind::InstantiationError => sym!(java_lang_InstantiationError),
			ExceptionKind::VerifyError => sym!(java_lang_VerifyError),

			ExceptionKind::LinkageError => sym!(java_lang_LinkageError),
			ExceptionKind::UnsatisfiedLinkError => sym!(java_lang_UnsatisfiedLinkError),
			ExceptionKind::IncompatibleClassChangeError => {
				sym!(java_lang_IncompatibleClassChangeError)
			},
			ExceptionKind::NoSuchFieldError => sym!(java_lang_NoSuchFieldError),
			ExceptionKind::NoSuchMethodError => sym!(java_lang_NoSuchMethodError),
			ExceptionKind::AbstractMethodError => sym!(java_lang_AbstractMethodError),

			ExceptionKind::NegativeArraySizeException => sym!(java_lang_NegativeArraySizeException),
			ExceptionKind::ArrayIndexOutOfBoundsException => {
				sym!(java_lang_ArrayIndexOutOfBoundsException)
			},
			ExceptionKind::ArrayStoreException => {
				sym!(java_lang_ArrayStoreException)
			},

			ExceptionKind::StringIndexOutOfBoundsException => {
				sym!(java_lang_StringIndexOutOfBoundsException)
			},

			ExceptionKind::CloneNotSupportedException => sym!(java_lang_CloneNotSupportedException),

			ExceptionKind::InvalidClassException => sym!(java_lang_InvalidClassException),

			ExceptionKind::NullPointerException => sym!(java_lang_NullPointerException),
			ExceptionKind::IllegalArgumentException => sym!(java_lang_IllegalArgumentException),
			ExceptionKind::IllegalStateException => sym!(java_lang_IllegalStateException),
			ExceptionKind::IllegalAccessError => sym!(java_lang_IllegalAccessError),
			ExceptionKind::IndexOutOfBoundsException => sym!(java_lang_IndexOutOfBoundsException),
			ExceptionKind::IllegalThreadStateException => {
				sym!(java_lang_IllegalThreadStateException)
			},
			ExceptionKind::IllegalMonitorStateException => {
				sym!(java_lang_IllegalMonitorStateException)
			},
			ExceptionKind::OutOfMemoryError => sym!(java_lang_OutOfMemoryError),
			ExceptionKind::StackOverflowError => sym!(java_lang_StackOverflowError),

			ExceptionKind::IOException => sym!(java_io_IOException),

			ExceptionKind::UnsupportedOperationException => {
				sym!(java_lang_UnsupportedOperationException)
			},
			ExceptionKind::InternalError => sym!(java_lang_InternalError),
			ExceptionKind::VirtualMachineError => sym!(java_lang_VirtualMachineError),

			ExceptionKind::PendingException => unreachable!(),
		}
	}

	pub fn class(&self) -> Throws<ClassPtr> {
		if *self == ExceptionKind::PendingException {
			let Some(exception) = JavaThread::current().pending_exception() else {
				panic!("Thread has no pending exception");
			};

			return Throws::Ok(exception.extract_target_class());
		}

		let class_name = self.class_name();
		ClassLoader::bootstrap().load(class_name)
	}
}

#[derive(Clone, Debug)]
pub struct Exception {
	kind: ExceptionKind,
	message: Option<String>,
}

impl<T> Residual<T> for Exception {
	type TryType = Throws<T>;
}

impl Exception {
	/// Create a new `Exception` with the given `kind`
	pub fn new(kind: ExceptionKind) -> Self {
		Exception {
			kind,
			message: None,
		}
	}

	/// Create a new `Exception` with the given `kind` and `message`
	pub fn with_message<T>(kind: ExceptionKind, message: T) -> Self
	where
		T: Into<String>,
	{
		Exception {
			kind,
			message: Some(message.into()),
		}
	}

	pub fn kind(&self) -> ExceptionKind {
		self.kind
	}

	/// Convert this `Exception` into a `java.lang.Throwable` instance
	///
	/// # Panics
	///
	/// This will panic if used on a [`ExceptionKind::PendingException`]
	pub fn into_obj(self, thread: &'static JavaThread) -> Throws<Reference> {
		let this = Reference::class(ClassInstance::new(
			self.kind.class().expect("class should be loaded"),
		));

		match self.message {
			Some(message) => {
				let init_method = crate::globals::classes::java_lang_Throwable()
					.vtable()
					.find(
						sym!(object_initializer_name),
						sym!(String_void_signature),
						MethodAccessFlags::NONE,
					)
					.expect("method should exist");

				let string_object = StringInterner::intern(message.as_str());
				java_call!(
					thread,
					init_method,
					Operand::Reference(this),
					Operand::Reference(Reference::class(string_object))
				)?;
			},
			None => {
				let init_method = crate::globals::classes::java_lang_Throwable()
					.vtable()
					.find(
						sym!(object_initializer_name),
						sym!(void_method_signature),
						MethodAccessFlags::NONE,
					)
					.expect("method should exist");

				java_call!(thread, init_method, Operand::Reference(this))?;
			},
		}

		Throws::Ok(this)
	}

	pub fn throw(self, thread: &'static JavaThread) {
		if self.kind == ExceptionKind::PendingException {
			// The exception is already constructed and pending, will be handled eventually.
			assert!(thread.has_pending_exception());
			return;
		}

		match self.into_obj(thread) {
			Throws::Ok(this) => thread.set_pending_exception(this),
			Throws::Exception(e) => e.throw(thread),
		}
	}
}

impl Display for Exception {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match &self.message {
			Some(message) => write!(f, "{:?}: {message}", self.kind),
			None => write!(f, "{:?}", self.kind),
		}
	}
}

// TODO: Document, maybe also have a second private macro to hide construction patterns
macro_rules! throw {
	($thread:expr, $($tt:tt)*) => {{
		crate::thread::exceptions::throw_with_ret!((), $thread, $($tt)*);
	}};
	(@DEFER $($tt:tt)*) => {{
		return crate::thread::exceptions::Throws::Exception(throw!(@CONSTRUCT $($tt)*));
	}};
	(@CONSTRUCT $exception_variant:ident) => {{
		crate::thread::exceptions::Exception::new(
			crate::thread::exceptions::ExceptionKind::$exception_variant
		)
	}};
	(@CONSTRUCT $exception_variant:ident, $message:expr) => {{
		crate::thread::exceptions::Exception::with_message(
			crate::thread::exceptions::ExceptionKind::$exception_variant, format!($message)
		)
	}};
	(@CONSTRUCT $exception_variant:ident, $message:expr, $($arg:expr),+ $(,)?) => {{
		crate::thread::exceptions::Exception::with_message(
			crate::thread::exceptions::ExceptionKind::$exception_variant, format!($message, $($arg),+)
		)
	}};
}

macro_rules! throw_with_ret {
	($ret:expr, $thread:expr, $($tt:tt)*) => {{
		let __ex = crate::thread::exceptions::throw!(@CONSTRUCT $($tt)*);
		__ex.throw(&$thread);
		return $ret;
	}};
}

macro_rules! handle_exception {
	($thread:expr, $throwsy_expr:expr) => {{ crate::thread::exceptions::handle_exception!((), $thread, $throwsy_expr) }};
	($ret:expr, $thread:expr, $throwsy_expr:expr) => {{
		match $throwsy_expr {
			crate::thread::exceptions::Throws::Ok(__val) => __val,
			crate::thread::exceptions::Throws::Exception(__exception) => {
				__exception.throw(&$thread);
				return $ret;
			},
		}
	}};
}

pub(crate) use handle_exception;
pub(crate) use throw;
pub(crate) use throw_with_ret;

pub fn class_cast_exception_message(from: ClassPtr, to: ClassPtr) -> Throws<String> {
	let from_class_description;
	let to_class_description;
	let class_separator;
	if from.module() == to.module() {
		let to_description = to.in_module_of_loader(true, false)?;
		from_class_description = format!("{} and {to_description}", from.external_name());
		to_class_description = String::new();
		class_separator = "";
	} else {
		from_class_description = from.in_module_of_loader(false, false)?;
		to_class_description = to.in_module_of_loader(false, false)?;
		class_separator = "; "
	}

	Throws::Ok(format!(
		"class {} cannot be cast to class {} \
		 ({from_class_description}{class_separator}{to_class_description})",
		from.name(),
		to.name(),
	))
}
