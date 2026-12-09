use crate::objects::class::ClassPtr;
use crate::objects::method::Method;
use crate::symbols::sym;
use crate::verifier::accessors::{ClassAccessorExt, MethodAccessorExt};
use crate::verifier::type_system::{IsAssignable, VerificationType};

use common::int_types::u2;

/// ```prolog
/// stackMap(Offset, TypeState)
/// ```
///
/// where:
///
/// * `Offset` is an integer indicating the bytecode offset at which the stack map frame applies (§4.7.4).
///   The order of bytecode offsets in this list must be the same as in the class file.
/// * `TypeState` is the expected incoming type state for the instruction at `Offset`.
#[derive(Clone)]
pub(super) struct StackMap {
	pub(super) offset: usize,
	pub(super) type_state: Frame,
}

/// Represents the incoming or next stack frame state
#[derive(Clone)]
pub(super) enum StackFrame {
	/// ```prolog
	/// frame(Locals, OperandStack, Flags)
	/// ```
	Frame(Frame),
	/// The `afterGoto` transition
	AfterGoto,
}

impl From<Frame> for StackFrame {
	fn from(frame: Frame) -> Self {
		Self::Frame(frame)
	}
}

/// ```prolog
/// frame(Locals, OperandStack, Flags)
/// ```
///
/// where:
///
/// * `locals` is a list of verification types, such that the i'th element of the list (with 0-based indexing)
///   represents the type of local variable i. Types of size 2 (long and double) are represented by two
///   local variables (§2.6.1), with the first local variable being the type itself and the second local
///   variable being top (§4.10.1.7).
///
/// * `operand_stack` is a list of verification types, such that the first element of the list represents
///   the type of the top of the operand stack, and the types of stack entries below the top follow
///   in the list in the appropriate order. Types of size 2 (long and double) are represented by two
///   stack entries, with the first entry being top and the second entry being the type itself.
///
/// * `flags` is a list which may either be empty or have the single element flagThisUninit. If any local variable
///   in Locals has the type uninitializedThis, then Flags has the single element flagThisUninit,
///   otherwise Flags is an empty list.
///
/// _flagThisUninit is used in constructors to mark type states where initialization of this has not yet been completed. In such type states, it is illegal to return from the method._
#[derive(Clone)]
pub(super) struct Frame {
	pub(super) locals: Vec<VerificationType>,
	pub(super) operand_stack: Vec<VerificationType>,
	// `false` = `[]` or `true` = `[flagThisUninit]`
	pub(super) flags: bool,
}

impl Frame {
	/// ```prolog
	/// frameIsAssignable(frame(Locals1, StackMap1, Flags1),
	///                   frame(Locals2, StackMap2, Flags2)) :-
	///     length(StackMap1, StackMapLength),
	///     length(StackMap2, StackMapLength),
	///     maplist(isAssignable, Locals1, Locals2),
	///     maplist(isAssignable, StackMap1, StackMap2),
	///     subset(Flags1, Flags2).
	/// ```
	pub(super) fn is_assignable(&self, other: &Self) -> bool {
		if self.operand_stack.len() != other.operand_stack.len() {
			return false;
		}

		// `maplist(isAssignable, Locals1, Locals2)`
		if !self
			.locals
			.iter()
			.zip(other.locals.iter())
			.all(|(l1, l2)| l1.is_assignable(*l2))
		{
			return false;
		}

		// `maplist(isAssignable, StackMap1, StackMap2)`
		if !self
			.operand_stack
			.iter()
			.zip(other.operand_stack.iter())
			.all(|(s1, s2)| s1.is_assignable(*s2))
		{
			return false;
		}

		// `subset(Flags1, Flags2)`
		!self.flags || other.flags
	}
}

/// ```prolog
/// methodInitialStackFrame(Class, Method, FrameSize, frame(Locals, [], Flags),
///                         ReturnType):-
///     methodDescriptor(Method, Descriptor),
///     parseMethodDescriptor(Descriptor, RawArgs, ReturnType),
///     expandTypeList(RawArgs, Args),
///     methodInitialThisType(Class, Method, ThisList),
///     flags(ThisList, Flags),
///     append(ThisList, Args, ThisArgs),
///     expandToLength(ThisArgs, FrameSize, top, Locals).
/// ```
pub(super) fn method_initial_stack_frame(frame_size: u2) -> Frame {
	Frame {
		locals: Vec::with_capacity(frame_size as usize),
		operand_stack: Vec::new(),
		flags: true,
	}
}

/// ```prolog
/// methodInitialThisType(_Class, Method, []) :-
///     methodAccessFlags(Method, AccessFlags),
///     member(static, AccessFlags),
///     methodName(Method, MethodName),
///     MethodName \= '<init>'.
///
/// methodInitialThisType(Class, Method, [This]) :-
///     methodAccessFlags(Method, AccessFlags),
///     notMember(static, AccessFlags),
///     instanceMethodInitialThisType(Class, Method, This).
/// ```
fn method_initial_this_type(class: ClassPtr, method: &Method) -> bool {
	let access_flags = method.access_flags();
	if access_flags.is_static() {
		if method.name() == sym!(object_initializer_name) {
			return false;
		}

		return true;
	}

	instance_method_initial_this_type(class, method)
}

/// ```prolog
/// instanceMethodInitialThisType(Class, Method, class('java/lang/Object', L)) :-
///     methodName(Method, '<init>'),
///     classDefiningLoader(Class, L),
///     isBootstrapLoader(L),
///     classClassName(Class, 'java/lang/Object').
///
/// instanceMethodInitialThisType(Class, Method, uninitializedThis) :-
///     methodName(Method, '<init>'),
///     classClassName(Class, ClassName),
///     classDefiningLoader(Class, CurrentLoader),
///     superclassChain(ClassName, CurrentLoader, Chain),
///     Chain \= [].
///
/// instanceMethodInitialThisType(Class, Method, class(ClassName, L)) :-
///     methodName(Method, MethodName),
///     MethodName \= '<init>',
///     classDefiningLoader(Class, L),
///     classClassName(Class, ClassName).
/// ```
fn instance_method_initial_this_type(class: ClassPtr, method: &Method) -> bool {
	if class.class_name() == sym!(java_lang_Object) {
		if method.name() == sym!(object_initializer_name) && class.is_bootstrap_loader() {
			return true;
		}

		return false;
	}

	if method.name() == sym!(object_initializer_name) {
		if class.super_class.is_some() {
			return true;
		}

		return false;
	}

	true
}
