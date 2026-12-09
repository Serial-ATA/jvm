use common::int_types::{u1, u2};

pub(super) type Result<T> = core::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
	Class(ClassError),
	Method(MethodError),
	ExceptionHandler(ExceptionHandlerError),
	StackMap(StackMapError),
	Bytecode(BytecodeError),
}

impl core::fmt::Display for Error {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		match self {
			Error::Class(e) => write!(f, "{e}"),
			Error::Method(e) => write!(f, "{e}"),
			Error::ExceptionHandler(e) => write!(f, "{e}"),
			Error::StackMap(e) => write!(f, "{e}"),
			Error::Bytecode(e) => write!(f, "{e}"),
		}
	}
}

impl core::error::Error for Error {
	fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
		match self {
			Error::Class(e) => Some(e),
			Error::Method(e) => Some(e),
			Error::ExceptionHandler(e) => Some(e),
			Error::StackMap(e) => Some(e),
			Error::Bytecode(e) => Some(e),
		}
	}
}

/// The class is generally malformed in some way
#[derive(Debug)]
pub enum ClassError {
	NotBootstrapLoader,
	SuperClassFinal,
	InvalidConstantPoolIndex(u2),
}

impl core::fmt::Display for ClassError {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		match self {
			ClassError::NotBootstrapLoader => write!(f, "ClassLoader is not bootstrap"),
			ClassError::SuperClassFinal => write!(f, "Super class is declared final"),
			ClassError::InvalidConstantPoolIndex(index) => {
				write!(f, "Invalid constant pool index {index}")
			},
		}
	}
}

impl core::error::Error for ClassError {}

impl From<ClassError> for Error {
	fn from(err: ClassError) -> Self {
		Error::Class(err)
	}
}

/// A method is generally malformed in some way
#[derive(Debug)]
pub enum MethodError {
	FinalMethodOverridden,
	EmptyCode,
	FallOffCodeEnd,
	MalformedMergedCode,
}

impl core::fmt::Display for MethodError {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		match self {
			MethodError::FinalMethodOverridden => {
				write!(f, "A method marked `final` was overridden")
			},
			MethodError::EmptyCode => write!(f, "Method code attribute is empty"),
			MethodError::FallOffCodeEnd => {
				write!(f, "Execution can fall off the end of the code")
			},
			MethodError::MalformedMergedCode => write!(f, "Malformed merged code stream"),
		}
	}
}

impl core::error::Error for MethodError {}

impl From<MethodError> for Error {
	fn from(err: MethodError) -> Self {
		Error::Method(err)
	}
}

/// An exception handler is malformed in some way
#[derive(Debug)]
pub enum ExceptionHandlerError {
	BadRange(u2, u2),
	InstructionOutOfBounds(u2, usize),
	NotThrowable,
}

impl core::fmt::Display for ExceptionHandlerError {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		match self {
			ExceptionHandlerError::BadRange(start, end) => {
				write!(f, "Exception handler has a bad range ({start}..{end})")
			},
			ExceptionHandlerError::InstructionOutOfBounds(position, end) => {
				write!(
					f,
					"Instruction pointer is out of bounds (position: {position}, end: {end})"
				)
			},
			ExceptionHandlerError::NotThrowable => {
				write!(f, "A method exception handler is not throwable")
			},
		}
	}
}

impl core::error::Error for ExceptionHandlerError {}

impl From<ExceptionHandlerError> for Error {
	fn from(err: ExceptionHandlerError) -> Self {
		Error::ExceptionHandler(err)
	}
}

#[derive(Debug)]
pub enum StackMapError {
	FrameNotAssignable,
	NoStackFrameAfterUnconditionalBranch,
	OperandStackOverflow,
	MissingFrame(u2),
	InvalidOffset(usize),
	InvalidFrame,
}

impl core::fmt::Display for StackMapError {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		match self {
			StackMapError::FrameNotAssignable => write!(f, "Stack map frame is not assignable"),
			StackMapError::NoStackFrameAfterUnconditionalBranch => {
				write!(f, "No stack frame after unconditional branch")
			},
			StackMapError::OperandStackOverflow => write!(f, "Operand stack overflow"),
			StackMapError::MissingFrame(offset) => {
				write!(f, "No stack map frame at target offset {offset}")
			},
			StackMapError::InvalidOffset(offset) => {
				write!(f, "Invalid stack map frame offset {offset}")
			},
			StackMapError::InvalidFrame => write!(f, "Invalid stack map frame"),
		}
	}
}

impl core::error::Error for StackMapError {}

impl From<StackMapError> for Error {
	fn from(err: StackMapError) -> Self {
		Error::StackMap(err)
	}
}

/// A method's code is malformed in some way
#[derive(Debug)]
pub enum BytecodeError {
	InvalidOpcode(u1, usize),
	TruncatedInstruction(usize),
	InvalidSwitchTable(usize),
	InvalidWideInstruction(u1, usize),
}

impl core::fmt::Display for BytecodeError {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		match self {
			BytecodeError::InvalidOpcode(opcode, offset) => {
				write!(f, "Invalid opcode {opcode:#04x} at offset {offset}")
			},
			BytecodeError::TruncatedInstruction(offset) => {
				write!(f, "Truncated instruction at offset {offset}")
			},
			BytecodeError::InvalidSwitchTable(offset) => {
				write!(f, "Invalid switch table at offset {offset}")
			},
			BytecodeError::InvalidWideInstruction(opcode, offset) => {
				write!(f, "Invalid wide opcode {opcode:#04x} at offset {offset}")
			},
		}
	}
}

impl core::error::Error for BytecodeError {}

impl From<BytecodeError> for Error {
	fn from(err: BytecodeError) -> Self {
		Error::Bytecode(err)
	}
}
