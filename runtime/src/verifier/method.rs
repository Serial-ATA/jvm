use super::error::{
	BytecodeError, Error, ExceptionHandlerError, MethodError, Result, StackMapError,
};
use super::type_system::types::Erasable;
use super::type_system::{IsAssignable, VerificationType, types, verification_type_from_info};
use crate::classpath::loader::ClassLoader;
use crate::globals;
use crate::objects::class::ClassPtr;
use crate::objects::constant_pool::cp_types;
use crate::objects::method::Method;
use crate::symbols::sym;
use crate::verifier::class::ClassTypeCheckExt;
use crate::verifier::frame::{Frame, StackFrame, StackMap, method_initial_stack_frame};

use core::cmp::Ordering;

use classfile::attribute::{Attribute, CodeException, StackMapFrame, StackMapTable};
use common::int_types::{u1, u2};
use instructions::OpCode;

pub(super) trait MethodTypeCheckExt {
	fn is_type_safe(&'static self) -> Result<()>;
	fn does_not_override_final_method(&self) -> bool;
	fn does_not_override_final_method_of_superclass(&self, class: ClassPtr) -> bool;
}

impl MethodTypeCheckExt for Method {
	fn is_type_safe(&'static self) -> Result<()> {
		// abstract methods and native methods are considered to be type safe if they do not override a final method.
		//
		// methodIsTypeSafe(Class, Method) :-
		//     doesNotOverrideFinalMethod(Class, Method),
		//     methodAccessFlags(Method, AccessFlags),
		//     member(abstract, AccessFlags).
		//
		// methodIsTypeSafe(Class, Method) :-
		//     doesNotOverrideFinalMethod(Class, Method),
		//     methodAccessFlags(Method, AccessFlags),
		//     member(native, AccessFlags).
		if self.is_abstract() || self.is_native() {
			if !self.does_not_override_final_method() {
				return Err(Error::Method(MethodError::FinalMethodOverridden));
			}

			return Ok(());
		}

		// Non-abstract, non-native methods are type correct if they have code and the code is type correct.
		//
		// methodIsTypeSafe(Class, Method) :-
		//     doesNotOverrideFinalMethod(Class, Method),
		//     methodAccessFlags(Method, AccessFlags),
		//     methodAttributes(Method, Attributes),
		//     notMember(native, AccessFlags),
		//     notMember(abstract, AccessFlags),
		//     member(attribute('Code', _), Attributes),
		//     methodWithCodeIsTypeSafe(Class, Method).
		if !self.does_not_override_final_method() {
			return Err(Error::Method(MethodError::FinalMethodOverridden));
		}

		code_is_type_safe(self.class(), self)
	}

	fn does_not_override_final_method(&self) -> bool {
		// doesNotOverrideFinalMethod(class('java/lang/Object', L), Method) :-
		//     isBootstrapLoader(L).
		if self.class() == globals::classes::java_lang_Object() {
			return true;
		}

		// doesNotOverrideFinalMethod(Class, Method) :-
		//     isPrivate(Method, Class).
		//
		// doesNotOverrideFinalMethod(Class, Method) :-
		//     isStatic(Method, Class).
		if self.is_private() || self.is_static() {
			return true;
		}

		// doesNotOverrideFinalMethod(Class, Method) :-
		//     isNotPrivate(Method, Class),
		//     isNotStatic(Method, Class),
		//     doesNotOverrideFinalMethodOfSuperclass(Class, Method).
		self.does_not_override_final_method_of_superclass(self.class())
	}

