use dadl_expressions::{EvaluationContext, ExprValue};
use std::collections::BTreeMap;

/// Cached base context and computed node values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComputationState {
    pub(crate) base: EvaluationContext,
    pub(crate) computed: BTreeMap<String, ExprValue>,
}

impl ComputationState {
    /// Return the cached value of one computed node.
    pub fn value(&self, node: &str) -> Option<&ExprValue> {
        self.computed.get(node)
    }

    /// Return all computed node values in deterministic node-name order.
    pub fn computed_values(&self) -> &BTreeMap<String, ExprValue> {
        &self.computed
    }

    /// Return the base (external input) context.
    pub fn base_context(&self) -> &EvaluationContext {
        &self.base
    }
}

/// Result of an incremental recomputation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecomputeReport {
    pub recomputed: Vec<String>,
    pub skipped: Vec<String>,
}

pub(crate) fn insert_path(context: &mut EvaluationContext, path: &str, value: ExprValue) {
    let segments: Vec<&str> = path
        .split('.')
        .filter(|segment| !segment.is_empty())
        .collect();
    let Some((root, rest)) = segments.split_first() else {
        return;
    };
    if rest.is_empty() {
        context.insert(*root, value);
        return;
    }
    let mut root_object = match context.get(root) {
        Some(ExprValue::Object(map)) => map.clone(),
        _ => BTreeMap::new(),
    };
    insert_nested(&mut root_object, rest, value);
    context.insert(*root, ExprValue::Object(root_object));
}

fn insert_nested(map: &mut BTreeMap<String, ExprValue>, segments: &[&str], value: ExprValue) {
    let Some((head, rest)) = segments.split_first() else {
        return;
    };
    if rest.is_empty() {
        map.insert((*head).to_string(), value);
        return;
    }
    let entry = map
        .entry((*head).to_string())
        .or_insert_with(|| ExprValue::Object(BTreeMap::new()));
    if !matches!(entry, ExprValue::Object(_)) {
        *entry = ExprValue::Object(BTreeMap::new());
    }
    if let ExprValue::Object(inner) = entry {
        insert_nested(inner, rest, value);
    }
}

pub(crate) fn build_context(
    base: &EvaluationContext,
    computed: &BTreeMap<String, ExprValue>,
) -> EvaluationContext {
    let mut context = base.clone();
    for (node, value) in computed {
        insert_path(&mut context, node, value.clone());
    }
    context
}
