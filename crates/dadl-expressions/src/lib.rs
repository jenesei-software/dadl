//! Typed DADL expression engine: parsing, type checking, and deterministic evaluation.

pub mod ast;
mod compiler;
mod env;
mod error;
mod eval;
mod parser;
mod value;

pub use compiler::{CompiledExpression, ExpressionEngine};
pub use env::{EvaluationContext, TypeEnvironment};
pub use error::{CompileError, EvalError};
pub use rust_decimal::Decimal;
pub use value::{ExprValue, ValueType};