	fn does_not_override_final_method_of_superclass(&self, class: ClassPtr) -> bool {
		// doesNotOverrideFinalMethodOfSuperclass(Class, Method) :-
		//     classSuperClassName(Class, SuperclassName),
		//     classDefiningLoader(Class, L),
		//     loadedClass(SuperclassName, L, Superclass),
		//     classMethods(Superclass, SuperMethodList),
		//     finalMethodNotOverridden(Method, Superclass, SuperMethodList).
		if let Some(super_class) = class.super_class {
			return super_class.final_method_not_overridden(self);
		}

		true
	}
}

/// See [`parse_bytecode()`]
enum ParsedCodeItem {
	/// An instruction
	Instruction { offset: usize, instruction: OpCode },
	/// Marks the end offset of the code
	EndOfCode(usize),
}

/// An item in a merged instruction/[`StackMap`] stream
///
/// See [`merge_stack_map_and_code()`].
enum MergedCodeItem {
	StackMap(StackMap),
	Instruction {
		offset: usize,
		instruction: OpCode,
	},
	/// Marks the end offset of the code
	EndOfCode(usize),
}

impl From<ParsedCodeItem> for MergedCodeItem {
	fn from(item: ParsedCodeItem) -> Self {
		match item {
			ParsedCodeItem::Instruction {
				offset,
				instruction,
			} => MergedCodeItem::Instruction {
				offset,
				instruction,
			},
			ParsedCodeItem::EndOfCode(offset) => MergedCodeItem::EndOfCode(offset),
		}
	}
}

/// See [`merge_stack_map_and_code()`]
struct MergedCode<'a> {
	/// The method's code
	code: &'a [u1],
	/// The `StackMapTable` attribute (if any)
	stack_map: Option<&'a StackMapTable>,
	items: Vec<MergedCodeItem>,
}

// When type checking a method's body, it is convenient to access information about the method.
// For this purpose, we define an environment, a six-tuple consisting of:
pub(super) struct Environment<'a> {
	// a class
	class: ClassPtr,
	// a method
	method: &'static Method,
	// the declared return type of the method
	return_type: Option<VerificationType>,
	// the instructions in a method
	instructions: MergedCode<'a>,
	// the maximal size of the operand stack
	max_stack: u2,
	// a list of exception handlers
	handlers: &'a [CodeException],
}

