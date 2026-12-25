#![allow(unused_imports)] // Intellij-Rust doesn't like this file much, the imports used in macros are not recognized

use crate::dynamic::var_handle;
use crate::native::java::lang::invoke::MethodHandle;
use crate::native::jvm::strings::StringInterner;
use crate::objects::class::{Class, ClassInitializationState};
use crate::objects::constant_pool::cp_types::{self, Entry, MethodEntry};
use crate::objects::field::Field;
use crate::objects::instance::Instance;
use crate::objects::instance::array::{Array, ObjectArrayInstance, PrimitiveArrayInstance};
use crate::objects::instance::class::{ClassInstance, ClassInstanceRef};
use crate::objects::instance::object::Object;
use crate::objects::method::{Method, MethodEntryPoint};
use crate::objects::reference::Reference;
use crate::symbols::{Symbol, sym};
use crate::thread::exceptions::{
	Exception, ExceptionKind, Throws, handle_exception, throw, throw_with_ret,
};
use crate::thread::frame::{Frame, PcUpdateStrategy};
use crate::thread::{ControlFlow, JavaThread, exceptions};
use crate::{classes, globals, java_call};

use std::cmp::Ordering;
use std::sync::Arc;
use std::sync::atomic::Ordering as MemOrdering;

use classfile::FieldType;
use classfile::constant_pool::ConstantPoolValueInfo;
use common::int_types::{s2, s4, s8, u2};
use instructions::{OpCode, Operand, StackLike};

// TODO: Document
macro_rules! define_instructions {
    (
        interpreter: $interpreter:ident,
        frame: $frame:ident,
        match $_ident:ident {
            $(
                CATEGORY: $category:ident
                $(
                    $(@GROUP { [$($member_ident:ident $(($($arg:tt),+))?),+ $(,)?] })?
                    $($pat:pat)? => $expr:tt
                ),+
            );*
            $(;)?
        }
    ) => {
        match $_ident {
            $(
                $(
                    $($(OpCode::$member_ident => { $expr!($interpreter, $frame, $member_ident $(, $($arg),+)?) }),+)?
                    $($pat => { $expr })?
                ),+
            ),+
        }
    };
}

macro_rules! push_const {
	($_interpreter:ident, $frame:ident, $opcode:ident, $value:literal, $const_value:ident) => {{
		paste::paste! {
			{ $frame.push_op(Operand::$const_value($value)); }
		};
	}};
}

macro_rules! local_variable_load {
	($interpreter:ident, $frame:ident, $opcode:ident, $ty:ident) => {{
		let index = if $interpreter.wide {
			$frame.read_byte2()
		} else {
			u2::from($frame.read_byte())
		};
		local_variable_load!($interpreter, $frame, $opcode, $ty, index)
	}};
	($interpreter:ident, $frame:ident, $opcode:ident, $ty:ident, $index:expr) => {{
		let local_variable = $frame.local($index);
		paste::paste! {
			assert!(
				local_variable.[<is_ $ty:lower>](),
				"{:?} Invalid operand type on local stack for `{}` instruction: {:?}",
				$frame.method(),
				stringify!($opcode),
				local_variable
			);
		}

		paste::paste! {
			{ $frame.push_op(local_variable); }
		}
	}};
}

macro_rules! load_from_array {
	($_interpreter:ident, $frame:ident, $opcode:ident) => {{
		let index = $frame.pop_int();

		let object_ref = $frame.pop_reference();
		if object_ref.is_null() {
			Exception::new(ExceptionKind::NullPointerException).throw($frame.thread());
			return;
		}

		let array_ref = object_ref.extract_primitive_array();

		// TODO: Validate the type, right now the output is just trusted
		//       to be correct

		let op;
		match array_ref.array_get(index) {
			Throws::Ok(value) => op = value,
			Throws::Exception(e) => {
				e.throw($frame.thread());
				return;
			},
		}

		$frame.push_op(op);
	}};
}

macro_rules! local_variable_store {
	($interpreter:ident, $frame:ident, $opcode:ident, $ty:ident) => {{
		let index = if $interpreter.wide {
			$frame.read_byte2()
		} else {
			u2::from($frame.read_byte())
		};
		local_variable_store!($interpreter, $frame, $opcode, $ty, index)
	}};
	($interpreter:ident, $frame:ident, $opcode:ident, $ty:ident, $index:expr) => {{
		let value = $frame.pop();
		paste::paste! {
			assert!(
				value.[<is_ $ty:lower>](),
				"Invalid type on operand stack for `{}` instruction: {:?}",
				stringify!($opcode),
				value
			);
		}

		$frame.set_local($index, value);
	}};
}

