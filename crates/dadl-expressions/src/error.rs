use std::fmt;

/// Compilation (parse or type-check) error with a byte position in the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileError {
    Parse {
        position: usize,
        message: String,
    },
    UnknownPath {
        position: usize,
        path: String,
        message: String,
    },
    UnknownFunction {
        position: usize,
        name: String,
    },
    TypeError {
        position: usize,
        message: String,
    },
}

impl fmt::Display for CompileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse { position, message } => {
                write!(formatter, "parse error at byte {position}: {message}")
            }
            Self::UnknownPath {
                position,
                path,
                message,
            } => write!(
                formatter,
                "unknown path `{path}` at byte {position}: {message}"
            ),
            Self::UnknownFunction { position, name } => {
                write!(formatter, "unknown function `{name}` at byte {position}")
            }
            Self::TypeError { position, message } => {
                write!(formatter, "type error at byte {position}: {message}")
            }
        }
    }
}

impl std::error::Error for CompileError {}

/// Runtime evaluation error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvalError {
    UnknownPath { path: String },
    NullOperand { message: String },
    DivisionByZero,
    Overflow,
    TypeMismatch { message: String },
}

impl fmt::Display for EvalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownPath { path } => write!(formatter, "unknown path `{path}`"),
            Self::NullOperand { message } => write!(formatter, "null operand: {message}"),
            Self::DivisionByZero => write!(formatter, "division by zero"),
            Self::Overflow => write!(formatter, "arithmetic overflow"),
            Self::TypeMismatch { message } => write!(formatter, "runtime type mismatch: {message}"),
        }
    }
}

impl std::error::Error for EvalError {}