impl Environment<'_> {
	// An exception handler is *legal* if its start (`Start`) is less than its end (`End`), there exists
	// an instruction whose offset is equal to `Start`, there exists an instruction whose offset
	// equals `End`, and the handler's exception class is assignable to the class Throwable.
	// The exception class of a handler is Throwable if the handler's class entry is 0, otherwise
	// it is the class named in the handler.
	//
	// handlersAreLegal(Environment) :-
	//     exceptionHandlers(Environment, Handlers),
	//     checklist(handlerIsLegal(Environment), Handlers).
	//
	// handlerIsLegal(Environment, Handler) :-
	//     Handler = handler(Start, End, Target, _),
	//     Start < End,
	//     allInstructions(Environment, Instructions),
	//     member(instruction(Start, _), Instructions),
	//     offsetStackFrame(Environment, Target, _),
	//     instructionsIncludeEnd(Instructions, End),
	//     currentClassLoader(Environment, CurrentLoader),
	//     handlerExceptionClass(Handler, ExceptionClass, CurrentLoader),
	//     isBootstrapLoader(BL),
	//     isAssignable(ExceptionClass, class('java/lang/Throwable', BL)).
	//
	// instructionsIncludeEnd(Instructions, End) :-
	//     member(instruction(End, _), Instructions).
	// instructionsIncludeEnd(Instructions, End) :-
	//     member(endOfCode(End), Instructions).
	//
	// handlerExceptionClass(handler(_, _, _, 0),
	//                       class('java/lang/Throwable', BL), _) :-
	//     isBootstrapLoader(BL).
	//
	// handlerExceptionClass(handler(_, _, _, Name),
	//                       class(Name, L), L) :-
	//     Name \= 0.
	fn handlers_are_legal(&self) -> Result<()> {
		fn handler_is_legal(environment: &Environment<'_>, handler: &CodeException) -> Result<()> {
			let start = handler.start_pc as usize;
			let end = handler.end_pc as usize;
			if start >= end {
				return Err(Error::ExceptionHandler(ExceptionHandlerError::BadRange(
					handler.start_pc,
					handler.end_pc,
				)));
			}

			if !(0..environment.instructions.code.len()).contains(&start) {
				return Err(Error::ExceptionHandler(
					ExceptionHandlerError::InstructionOutOfBounds(
						handler.start_pc,
						environment.instructions.code.len(),
					),
				));
			}

			if !(0..environment.instructions.code.len()).contains(&end) {
				return Err(Error::ExceptionHandler(
					ExceptionHandlerError::InstructionOutOfBounds(
						handler.end_pc,
						environment.instructions.code.len(),
					),
				));
			}

			if handler.catch_type == 0 {
				return Ok(());
			}

			let exception_class_name = environment
				.class
				.constant_pool()
				.unwrap()
				.get::<cp_types::ClassName>(handler.catch_type)
				.expect("class name should always resolve");

			let exception_class = types::Class(exception_class_name);
			if !exception_class.is_assignable(types::Class(sym!(java_lang_Throwable))) {
				return Err(Error::ExceptionHandler(ExceptionHandlerError::NotThrowable));
			}

			Ok(())
		}

		for handler in self.handlers {
			handler_is_legal(self, handler)?;
		}

		Ok(())
	}

	/// ```prolog
	/// mergedCodeIsTypeSafe(Environment, [stackMap(Offset, MapFrame) | MoreCode],
	///                      frame(Locals, OperandStack, Flags)) :-
	///     frameIsAssignable(frame(Locals, OperandStack, Flags), MapFrame),
	///     mergedCodeIsTypeSafe(Environment, MoreCode, MapFrame).
	///
	/// mergedCodeIsTypeSafe(Environment, [instruction(Offset, Parse) | MoreCode],
	///                      frame(Locals, OperandStack, Flags)) :-
	///     instructionIsTypeSafe(Parse, Environment, Offset,
	///                           frame(Locals, OperandStack, Flags),
	///                           NextStackFrame, ExceptionStackFrame),
	///     instructionSatisfiesHandlers(Environment, Offset, ExceptionStackFrame),
	///     mergedCodeIsTypeSafe(Environment, MoreCode, NextStackFrame).
	///
	/// mergedCodeIsTypeSafe(Environment, [stackMap(Offset, MapFrame) | MoreCode],
	///                      afterGoto) :-
	///     mergedCodeIsTypeSafe(Environment, MoreCode, MapFrame).
	///
	/// mergedCodeIsTypeSafe(_Environment, [instruction(_, _) | _MoreCode],
	///                      afterGoto) :-
	///     write_ln('No stack frame after unconditional branch'),
	///     fail.
	///
	/// mergedCodeIsTypeSafe(_Environment, [endOfCode(Offset)],
	///                      afterGoto).
	/// ```
	fn merged_code_is_type_safe(
		&self,
		mut merged_code: &[MergedCodeItem],
		mut stack_frame: StackFrame,
	) -> Result<()> {
		loop {
			match (merged_code, stack_frame) {
				(
					[MergedCodeItem::StackMap(stack_map), more_code @ ..],
					StackFrame::Frame(frame),
				) => {
					if !frame.is_assignable(&stack_map.type_state) {
						return Err(Error::StackMap(StackMapError::FrameNotAssignable));
					}

					merged_code = more_code;
					stack_frame = StackFrame::Frame(stack_map.type_state.clone());
				},
				(
					[
						MergedCodeItem::Instruction {
							offset,
							instruction,
						},
						more_code @ ..,
					],
					StackFrame::Frame(frame),
				) => {
					let (next_stack_frame, exception_stack_frame) =
						super::instruction::instruction_is_type_safe(
							*instruction,
							self,
							*offset,
							frame,
						)?;
					self.instruction_satisfies_handlers(*offset, &exception_stack_frame)?;

					merged_code = more_code;
					stack_frame = next_stack_frame;
				},
				([MergedCodeItem::StackMap(stack_map), more_code @ ..], StackFrame::AfterGoto) => {
					merged_code = more_code;
					stack_frame = StackFrame::Frame(stack_map.type_state.clone());
				},
				([MergedCodeItem::Instruction { .. }, ..], StackFrame::AfterGoto) => {
					return Err(Error::StackMap(
						StackMapError::NoStackFrameAfterUnconditionalBranch,
					));
				},
				([MergedCodeItem::EndOfCode(_)], StackFrame::AfterGoto) => {
					return Ok(());
				},
				([MergedCodeItem::EndOfCode(_)], StackFrame::Frame(_)) => {
					return Err(Error::Method(MethodError::FallOffCodeEnd));
				},
				_ => return Err(Error::Method(MethodError::MalformedMergedCode)),
			}
		}
	}

	/// ```prolog
	/// instructionSatisfiesHandlers(Environment, Offset, ExceptionStackFrame) :-
	///     exceptionHandlers(Environment, Handlers),
	///     sublist(isApplicableHandler(Offset), Handlers, ApplicableHandlers),
	///     checklist(instructionSatisfiesHandler(Environment, ExceptionStackFrame),
	///               ApplicableHandlers).
	///
	/// isApplicableHandler(Offset, handler(Start, End, _Target, _Class)) :-
	///     Offset >= Start,
	///     Offset < End.
	/// ```
	fn instruction_satisfies_handlers(
		&self,
		offset: usize,
		exception_stack_frame: &Frame,
	) -> Result<()> {
		for handler in self.exception_handlers() {
			let start = handler.start_pc as usize;
			let end = handler.end_pc as usize;
			if offset >= start && offset < end {
				self.instruction_satisfies_handler(exception_stack_frame, handler)?;
			}
		}

		Ok(())
	}

	/// ```prolog
	/// instructionSatisfiesHandler(Environment, ExcStackFrame, Handler) :-
	///     Handler = handler(_, _, Target, _),
	///     currentClassLoader(Environment, CurrentLoader),
	///     handlerExceptionClass(Handler, ExceptionClass, CurrentLoader),
	///     /* The stack consists of just the exception. */
	///     ExcStackFrame = frame(Locals, _, Flags),
	///     TrueExcStackFrame = frame(Locals, [ ExceptionClass ], Flags),
	///     operandStackHasLegalLength(Environment, TrueExcStackFrame),
	///     targetIsTypeSafe(Environment, TrueExcStackFrame, Target).
	/// ```
	fn instruction_satisfies_handler(
		&self,
		exception_stack_frame: &Frame,
		handler: &CodeException,
	) -> Result<()> {
		let exception_class = self.handler_exception_class(handler);
		let true_exc_stack_frame = Frame {
			locals: exception_stack_frame.locals.clone(),
			operand_stack: vec![exception_class],
			flags: exception_stack_frame.flags,
		};

		if !self.operand_stack_has_legal_length(&true_exc_stack_frame) {
			return Err(Error::StackMap(StackMapError::OperandStackOverflow));
		}

		self.target_is_type_safe(&true_exc_stack_frame, handler.handler_pc)
	}

	/// ```prolog
	/// handlerExceptionClass(handler(_, _, _, 0),
	///                       class('java/lang/Throwable', BL), _) :-
	///     isBootstrapLoader(BL).
	///
	/// handlerExceptionClass(handler(_, _, _, Name),
	///                       class(Name, L), L) :-
	///     Name \= 0.
	/// ```
	fn handler_exception_class(&self, handler: &CodeException) -> VerificationType {
		if handler.catch_type == 0 {
			return types::Class(sym!(java_lang_Throwable)).erase();
		}

		let exception_class_name = self
			.class
			.constant_pool()
			.unwrap()
			.get::<cp_types::ClassName>(handler.catch_type)
			.expect("class name should always resolve");

		types::Class(exception_class_name).erase()
	}

	/// ```prolog
	/// operandStackHasLegalLength(Environment, OperandStack) :-
	///     length(OperandStack, Length),
	///     maxOperandStackLength(Environment, MaxStack),
	///     Length =< MaxStack.
	/// ```
	fn operand_stack_has_legal_length(&self, frame: &Frame) -> bool {
		frame.operand_stack.len() <= self.max_operand_stack_length() as usize
	}

	/// ```prolog
	/// targetIsTypeSafe(Environment, StackFrame, Target) :-
	///     offsetStackFrame(Environment, Target, Frame),
	///     frameIsAssignable(StackFrame, Frame).
	/// ```
	fn target_is_type_safe(&self, stack_frame: &Frame, target: u2) -> Result<()> {
		let Some(target_frame) = self.offset_stack_frame(target as usize) else {
			return Err(Error::StackMap(StackMapError::MissingFrame(target)));
		};

		if !stack_frame.is_assignable(target_frame) {
			return Err(Error::StackMap(StackMapError::FrameNotAssignable));
		}

		Ok(())
	}

	/// ```prolog
	/// offsetStackFrame(Environment, Offset, StackFrame) :-
	///     allInstructions(Environment, Instructions),
	///     member(stackMap(Offset, StackFrame), Instructions).
	/// ```
	fn offset_stack_frame(&self, offset: usize) -> Option<&Frame> {
		self.all_instructions()
			.items
			.iter()
			.find_map(|item| match item {
				MergedCodeItem::StackMap(stack_map) if stack_map.offset == offset => {
					Some(&stack_map.type_state)
				},
				_ => None,
			})
	}

	/// ```prolog
	/// allInstructions(Environment, Instructions) :-
	///     Environment = environment(_Class, _Method, _ReturnType,
	///                               Instructions, _, _).
	/// ```
	fn all_instructions(&self) -> &MergedCode<'_> {
		&self.instructions
	}

	/// ```prolog
	/// exceptionHandlers(Environment, Handlers) :-
	///     Environment = environment(_Class, _Method, _ReturnType,
	///                               _Instructions, _, Handlers).
	/// ```
	fn exception_handlers(&self) -> &'_ [CodeException] {
		self.handlers
	}

	/// ```prolog
	/// maxOperandStackLength(Environment, MaxStack) :-
	///     Environment = environment(_Class, _Method, _ReturnType,
	///                               _Instructions, MaxStack, _Handlers).
	/// ```
	#[inline]
	fn max_operand_stack_length(&self) -> u2 {
		self.max_stack
	}

	/// ```prolog
	/// thisClass(Environment, class(ClassName, L)) :-
	///     Environment = environment(Class, _Method, _ReturnType,
	///                               _Instructions, _, _),
	///     classDefiningLoader(Class, L),
	///     classClassName(Class, ClassName).
	/// ```
	#[inline]
	fn this_class(&self) -> ClassPtr {
		self.class
	}

	/// ```prolog
	/// thisMethodReturnType(Environment, ReturnType) :-
	///     Environment = environment(_Class, _Method, ReturnType,
	///                               _Instructions, _, _).
	/// ```
	#[inline]
	fn this_method_return_type(&self) -> Option<VerificationType> {
		self.return_type
	}

	/// ```prolog
	/// currentClassLoader(Environment, Loader) :-
	///     thisClass(Environment, class(_, Loader)).
	/// ```
	#[inline]
	fn current_class_loader(&self) -> &'static ClassLoader {
		self.this_class().loader()
	}
}