macro_rules! store_into_array {
	($_interpreter:ident, $frame:ident, $opcode:ident) => {{
		let value = $frame.pop();
		let index = $frame.pop_int();

		let object_ref = $frame.pop_reference();
		if object_ref.is_null() {
			Exception::new(ExceptionKind::NullPointerException).throw($frame.thread());
			return;
		}

		let array_ref = object_ref.extract_primitive_array();

		if let Throws::Exception(e) = array_ref.store(index, value) {
			e.throw($frame.thread());
		}
	}};
}

macro_rules! stack_operations {
	($_interpreter:ident, $frame:ident, $opcode:ident) => {{
		$frame.$opcode();
	}};
}

macro_rules! arithmetic {
	($_interpreter:ident, $frame:ident, $opcode:ident, $instruction:ident) => {{
		paste::paste! {
			{
				let rhs = $frame.pop();
				let mut val = $frame.pop();

				val.$instruction(rhs);
				$frame.push_op(val);
			}
		}
	}};
}

macro_rules! conversions {
	($_interpreter:ident, $frame:ident, $instruction:ident) => {{
		let mut val = $frame.pop();

		val.$instruction();
		$frame.push_op(val);
	}};
}

macro_rules! comparisons {
    ($_interpreter:ident, $frame:ident, $instruction:ident, $operator:tt) => {{
        let rhs = $frame.pop_int();
        let lhs = $frame.pop_int();

        let branch = $frame.read_byte2_signed() as isize;
        if lhs $operator rhs {
            $frame.commit_pc(PcUpdateStrategy::Offset(branch));
            return;
        }
    }};
    ($_interpreter:ident, $frame:ident, $instruction:ident, $operator:tt, $rhs:literal) => {{
        let lhs = $frame.pop_int();

        let branch = $frame.read_byte2_signed() as isize;
        if lhs $operator $rhs {
            $frame.commit_pc(PcUpdateStrategy::Offset(branch));
            return;
        }
    }};
    ($_interpreter:ident, $frame:ident, $instruction:ident, $operator:tt, $ty:ident) => {{
        paste::paste! {
            let rhs = $frame.[<pop_ $ty>]();
            let lhs = $frame.[<pop_ $ty>]();
        }

        let branch = $frame.read_byte2_signed() as isize;
        if lhs $operator rhs {
            $frame.commit_pc(PcUpdateStrategy::Offset(branch));
            return;
        }
    }};
}

macro_rules! control_return {
	($_interpreter:ident, $frame:ident, $instruction:ident) => {{
		let thread = $frame.thread();
		thread.drop_to_previous_frame(None, true);
		return;
	}};
	($_interpreter:ident, $frame:ident, $instruction:ident, $return_ty:ident) => {{
		let value = $frame.pop();

		paste::paste! {
			assert!(
				value.[<is_ $return_ty>](),
				"Invalid type on operand stack for `{}` instruction: {:?}",
				stringify!($instruction),
				value
			);
		}

		let thread = $frame.thread();
		thread.drop_to_previous_frame(Some(value), true);
		return;
	}};
}

#[derive(Default)]
pub struct Interpreter {
	wide: bool,
}

