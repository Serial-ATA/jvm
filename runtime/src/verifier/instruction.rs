use crate::verifier::error::Result;
use crate::verifier::frame::{Frame, StackFrame};
use crate::verifier::method::Environment;

use instructions::OpCode;

/// ```prolog
/// instructionIsTypeSafe(Instruction, Environment, Offset, StackFrame,
///                       NextStackFrame, ExceptionStackFrame) :-
///     instructionHasEquivalentTypeRule(Instruction, IsomorphicInstruction),
///     instructionIsTypeSafe(IsomorphicInstruction, Environment, Offset,
///                           StackFrame, NextStackFrame,
///                           ExceptionStackFrame).
/// ```
pub(super) fn instruction_is_type_safe(
	_instruction: OpCode,
	_environment: &Environment<'_>,
	_offset: usize,
	_stack_frame: Frame,
) -> Result<(StackFrame, Frame)> {
	todo!()
}