struct ParsedCodeAttribute<'a> {
	frame_size: u2,
	max_stack: u2,
	parsed_code: Vec<ParsedCodeItem>,
	handlers: &'a [CodeException],
	stack_map: Vec<StackMap>,
}

/// ```prolog
/// parseCodeAttribute(Class, Method, FrameSize, MaxStack, ParsedCode,
///                    Handlers, StackMap)
/// ```
///
/// Extracts the instruction stream, `ParsedCode`, of the method `Method` in `Class`, as well as the
/// maximum operand stack size, `MaxStack`, the maximal number of local variables, `FrameSize`, the
/// exception handlers, `Handlers`, and the stack map `StackMap`.
///
/// The representation of the instruction stream and stack map attribute must be as specified in
/// §4.10.1.3 and §4.10.1.4.
fn parse_code_attribute(
	class: ClassPtr,
	method: &'static Method,
	initial_locals: Vec<VerificationType>,
) -> Result<ParsedCodeAttribute<'static>> {
	let code = &method.code;
	let frame_size = code.max_locals;
	let max_stack = code.max_stack;
	let parsed_code = parse_bytecode(&code.code)?;
	let handlers = &code.exception_table;
	let stack_map = match code.attributes.iter().find_map(Attribute::stack_map_table) {
		Some(table) => parse_stack_map_table(class, frame_size, initial_locals, table)?,
		None => Vec::new(),
	};

	Ok(ParsedCodeAttribute {
		frame_size,
		max_stack,
		parsed_code,
		handlers,
		stack_map,
	})
}