#[rustfmt::skip]
#[allow(unused_braces)]
impl Interpreter {
	pub fn instruction(&mut self, frame: &mut Frame) {
        // The opcodes are broken into sections as defined here:
        // https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-7.html
        
        let opcode = OpCode::from(frame.read_byte());

        // Remember how deep we are in the current method's code.
        //
        // This is used for method calls, due to the thread caching the pc on the frame *before* the
        // instruction ends (and with it, the increment of the pc to the next instruction). When the thread
        // drops back to this frame, it will add this depth to the cached pc.
        let mut retain_depth = false;
        define_instructions! {
            interpreter: self,
            frame: frame,
            match opcode {
                // ========= Constants =========
                CATEGORY: constants
                OpCode::nop => {},
                OpCode::aconst_null => {
                    frame.push_reference(Reference::null());
                },
                OpCode::iconst_m1 => {
                    frame.push_int(-1);
                },
                @GROUP {
                    [
                        iconst_0  (0, Int),
                        iconst_1  (1, Int),
                        iconst_2  (2, Int),
                        iconst_3  (3, Int),
                        iconst_4  (4, Int),
                        iconst_5  (5, Int),
                        
                        lconst_0  (0, Long),
                        lconst_1  (1, Long),
                        
                        fconst_0  (0.0, Float),
                        fconst_1  (1.0, Float),
                        fconst_2  (2.0, Float),
                        
                        dconst_0  (0.0, Double),
                        dconst_1  (1.0, Double),
                    ]
                } => push_const,
                OpCode::bipush => {
                    let byte = frame.read_byte_signed();
                    frame.push_op(Operand::Int(s4::from(byte)));
                },
                OpCode::sipush => {
                    let short = frame.read_byte2_signed();
                    frame.push_op(Operand::Int(s4::from(short)));
                },
                OpCode::ldc => {
                    Interpreter::ldc(frame, false);
                },
                OpCode::ldc_w => {
                    Interpreter::ldc(frame, true);
                },
                OpCode::ldc2_w => {
                    Interpreter::ldc2_w(frame);
                };
                
                // ========= Loads =========
                CATEGORY: loads
                @GROUP {
                    [
                        iload   (Int),
                        iload_0 (Int, 0),
                        iload_1 (Int, 1),
                        iload_2 (Int, 2),
                        iload_3 (Int, 3),
                        
                        lload   (Long),
                        lload_0 (Long, 0),
                        lload_1 (Long, 1),
                        lload_2 (Long, 2),
                        lload_3 (Long, 3),
                        
                        fload   (Float),
                        fload_0 (Float, 0),
                        fload_1 (Float, 1),
                        fload_2 (Float, 2),
                        fload_3 (Float, 3),
                        
                        dload   (Double),
                        dload_0 (Double, 0),
                        dload_1 (Double, 1),
                        dload_2 (Double, 2),
                        dload_3 (Double, 3),
                        
                        aload   (Reference),
                        aload_0 (Reference, 0),
                        aload_1 (Reference, 1),
                        aload_2 (Reference, 2),
                        aload_3 (Reference, 3),
                    ]
                } => local_variable_load,
                OpCode::aaload => {
                    let index = frame.pop_int();
            
                    let object_ref = frame.pop_reference();
                    if object_ref.is_null() {
                        Exception::new(ExceptionKind::NullPointerException).throw(frame.thread());
                        return;
                    }

                    let array_ref = object_ref.extract_object_array();
        
                    let op = match array_ref.array_get(index) {
                        Throws::Ok(op) => op,
                        Throws::Exception(e) => {
                            e.throw(frame.thread());
                            return;
                        }
                    };
                    frame.push_reference(op);
                },
                @GROUP {
                    [
                        iaload,
                        laload,
                        faload,
                        daload,
                        baload,
                        caload,
                        saload,
                    ]
                } => load_from_array;
                
                // ========= Stores =========
                CATEGORY: stores
                @GROUP {
                    [
                        istore   (int),
                        istore_0 (int, 0),
                        istore_1 (int, 1),
                        istore_2 (int, 2),
                        istore_3 (int, 3),
                        
                        lstore   (long),
                        lstore_0 (long, 0),
                        lstore_1 (long, 1),
                        lstore_2 (long, 2),
                        lstore_3 (long, 3),
                        
                        fstore   (float),
                        fstore_0 (float, 0),
                        fstore_1 (float, 1),
                        fstore_2 (float, 2),
                        fstore_3 (float, 3),
                        
                        dstore   (double),
                        dstore_0 (double, 0),
                        dstore_1 (double, 1),
                        dstore_2 (double, 2),
                        dstore_3 (double, 3),
                        
                        astore   (reference),
                        astore_0 (reference, 0),
                        astore_1 (reference, 1),
                        astore_2 (reference, 2),
                        astore_3 (reference, 3),
                    ]
                } => local_variable_store,
                OpCode::aastore => {
                    let value = frame.pop_reference();
                    let index = frame.pop_int();
            
                    let object_ref = frame.pop_reference();
                    if object_ref.is_null() {
                        Exception::new(ExceptionKind::NullPointerException).throw(frame.thread());
                        return;
                    }

                    let array_ref = object_ref.extract_object_array();
            
                    if let Throws::Exception(e) = array_ref.store(index, value) {
                        e.throw(frame.thread());
                    }
                },
                @GROUP {
                    [
                        iastore,
                        lastore,
                        fastore,
                        dastore,
                        bastore,
                        castore,
                        sastore,
                    ]
                } => store_into_array;
                
                // ========= Stack  =========
                CATEGORY: stack
                @GROUP {
                    [
                        pop,
                        pop2,
                        dup,
                        dup_x1,
                        dup_x2,
                        dup2,
                        dup2_x1,
                        dup2_x2,
                        swap,
                    ]
                } => stack_operations;
                
                // ========= Math =========
                CATEGORY: math
                @GROUP {
                    [
                        iadd (add),
                        isub (sub),
                        imul (mul),
                        idiv (div),
                        irem (rem),
                        ishl (shl),
                        ishr (shr),
                        iand (and),
                        ior  (or),
                        ixor (xor),
                        iushr (ushr),
                        
                        ladd (add),
                        lsub (sub),
                        lmul (mul),
                        ldiv (div),
                        lrem (rem),
                        lshl (shl),
                        lshr (shr),
                        land (and),
                        lor  (or),
                        lxor (xor),
                        lushr (ushr),
                        
                        fadd (add),
                        fsub (sub),
                        fmul (mul),
                        fdiv (div),
                        frem (rem),
                        
                        dadd (add),
                        dsub (sub),
                        dmul (mul),
                        ddiv (div),
                        drem (rem),
                    ]
                } => arithmetic,
                OpCode::ineg
                | OpCode::lneg
                | OpCode::fneg
                | OpCode::dneg => {
                    let mut val = frame.pop();
                    
                    val.neg();
                    frame.push_op(val);
                },
                OpCode::iinc => {
                    Interpreter::iinc(frame, self.wide);
                };
                
                // ========= Conversions =========
                CATEGORY: conversions
                @GROUP {
                    [
                        i2l,
                        i2f,
                        i2d,
                        
                        l2i,
                        l2f,
                        l2d,
                        
                        f2i,
                        f2l,
                        f2d,
                        
                        d2i,
                        d2l,
                        d2f,
                        
                        i2b,
                        i2c,
                        i2s
                    ]
                } => conversions;
                
                // ========= Comparisons =========
                CATEGORY: comparisons
                OpCode::lcmp => {
                    let value2 = frame.pop_long();
                    let value1 = frame.pop_long();
                    
                    match value1.cmp(&value2) {
                        Ordering::Greater => frame.push_int(1),
                        Ordering::Equal => frame.push_int(0),
                        Ordering::Less => frame.push_int(-1)
                    }
                },
                OpCode::fcmpl => {
                    Interpreter::fcmp(frame, Ordering::Less);
                },
                OpCode::fcmpg => {
                    Interpreter::fcmp(frame, Ordering::Greater);
                },
                OpCode::dcmpl => {
                    Interpreter::dcmp(frame, Ordering::Less);
                },
                OpCode::dcmpg => {
                    Interpreter::dcmp(frame, Ordering::Greater);
                },
                @GROUP {
                    [
                        ifeq       (==, 0),
                        ifne       (!=, 0),
                        iflt       (< , 0),
                        ifge       (>=, 0),
                        ifgt       (> , 0),
                        ifle       (<=, 0),
                        if_icmpeq  (==),
                        if_icmpne  (!=),
                        if_icmplt  (<),
                        if_icmpge  (>=),
                        if_icmpgt  (>),
                        if_icmple  (<=),
                        if_acmpeq  (==, reference),
                        if_acmpne  (!=, reference),
                    ]
                } => comparisons;
                
                // ========= References =========
                CATEGORY: references
                OpCode::getstatic => {
                    let Some(field) = Self::fetch_field(frame, true) else {
                        return;
                    };

                    // Same as `getfield`, except statics are stored in the mirror
                    let mirror = field.class.mirror();
                    frame.push_op(mirror.get_field_value(field));
                },
                OpCode::putstatic => {
                    let Some(field) = Self::fetch_field(frame, true) else {
                        return;
                    };

                    let value = frame.pop();
                    let mirror = field.class.mirror();
                    mirror.put_field_value(field, value);
                },
                OpCode::getfield => {
                    let Some(field) = Self::fetch_field(frame, false) else {
                        return;
                    };
                    if field.is_static() {
                        Exception::new(ExceptionKind::IncompatibleClassChangeError).throw(frame.thread());
                        return;
                    }

                    let object_ref = frame.pop_reference();
                    if object_ref.is_null() {
                        Exception::new(ExceptionKind::NullPointerException).throw(frame.thread());
                        return;
                    }

                    let field_value = object_ref.get_field_value(field);
                    frame.push_op(field_value);
                },
                OpCode::putfield => {
                    let Some(field) = Self::fetch_field(frame, false) else {
                        return;
                    };
                    if field.is_static() {
                        Exception::new(ExceptionKind::IncompatibleClassChangeError).throw(frame.thread());
                        return;
                    }

                    // TODO: if the resolved field is final, it must be declared in the current class,
                    //       and the instruction must occur in an instance initialization method of the current class.
                    //       Otherwise, an IllegalAccessError is thrown.

                    let value = frame.pop();
                    let object_ref = frame.pop_reference();
                    if object_ref.is_null() {
                        Exception::new(ExceptionKind::NullPointerException).throw(frame.thread());
                        return;
                    }

                    object_ref.put_field_value(field, value);
                },
                OpCode::invokedynamic => {
                    Self::invoke_dynamic(frame);
                    retain_depth = true;
                },
                OpCode::invokevirtual => {
                    Self::invoke_virtual(frame);
                    retain_depth = true;
                },
                OpCode::invokespecial => {
                    let Some(entry) = Self::fetch_method(frame, false) else {
                        return;
                    };

                    frame.thread().invoke_method(entry.method);
                    retain_depth = true;
                },
                OpCode::invokestatic => {
                    Self::invoke_static(frame);
                    retain_depth = true;
                },
                OpCode::invokeinterface => {
                    let Some(entry) = Self::fetch_method(frame, false) else {
                        return;
                    };
                    
                    // The count operand is an unsigned byte that must not be zero.
                    let count = frame.read_byte();
                    assert!(count > 0);

                    // The value of the fourth operand byte must always be zero.
                    assert_eq!(frame.read_byte(), 0);

                    Self::resolve_and_invoke_method(frame, entry);
                    retain_depth = true;
                },
                OpCode::new => {
                    if let Some(new_class_instance) = Self::new(frame) {
                        frame.push_reference(Reference::class(new_class_instance));
                    }
                },
                OpCode::newarray => {
                    let type_code = frame.read_byte();

                    let count = frame.pop_int();
                    
                    let array_ref;
                    match PrimitiveArrayInstance::new_from_type(type_code, count) {
                        Throws::Ok(array) => array_ref = array,
                        Throws::Exception(e) => {
                            e.throw(frame.thread());
                            return;
                        }
                    }
                    frame.push_reference(Reference::array(array_ref));
                },
                OpCode::anewarray => {
                    let index = frame.read_byte2();

                    let constant_pool = frame.constant_pool();
                    let array_class;
                    match constant_pool.get::<cp_types::Class>(index) {
                        Throws::Ok(class) => array_class = class,
                        Throws::Exception(e) => {
                            e.throw(frame.thread());
                            return;
                        }
                    }

                    let count = frame.pop_int();
        
                    let array_ref;
                    match ObjectArrayInstance::new(count, array_class) {
                        Throws::Ok(array) => array_ref = array,
                        Throws::Exception(e) => {
                            e.throw(frame.thread());
                            return;
                        }
                    }
                    frame.push_reference(Reference::object_array(array_ref));
                },
                OpCode::arraylength => {
                    let object_ref = frame.pop_reference();
                    let array_len = match object_ref.array_length() {
                        Throws::Ok(len) => len,
                        Throws::Exception(e) => {
                            e.throw(frame.thread());
                            return;
                        }
                    };
                    frame.push_int(array_len as s4);
                },
                OpCode::athrow => {
                    let object_ref = frame.pop_reference();
                    let thread = frame.thread();
                    if object_ref.is_null() {
                        Exception::new(ExceptionKind::NullPointerException).throw(thread);
                    } else {
                        thread.set_pending_exception(object_ref);
                    }

                    return;
                },
                OpCode::instanceof => { Self::instanceof_checkcast(frame, opcode) },
                OpCode::checkcast => { Self::instanceof_checkcast(frame, opcode) },
                OpCode::monitorenter => {
                    let object_ref = frame.pop_reference();
                    if object_ref.is_null() {
                        Exception::new(ExceptionKind::NullPointerException).throw(frame.thread());
                        return;
                    }

                    object_ref.monitor_enter(frame.thread())
                },
                OpCode::monitorexit => {
                    let object_ref = frame.pop_reference();
                    if object_ref.is_null() {
                        Exception::new(ExceptionKind::NullPointerException).throw(frame.thread());
                        return;
                    }

                    object_ref.monitor_exit(frame.thread())
                };

                // ========= Control =========
                // TODO: jsr, ret,
                CATEGORY: control
                OpCode::goto => {
                    let address = frame.read_byte2_signed() as isize;
                    frame.commit_pc(PcUpdateStrategy::Offset(address));
                    return;
                },
                OpCode::tableswitch => {
                    let offset = Self::tableswitch(frame);
                    frame.commit_pc(PcUpdateStrategy::Offset(offset));
                    return;
                },
                OpCode::lookupswitch => {
                    let offset = Self::lookupswitch(frame);
                    frame.commit_pc(PcUpdateStrategy::Offset(offset));
                    return;
                },
                @GROUP {
                    [
                        ireturn (int),
                        lreturn (long),
                        freturn (float),
                        dreturn (double),
                        areturn (reference),
                        r#return,
                    ]
                } => control_return;
                
                // ========= Extended =========
                // TODO: jsr_w
                CATEGORY: extended
                OpCode::multianewarray => {
                    Self::multianewarray(frame);
                },
                OpCode::ifnull => {
                    let reference = frame.pop_reference();

                    let branch = frame.read_byte2_signed() as isize;
                    if reference.is_null() {
                        frame.commit_pc(PcUpdateStrategy::Offset(branch));
                        return;
                    }
                },
                OpCode::ifnonnull => {
                    let reference = frame.pop_reference();

                    let branch = frame.read_byte2_signed() as isize;
                    if !reference.is_null() {
                        frame.commit_pc(PcUpdateStrategy::Offset(branch));
                        return;
                    }
                },
                OpCode::goto_w => {
                    let address = frame.read_byte4_signed() as isize;
                    
                    assert!(address <= s2::MAX as isize, "goto_w offset too large!");

                    frame.commit_pc(PcUpdateStrategy::Offset(address));
                    return;
                },
                OpCode::wide => {
                    self.wide = true;
                    self.instruction(frame);
                    self.wide = false;
                };
                
                // ========= Reserved =========
                // TODO: breakpoint
                CATEGORY: reserved
                unknown_code => {
                    unimplemented!("{:?}", unknown_code)
                };
            }
        }

        if !retain_depth {
            frame.commit_pc(PcUpdateStrategy::FromInstruction);
        }
    }

