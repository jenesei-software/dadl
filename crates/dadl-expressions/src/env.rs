use crate::value::{ExprValue, ValueType};
use std::collections::BTreeMap;

/// Static type environment for compiling expressions.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TypeEnvironment {
    variables: BTreeMap<String, ValueType>,
}

impl TypeEnvironment {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_var(mut self, name: impl Into<String>, value_type: ValueType) -> Self {
        self.variables.insert(name.into(), value_type);
        self
    }

    pub fn insert(&mut self, name: impl Into<String>, value_type: ValueType) {
        self.variables.insert(name.into(), value_type);
    }

    pub fn get(&self, name: &str) -> Option<&ValueType> {
        self.variables.get(name)
    }
}

/// Runtime evaluation context for compiled expressions.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EvaluationContext {
    variables: BTreeMap<String, ExprValue>,
}

impl EvaluationContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_var(mut self, name: impl Into<String>, value: ExprValue) -> Self {
        self.variables.insert(name.into(), value);
        self
    }

    pub fn insert(&mut self, name: impl Into<String>, value: ExprValue) {
        self.variables.insert(name.into(), value);
    }

    pub fn get(&self, name: &str) -> Option<&ExprValue> {
        self.variables.get(name)
    }
}