fn parse_bytecode(code: &[u1]) -> Result<Vec<ParsedCodeItem>> {
	fn read_i32(code: &[u1], offset: usize) -> Result<i32> {
		let bytes: [u8; 4] = code
			.get(offset..offset + 4)
			.and_then(|slice| slice.try_into().ok())
			.ok_or(Error::Bytecode(BytecodeError::TruncatedInstruction(offset)))?;
		Ok(i32::from_be_bytes(bytes))
	}

	if code.is_empty() {
		return Err(Error::Method(MethodError::EmptyCode));
	}

	let mut items = Vec::new();
	let mut pc = 0;

	while pc < code.len() {
		let byte = code[pc];

		let opcode = OpCode::from(byte);
		let next_pc = match opcode.size() {
			Some(size) => pc + size,
			None => match opcode {
				OpCode::tableswitch => {
					let aligned = (pc + 4) & !3;
					let _default = read_i32(code, aligned)?;
					let low = read_i32(code, aligned + 4)?;
					let high = read_i32(code, aligned + 8)?;
					if low > high {
						return Err(Error::Bytecode(BytecodeError::InvalidSwitchTable(pc)));
					}

					let count = (i64::from(high) - i64::from(low) + 1) as usize;
					aligned
						.checked_add(12)
						.and_then(|o| o.checked_add(count.checked_mul(4)?))
						.ok_or(Error::Bytecode(BytecodeError::TruncatedInstruction(pc)))?
				},
				OpCode::lookupswitch => {
					let aligned = (pc + 4) & !3;
					let _default = read_i32(code, aligned)?;
					let npairs = read_i32(code, aligned + 4)?;
					if npairs < 0 {
						return Err(Error::Bytecode(BytecodeError::InvalidSwitchTable(pc)));
					}

					let count = npairs as usize;
					aligned
						.checked_add(8)
						.and_then(|o| o.checked_add(count.checked_mul(8)?))
						.ok_or(Error::Bytecode(BytecodeError::TruncatedInstruction(pc)))?
				},
				OpCode::wide => {
					let opcode = *code
						.get(pc + 1)
						.ok_or(Error::Bytecode(BytecodeError::TruncatedInstruction(pc)))?;

					match OpCode::from(opcode) {
						OpCode::iinc => pc + 6,
						OpCode::iload
						| OpCode::fload
						| OpCode::aload
						| OpCode::lload
						| OpCode::dload
						| OpCode::istore
						| OpCode::fstore
						| OpCode::astore
						| OpCode::lstore
						| OpCode::dstore
						| OpCode::ret => pc + 4,
						_ => {
							return Err(Error::Bytecode(BytecodeError::InvalidWideInstruction(
								opcode, pc,
							)));
						},
					}
				},
				_ => return Err(Error::Bytecode(BytecodeError::InvalidOpcode(byte, pc))),
			},
		};

		if next_pc > code.len() {
			return Err(Error::Bytecode(BytecodeError::TruncatedInstruction(pc)));
		}

		items.push(ParsedCodeItem::Instruction {
			offset: pc,
			instruction: opcode,
		});
		pc = next_pc;
	}

	items.push(ParsedCodeItem::EndOfCode(code.len()));
	Ok(items)
}