    // https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-6.html#jvms-6.5.ldc
    fn ldc(frame: &mut Frame, wide: bool) {
        let idx = if wide {
            frame.read_byte2()
        } else {
            u2::from(frame.read_byte())
        };

        let constant_pool = frame.constant_pool();
        let constant = match constant_pool.get_any(idx) {
            Throws::Ok(c) => c,
            Throws::Exception(e) => {
                e.throw(frame.thread());
                return;
            }
        };

        // The run-time constant pool entry at index must be loadable (§5.1),
        match constant {
            // and not any of the following:
            Entry::Long { .. }
            | Entry::Double { .. } => panic!("ldc called with index to long/double"),

            // If the run-time constant pool entry is a numeric constant of type int or float,
            // then the value of that numeric constant is pushed onto the operand stack as an int or float, respectively.
            Entry::Integer(int) => frame.push_int(int),
            Entry::Float(float) => frame.push_float(float),

            // Otherwise, if the run-time constant pool entry is a string constant, that is,
            // a reference to an instance of class String, then value, a reference to that instance, is pushed onto the operand stack.
            Entry::String(string) => {
                let interned_string = StringInterner::intern(string);
                frame.push_reference(Reference::class(interned_string));
            },

            // Otherwise, if the run-time constant pool entry is a symbolic reference to a class or interface,
            // then the named class or interface is resolved (§5.4.3.1) and value, a reference to the Class object
            // representing that class or interface, is pushed onto the operand stack.
            Entry::Class(class) => {
                frame.push_reference(Reference::mirror(class.mirror()));
            },

            // Otherwise, the run-time constant pool entry is a symbolic reference to a method type, a method handle,
            // or a dynamically-computed constant. The symbolic reference is resolved (§5.4.3.5, §5.4.3.6) and value,
            // the result of resolution, is pushed onto the operand stack.
            Entry::MethodHandle { .. } => unimplemented!("MethodHandle in ldc"),
            Entry::MethodType { .. } => unimplemented!("MethodType in ldc"),
            _ => unreachable!()
        }
    }

