use crate::classpath::loader::ClassLoader;
use crate::globals;
use crate::native::jvm::strings::StringInterner;
use crate::objects::instance::Instance;
use crate::objects::instance::class::{ClassInstance, ClassInstanceRef};
use crate::objects::instance::object::Object;
use crate::objects::reference::Reference;
use crate::symbols::{Symbol, sym};
use crate::thread::exceptions::Throws;

use std::sync::atomic::{AtomicBool, Ordering};

use classfile::FieldType;
use instructions::Operand;
use jni::sys::jint;

/// Create a new `java.lang.reflect.Parameter` instance
pub fn new(
	name: Option<Symbol>,
	modifiers: jint,
	executable: Reference,
	index: jint,
) -> Throws<ClassInstanceRef> {
	assert!(executable.is_instance_of(globals::classes::java_lang_reflect_Method()));

	init()?;

	let parameter = ClassInstance::new(globals::classes::java_lang_reflect_Parameter());

	if let Some(name) = name {
		let name = StringInterner::intern(name);
		set_name(parameter, Reference::class(name));
	}

	set_modifiers(parameter, modifiers);
	set_executable(parameter, executable);
	set_index(parameter, index);

	Throws::Ok(parameter)
}

fn set_name(instance: ClassInstanceRef, value: Reference) {
	instance.put_field_value0(name_field_index(), Operand::Reference(value))
}

fn set_modifiers(instance: ClassInstanceRef, value: jint) {
	instance.put_field_value0(modifiers_field_index(), Operand::Int(value))
}

fn set_executable(instance: ClassInstanceRef, value: Reference) {
	instance.put_field_value0(executable_field_index(), Operand::Reference(value))
}

fn set_index(instance: ClassInstanceRef, value: jint) {
	instance.put_field_value0(index_field_index(), Operand::Int(value))
}

crate::classes::field_module! {
	@CLASS java_lang_reflect_Parameter;

	@FIELDSTART
	/// `java.lang.reflect.Parameter#name` field offset
	///
	/// Expected field type: `Reference` to `java.lang.String`
	@FIELD name: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/String"),
	/// `java.lang.reflect.Parameter#modifiers` field offset
	///
	/// Expected field type: `jint`
	@FIELD modifiers: FieldType::Integer,
	/// `java.lang.reflect.Parameter#executable` field offset
	///
	/// Expected field type: `Reference` to `java.lang.reflect.Executable`
	@FIELD executable: ty @ FieldType::Object(_) if ty.is_class(b"java/lang/reflect/Executable"),
	/// `java.lang.reflect.Parameter#index` field offset
	///
	/// Expected field type: `jint`
	@FIELD index: FieldType::Integer,
}

/// Load and initialize the `java.lang.reflect.Parameter` class
///
/// NOTE: This can be called multiple times, it will only run once
pub(crate) fn init() -> Throws<()> {
	static ONCE: AtomicBool = AtomicBool::new(false);
	if ONCE
		.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
		.is_err()
	{
		// Already initialized
		return Throws::Ok(());
	}

	let class = ClassLoader::bootstrap().load(sym!(java_lang_reflect_Parameter))?;
	unsafe {
		globals::classes::set_java_lang_reflect_Parameter(class);
		init_offsets();
	}

	Throws::Ok(())
}
