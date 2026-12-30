use crate::classes::AsClassInstanceRef;
use crate::classpath::loader::ClassLoader;
use crate::globals;
use crate::native::jvm::strings::StringInterner;
use crate::objects::instance::Instance;
use crate::objects::instance::class::{ClassInstance, ClassInstanceRef};
use crate::objects::method::Method;
use crate::objects::reference::Reference;
use crate::symbols::sym;

use std::sync::atomic::{AtomicBool, Ordering};

use classfile::FieldType;
use common::int_types::s8;
use instructions::Operand;
use jni::sys::jint;

/// Create a new `java.lang.StackTraceElement` instance for the given `method` and `bci`
pub fn new(method: &'static Method, bci: s8) -> ClassInstanceRef {
	init();

	let stacktrace_element = ClassInstance::new(globals::classes::java_lang_StackTraceElement());
	fill(stacktrace_element, method, bci);

	stacktrace_element
}

/// Initialize the `StackTraceElement` for the given `method` and `bci`
pub fn fill<I: AsClassInstanceRef>(instance: I, method: &'static Method, bci: s8) {
	let stacktrace_element = instance.as_class_instance_ref();

	let declaring_class_object = method.class().mirror();
	set_declaringClassObject(
		stacktrace_element,
		Reference::mirror(declaring_class_object),
	);

	// TODO: classLoaderName
	// TODO: moduleName
	// TODO: moduleVersion
	let declaring_class = StringInterner::intern(method.class().external_name());
	set_declaringClass(stacktrace_element, Reference::class(declaring_class));

	let method_name = StringInterner::intern(method.external_name());
	set_methodName(stacktrace_element, Reference::class(method_name));

	match method.class().source_file_name() {
		Some(name) => {
			let file_name = StringInterner::intern(name);
			set_fileName(stacktrace_element, Reference::class(file_name));
		},
		None => {
			set_fileName(stacktrace_element, Reference::null());
		},
	}

	let line_number = method.line_number(bci as isize);
	set_lineNumber(stacktrace_element, line_number);
}

pub fn set_declaringClassObject<I: AsClassInstanceRef>(instance: I, value: Reference) {
	assert!(value.is_instance_of(globals::classes::java_lang_Class()));
	instance.as_class_instance_ref().put_field_value0(
		declaringClassObject_field_index(),
		Operand::Reference(value),
	)
}

pub fn set_classLoaderName<I: AsClassInstanceRef>(instance: I, value: Reference) {
	assert!(value.is_instance_of(globals::classes::java_lang_String()));
	instance
		.as_class_instance_ref()
		.put_field_value0(classLoaderName_field_index(), Operand::Reference(value))
}

pub fn set_moduleName<I: AsClassInstanceRef>(instance: I, value: Reference) {
	assert!(value.is_instance_of(globals::classes::java_lang_String()));
	instance
		.as_class_instance_ref()
		.put_field_value0(moduleName_field_index(), Operand::Reference(value))
}

pub fn set_moduleVersion<I: AsClassInstanceRef>(instance: I, value: Reference) {
	assert!(value.is_instance_of(globals::classes::java_lang_String()));
	instance
		.as_class_instance_ref()
		.put_field_value0(moduleVersion_field_index(), Operand::Reference(value))
}

pub fn set_declaringClass<I: AsClassInstanceRef>(instance: I, value: Reference) {
	assert!(value.is_instance_of(globals::classes::java_lang_String()));
	instance
		.as_class_instance_ref()
		.put_field_value0(declaringClass_field_index(), Operand::Reference(value))
}

pub fn set_methodName<I: AsClassInstanceRef>(instance: I, value: Reference) {
	assert!(value.is_instance_of(globals::classes::java_lang_String()));
	instance
		.as_class_instance_ref()
		.put_field_value0(methodName_field_index(), Operand::Reference(value))
}

pub fn set_fileName<I: AsClassInstanceRef>(instance: I, value: Reference) {
	assert!(value.is_null() || value.is_instance_of(globals::classes::java_lang_String()));
	instance
		.as_class_instance_ref()
		.put_field_value0(fileName_field_index(), Operand::Reference(value))
}

pub fn set_lineNumber<I: AsClassInstanceRef>(instance: I, value: jint) {
	instance
		.as_class_instance_ref()
		.put_field_value0(lineNumber_field_index(), Operand::Int(value))
}

crate::classes::field_module! {
	@CLASS java_lang_StackTraceElement;

	@FIELDSTART
	/// `java.lang.StackTraceElement#declaringClassObject` field offset
	///
	/// Expected field type: `Reference` to `java.lang.Class`
	@FIELD declaringClassObject: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/Class"),
	/// `java.lang.StackTraceElement#classLoaderName` field offset
	///
	/// Expected field type: `Reference` to `java.lang.String`
	@FIELD classLoaderName: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/String"),
	/// `java.lang.StackTraceElement#moduleName` field offset
	///
	/// Expected field type: `Reference` to `java.lang.String`
	@FIELD moduleName: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/String"),
	/// `java.lang.StackTraceElement#moduleVersion` field offset
	///
	/// Expected field type: `Reference` to `java.lang.String`
	@FIELD moduleVersion: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/String"),
	/// `java.lang.StackTraceElement#declaringClass` field offset
	///
	/// Expected field type: `Reference` to `java.lang.String`
	@FIELD declaringClass: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/String"),
	/// `java.lang.StackTraceElement#methodName` field offset
	///
	/// Expected field type: `Reference` to `java.lang.String`
	@FIELD methodName: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/String"),
	/// `java.lang.StackTraceElement#fileName` field offset
	///
	/// Expected field type: `Reference` to `java.lang.String`
	@FIELD fileName: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/String"),
	/// `java.lang.StackTraceElement#lineNumber` field offset
	///
	/// Expected field type: `jint`
	@FIELD lineNumber: FieldType::Integer,
}

/// Initialize the `java.lang.StackTrackElement` class
///
/// NOTE: This can be called multiple times, it will only run once
pub(crate) fn init() {
	static ONCE: AtomicBool = AtomicBool::new(false);
	if ONCE
		.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
		.is_err()
	{
		// Already initialized
		return;
	}

	let Some(class) = ClassLoader::bootstrap().lookup_class(sym!(java_lang_StackTraceElement))
	else {
		unreachable!("StackTraceElement methods can't be called if the class isn't loaded already");
	};

	unsafe {
		globals::classes::set_java_lang_StackTraceElement(class);
		init_offsets();
	}
}