    // https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-6.html#jvms-6.5.ldc2_w
    fn ldc2_w(frame: &mut Frame) {
        let idx = frame.read_byte2();

        let constant_pool = frame.constant_pool();
        let constant;
        match constant_pool.get_any(idx) {
            Throws::Ok(c) => constant = c,
            Throws::Exception(e) => {
                e.throw(frame.thread());
                return;
            }
        }

        // The run-time constant pool entry at index must be loadable (§5.1),
        match constant {
            // and in particular one of the following: 
            Entry::Long(long) => {
                frame.push_long(long)
            },
            Entry::Double(double) => {
                frame.push_double(double)
            },

            _ => panic!("ldc2_w called with index to non long/double constant")
        }
    }

    fn iinc(frame: &mut Frame, wide: bool) {
        let (index, const_) = if wide {
            (frame.read_byte2(), frame.read_byte2_signed())
        } else {
            (u2::from(frame.read_byte()), s2::from(frame.read_byte_signed()))
        };

        let mut op = frame.local(index);
        op.add(Operand::Int(s4::from(const_)));

        frame.set_local(index, op);
    }

    // https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-6.html#jvms-6.5.fcmp_op
    fn fcmp(frame: &mut Frame, ordering: Ordering) {
        // Both value1 and value2 must be of type float.
        // The values are popped from the operand stack and a floating-point comparison is performed:
        let value2 = frame.pop_float();
        let value1 = frame.pop_float();

        match value1.partial_cmp(&value2) {
            // If value1 is greater than value2, the int value 1 is pushed onto the operand stack.
            Some(Ordering::Greater) => frame.push_int(1),
            // Otherwise, if value1 is equal to value2, the int value 0 is pushed onto the operand stack.
            Some(Ordering::Equal) => frame.push_int(0),
            // Otherwise, if value1 is less than value2, the int value -1 is pushed onto the operand stack.
            Some(Ordering::Less) => frame.push_int(-1),
            // Otherwise, at least one of value1 or value2 is NaN.
            // The fcmpg instruction pushes the int value 1 onto the operand stack and the fcmpl instruction pushes the int value -1 onto the operand stack.
            _ => {
                match ordering {
                    Ordering::Greater => frame.push_int(1),
                    Ordering::Less => frame.push_int(-1),
                    _ => unreachable!()
                }
            },
        }
    }