fn parse_stack_map_table(
	class: ClassPtr,
	frame_size: u2,
	initial_locals: Vec<VerificationType>,
	table: &StackMapTable,
) -> Result<Vec<StackMap>> {
	let mut entries = Vec::with_capacity(table.entries.len());
	let mut prev_offset: Option<usize> = None;
	let mut prev_raw_locals = initial_locals;

	for entry in &table.entries {
		let (offset_delta, raw_stack) = match entry {
			StackMapFrame::SameFrame { offset_delta }
			| StackMapFrame::SameFrameExtended { offset_delta } => (*offset_delta, Vec::new()),
			StackMapFrame::SameLocals1StackItemFrame {
				offset_delta,
				verification_type_info,
			}
			| StackMapFrame::SameLocals1StackItemFrameExtended {
				offset_delta,
				verification_type_info,
			} => (
				*offset_delta,
				vec![verification_type_from_info(
					class,
					verification_type_info[0],
				)?],
			),
			StackMapFrame::ChopFrame { offset_delta, k } => {
				let k = usize::from(*k);
				if k > prev_raw_locals.len() {
					return Err(Error::StackMap(StackMapError::InvalidFrame));
				}

				prev_raw_locals.truncate(prev_raw_locals.len() - k);
				(*offset_delta, Vec::new())
			},
			StackMapFrame::AppendFrame {
				offset_delta,
				locals,
			} => {
				for info in locals {
					prev_raw_locals.push(verification_type_from_info(class, *info)?);
				}
				(*offset_delta, Vec::new())
			},
			StackMapFrame::FullFrame {
				offset_delta,
				locals,
				stack,
			} => {
				prev_raw_locals.clear();
				for info in locals {
					prev_raw_locals.push(verification_type_from_info(class, *info)?);
				}

				let mut parsed_stack = Vec::with_capacity(stack.len());
				for info in stack {
					parsed_stack.push(verification_type_from_info(class, *info)?);
				}

				(*offset_delta, parsed_stack)
			},
		};

		let offset = match prev_offset {
			None => usize::from(offset_delta),
			Some(prev) => prev
				.checked_add(usize::from(offset_delta))
				.and_then(|o| o.checked_add(1))
				.ok_or(Error::StackMap(StackMapError::InvalidFrame))?,
		};
		prev_offset = Some(offset);

		let locals = expand_locals(&prev_raw_locals, frame_size)?;
		let operand_stack = expand_stack(&raw_stack);
		let flags = locals.iter().any(|ty| ty.is_uninitialized_this());

		entries.push(StackMap {
			offset,
			type_state: Frame {
				locals,
				operand_stack,
				flags,
			},
		});
	}

	Ok(entries)
}

