use dadl_expressions::EvalError;
use std::fmt;

/// Dependency graph, ordering, invalidation, or evaluation errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DependencyError {
    DuplicateNode { node: String },
    Cycle { cycle: Vec<String> },
    UnknownInput { input: String },
    Evaluation { node: String, error: EvalError },
}

impl fmt::Display for DependencyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateNode { node } => write!(formatter, "duplicate dependency node `{node}`"),
            Self::Cycle { cycle } => write!(formatter, "dependency cycle: {}", cycle.join(" -> ")),
            Self::UnknownInput { input } => {
                write!(formatter, "unknown dependency input `{input}`")
            }
            Self::Evaluation { node, error } => {
                write!(formatter, "evaluation failed for node `{node}`: {error}")
            }
        }
    }
}

impl std::error::Error for DependencyError {}