    // https://docs.oracle.com/javase/specs/jvms/se20/html/jvms-6.html#jvms-6.5.dcmp_op
    fn dcmp(frame: &mut Frame, ordering: Ordering) {
        // Both value1 and value2 must be of type double.
        // The values are popped from the operand stack and a floating-point comparison is performed:
        let value2 = frame.pop_double();
        let value1 = frame.pop_double();

        match value1.partial_cmp(&value2) {
            // If value1 is greater than value2, the int value 1 is pushed onto the operand stack.
            Some(Ordering::Greater) => frame.push_int(1),
            // Otherwise, if value1 is equal to value2, the int value 0 is pushed onto the operand stack.
            Some(Ordering::Equal) => frame.push_int(0),
            // Otherwise, if value1 is less than value2, the int value -1 is pushed onto the operand stack.
            Some(Ordering::Less) => frame.push_int(-1),
            // Otherwise, at least one of value1 or value2 is NaN.
            // The dcmpg instruction pushes the int value 1 onto the operand stack and the dcmpl instruction pushes the int value -1 onto the operand stack.
            _ => {
                match ordering {
                    Ordering::Greater => frame.push_int(1),
                    Ordering::Less => frame.push_int(-1),
                    _ => unreachable!()
                }
            },
        }
    }
    