fn expand_locals(raw: &[VerificationType], frame_size: u2) -> Result<Vec<VerificationType>> {
	let frame_size = usize::from(frame_size);
	let mut locals = Vec::with_capacity(frame_size);
	let top = types::Top.erase();

	for &ty in raw {
		locals.push(ty);
		if ty.is_two_word() {
			locals.push(top);
		}
	}

	if locals.len() > frame_size {
		return Err(Error::StackMap(StackMapError::InvalidFrame));
	}

	locals.resize(frame_size, top);
	Ok(locals)
}

fn expand_stack(raw: &[VerificationType]) -> Vec<VerificationType> {
	let mut stack = Vec::with_capacity(raw.len());
	let top = types::Top.erase();

	for &ty in raw.iter().rev() {
		if ty.is_two_word() {
			stack.push(top);
		}
		stack.push(ty);
	}

	stack
}

/// ```prolog
/// mergeStackMapAndCode([], CodeList, CodeList).
///
/// mergeStackMapAndCode([stackMap(Offset, Map) | RestMap],
///                      [instruction(Offset, Parse) | RestCode],
///                      [stackMap(Offset, Map),
///                        instruction(Offset, Parse) | RestMerge]) :-
///     mergeStackMapAndCode(RestMap, RestCode, RestMerge).
///
/// mergeStackMapAndCode([stackMap(OffsetM, Map) | RestMap],
///                      [instruction(OffsetP, Parse) | RestCode],
///                      [instruction(OffsetP, Parse) | RestMerge]) :-
///     OffsetP < OffsetM,
///     mergeStackMapAndCode([stackMap(OffsetM, Map) | RestMap],
///                          RestCode, RestMerge).
/// ```
fn merge_stack_map_and_code(
	stack_map: Vec<StackMap>,
	parsed_code: Vec<ParsedCodeItem>,
) -> Result<Vec<MergedCodeItem>> {
	let mut merged = Vec::with_capacity(stack_map.len() + parsed_code.len());
	let mut maps = stack_map.into_iter().peekable();
	let mut code = parsed_code.into_iter().peekable();

	while let Some(map) = maps.peek() {
		let Some(ParsedCodeItem::Instruction { offset, .. }) = code.peek() else {
			return Err(Error::StackMap(StackMapError::InvalidOffset(map.offset)));
		};

		match (*offset).cmp(&map.offset) {
			Ordering::Equal => {
				merged.push(MergedCodeItem::StackMap(maps.next().unwrap()));
				merged.push(code.next().unwrap().into());
			},
			Ordering::Less => {
				merged.push(code.next().unwrap().into());
			},
			Ordering::Greater => {
				return Err(Error::StackMap(StackMapError::InvalidOffset(map.offset)));
			},
		}
	}

	merged.extend(code.map(MergedCodeItem::from));
	Ok(merged)
}

