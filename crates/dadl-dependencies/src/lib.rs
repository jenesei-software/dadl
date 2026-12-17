//! Dependency graph, topological ordering, and incremental recomputation for DADL expressions.

mod engine;
mod error;
mod graph;
mod state;

pub use error::DependencyError;
pub use graph::DependencyGraph;
pub use state::{ComputationState, RecomputeReport};