    fn instanceof_checkcast(frame: &mut Frame, opcode: OpCode) {
        let index = frame.read_byte2();

        let objectref;
        {
            objectref = frame.pop_reference();

            if objectref.is_null() {
                match opcode {
                    // If objectref is null, the instanceof instruction pushes an int result of 0 as an int onto the operand stack.
                    OpCode::instanceof => frame.push_int(0),
                    // If objectref is null, then the operand stack is unchanged.
                    OpCode::checkcast => frame.push_reference(objectref),
                    _ => unreachable!()
                }

                return;
            }
        }

        let constant_pool = frame.constant_pool();
        let target_class;
        match constant_pool.get::<cp_types::Class>(index) {
            Throws::Ok(class) => target_class = class,
            Throws::Exception(e) => {
                e.throw(frame.thread());
                return;
            },
        }

        if objectref.is_instance_of(target_class) {
            match opcode {
                // If objectref is an instance of the resolved class or array type, or implements the resolved interface,
                // the instanceof instruction pushes an int result of 1 as an int onto the operand stack
                OpCode::instanceof => frame.push_int(1),
                // If objectref can be cast to the resolved class, array, or interface type, the operand stack is unchanged
                OpCode::checkcast => frame.push_reference(objectref),
                _ => unreachable!()
            }

            return;
        }
        
        match opcode {
            OpCode::instanceof => frame.push_int(0),
            OpCode::checkcast => {
                let from_class = objectref.extract_instance_class();
                match exceptions::class_cast_exception_message(from_class, target_class) {
                    Throws::Ok(message) => {
                        Exception::with_message(ExceptionKind::ClassCastException, message).throw(frame.thread());
                    },
                    Throws::Exception(e) => {
                        e.throw(frame.thread())
                    }
                }
            },
            _ => unreachable!()
        }
    }

	// https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-6.html#jvms-6.5.invokedynamic
    fn invoke_dynamic(frame: &mut Frame) {
        let index = frame.read_byte2();
	    
	    // The values of the third and fourth operand bytes must always be zero.
		assert_eq!(frame.read_byte2(), 0);
	    
        let constant_pool = frame.constant_pool();
        let entry;
        match constant_pool.get::<cp_types::InvokeDynamic>(index) {
            Throws::Ok(c) => entry = c,
            Throws::Exception(e) => {
                e.throw(frame.thread());
                return;
            },
        }

        let parameter_count = entry.method.parameter_count() as usize;
        if let Some(appendix) = entry.appendix {
            assert!(parameter_count >= 1);
            frame.push_reference(appendix);
        }
        
        frame.thread().invoke_method(entry.method)
    }
    
    // https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-6.html#jvms-6.5.invokestatic
    #[allow(non_snake_case)]
    fn invoke_static(frame: &mut Frame) {
        let Some(entry) = Self::fetch_method(frame, true) else {
            return;
        };

        if let Some(MethodEntryPoint::MethodHandleLinker(mh)) = entry.method.entry_point() {
            mh(frame, entry);
            return;
        }

        frame.thread().invoke_method(entry.method)
    }

    // https://docs.oracle.com/javase/specs/jvms/se23/html/jvms-6.html#jvms-6.5.invokevirtual
    #[allow(non_snake_case)]
    fn invoke_virtual(frame: &mut Frame) {
        let Some(entry) = Self::fetch_method(frame, false) else {
            return;
        };

        // Nothing special to do if the method isn't signature polymorphic
        if !entry.method.is_signature_polymorphic() {
            Self::resolve_and_invoke_method(frame, entry);
            return;
        }

        if entry
		    .method
		    .class()
		    .is_subclass_of(globals::classes::java_lang_invoke_MethodHandle())
        {
            let Some(MethodEntryPoint::MethodHandleInvoker(mh_invoker)) = entry.method.entry_point() else {
                throw!(frame.thread(), LinkageError, "MethodHandle natives should be linked already");
            };

            mh_invoker(frame, entry);
            return;
        }

        unreachable!()
    }
    
    fn fetch_field(frame: &mut Frame, is_static: bool) -> Option<&'static Field> {
        let field_ref_idx = frame.read_byte2();

        let constant_pool = frame.constant_pool();