/// A method with code is type safe if it is possible to merge the code and the stack map frames into
/// a single stream such that each stack map frame precedes the instruction it corresponds to, and the
/// merged stream is type correct. The method's exception handlers, if any, must also be legal.
///
/// ```prolog
/// methodWithCodeIsTypeSafe(Class, Method) :-
///     parseCodeAttribute(Class, Method, FrameSize, MaxStack,
///                        ParsedCode, Handlers, StackMap),
///     mergeStackMapAndCode(StackMap, ParsedCode, MergedCode),
///     methodInitialStackFrame(Class, Method, FrameSize, StackFrame, ReturnType),
///     Environment = environment(Class, Method, ReturnType, MergedCode,
///                               MaxStack, Handlers),
///     handlersAreLegal(Environment),
///     mergedCodeIsTypeSafe(Environment, MergedCode, StackFrame).
/// ```
fn code_is_type_safe(class: ClassPtr, method: &'static Method) -> Result<()> {
	let stack_frame = method_initial_stack_frame(method.code.max_locals);
	let parsed = parse_code_attribute(class, method, stack_frame.locals.clone())?;
	let merged_items = merge_stack_map_and_code(parsed.stack_map, parsed.parsed_code)?;
	let merged_code = MergedCode {
		code: &method.code.code,
		stack_map: method
			.code
			.attributes
			.iter()
			.find_map(Attribute::stack_map_table),
		items: merged_items,
	};
	let environment = Environment {
		class,
		method,
		return_type: None,
		instructions: merged_code,
		max_stack: parsed.max_stack,
		handlers: parsed.handlers,
	};
	environment.handlers_are_legal()?;
	environment.merged_code_is_type_safe(&environment.instructions.items, stack_frame.into())?;
	Ok(())
}