        let ret;
        match constant_pool.get::<cp_types::FieldRef>(field_ref_idx) {
            Throws::Ok(f) => ret = f,
            Throws::Exception(e) => {
                e.throw(frame.thread());
                return None;
            }
        }
        
        if is_static
            && let Throws::Exception(e) = ret.class.initialize(frame.thread()) {
                e.throw(frame.thread());
                return None;
            }

        Some(ret)
    }
    
    fn fetch_method(frame: &mut Frame, is_static: bool) -> Option<MethodEntry> {
        let method_ref_idx = frame.read_byte2();

        let constant_pool = frame.constant_pool();

        let entry = match constant_pool.get::<cp_types::MethodRef>(method_ref_idx) {
            Throws::Ok(m) => m,
            Throws::Exception(e) => {
                e.throw(frame.thread());
                return None;
            }
        };
        
        if is_static {
            // On successful resolution of the method, the class or interface that declared the resolved method is initialized if that class or interface has not already been initialized
            if let Throws::Exception(e) = entry.method.class().initialize(frame.thread()) {
                e.throw(frame.thread());
                return None;
            }
        }
        
        Some(entry)
    }

    fn resolve_and_invoke_method(frame: &mut Frame, entry: MethodEntry) {
        let this = frame.at(entry.parameters_stack_size).expect_reference();

        if this.is_null() {
            Exception::new(ExceptionKind::NullPointerException).throw(frame.thread());
            return;
        }

        let mut method = entry.method;
        let class = this.extract_instance_class();
        method = class.select_method(method);

        if let Some(appendix) = entry.appendix {
            frame.thread().stack().push_reference(appendix);
        }

        frame.thread().invoke_method(method);
    }

    fn new(frame: &mut Frame) -> Option<ClassInstanceRef> {
        let index = frame.read_byte2();

        let constant_pool = frame.constant_pool();

        let class;
        match constant_pool.get::<cp_types::Class>(index) {
            Throws::Ok(c) => class = c,
            Throws::Exception(e) => {
                e.throw(frame.thread());
                return None;
            }
        }
        
        if class.is_interface() || class.is_abstract() {
            throw_with_ret!(None, frame.thread(), InstantiationError, "{}", class.external_name());
        }

        // On successful resolution of the class, it is initialized if it has not already been initialized
        if let Throws::Exception(e) = class.initialize(frame.thread()) {
            e.throw(frame.thread());
            return None;
        }

        Some(ClassInstance::new(class))
    }

    fn tableswitch(frame: &mut Frame) -> isize {
        frame.skip_padding();
        
        let default = frame.read_byte4_signed() as isize;
        let low = frame.read_byte4_signed() as isize;
        let high = frame.read_byte4_signed() as isize;
        assert!(low <= high);
        
        let jump_offsets_size = (high - low + 1) as usize;
        let mut jump_offsets = vec![0; jump_offsets_size];
        for i in &mut jump_offsets {
            *i =  frame.read_byte4_signed();
        }
        
        let offset;
        let index = frame.pop_int() as isize;
        if index < low || index > high {
            offset = default;
        } else {
            offset = jump_offsets[(index - low) as usize] as isize;
        }

        offset
    }

    fn lookupswitch(frame: &mut Frame) -> isize {
        frame.skip_padding();
        
        let default = frame.read_byte4_signed() as isize;
        let npairs = frame.read_byte4_signed();
        assert!(npairs >= 0);
        
        let mut match_offset_pairs = vec![(0i32, 0i32); npairs as usize];
        for (match_, offset) in &mut match_offset_pairs {
            *match_ = frame.read_byte4_signed();
            *offset = frame.read_byte4_signed();
        }

        let key = frame.pop_int();
        let offset;
        
        if let Some((_, matched_offset)) = match_offset_pairs.iter().find(|(match_, _)| *match_ == key) {
            offset = *matched_offset as isize;
        } else {
            offset = default;
        }

        offset
    }
	
	fn multianewarray(frame: &mut Frame) {
		let index = frame.read_byte2();
		let dimensions = frame.read_byte();
		
		assert!(dimensions >= 1);
		
        let constant_pool = frame.constant_pool();
        let class;
        match constant_pool.get::<cp_types::Class>(index) {
            Throws::Ok(c) => class = c,
            Throws::Exception(e) => {
                e.throw(frame.thread());
                return;
            }
        }
		
		if let Throws::Exception(e) = class.initialize(frame.thread()) {
            e.throw(frame.thread());
            return;
        }
		
		let counts = frame.popn(dimensions as usize).into_iter().map(|op| op.expect_int());
		
        let array_ref;
        match ObjectArrayInstance::new_multidimensional(counts, class) {
            Throws::Ok(array) => array_ref = array,
            Throws::Exception(e) => {
                e.throw(frame.thread());
                return;
            }
        }
        
        frame.push_reference(Reference::object_array(array_ref));
	}
}
