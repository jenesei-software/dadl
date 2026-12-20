use crate::ToolError;
use crate::eval::{expr_value_to_json, prepare_entity_evaluation};
use dadl_analyzer::entity_type_environment;
use dadl_dependencies::DependencyGraph;
use dadl_model::ApplicationModel;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// One executed computed-field step in a trace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TraceStep {
    pub field: String,
    pub expression: String,
    pub dependencies: Vec<String>,
    pub external_inputs: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ToolError>,
}

/// Deterministic computed-field evaluation trace for one entity and context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TraceReport {
    pub entity: String,
    pub steps: Vec<TraceStep>,
    pub values: BTreeMap<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ToolError>,
}

pub fn trace_entity(
    model: &ApplicationModel,
    entity_name: &str,
    context_json: &Value,
) -> Result<TraceReport, ToolError> {
    let entity = model.entities.get(entity_name).ok_or_else(|| {
        ToolError::new(
            "DADL_UNKNOWN_ENTITY",
            format!("unknown entity `{entity_name}`"),
        )
    })?;
    let environment = entity_type_environment(model, entity_name).ok_or_else(|| {
        ToolError::new(
            "DADL_UNKNOWN_ENTITY",
            format!("unknown entity `{entity_name}`"),
        )
    })?;
    let prepared = prepare_entity_evaluation(model, entity_name, &environment, context_json)?;
    let mut context = prepared.context;
    let mut cache = prepared.provided_computed;
    let compiled_names: BTreeSet<String> = prepared.compiled_computed.keys().cloned().collect();
    let graph = DependencyGraph::build(
        prepared
            .compiled_computed
            .iter()
            .map(|(name, compiled)| (name.clone(), compiled.clone())),
    )
    .map_err(|error| {
        ToolError::new("DADL_DEPENDENCY_ERROR", format!("`{entity_name}`: {error}"))
    })?;
    let mut steps = Vec::new();
    let mut report_error = None;
    for field_name in graph.evaluation_order() {
        let expression = entity
            .fields
            .get(field_name)
            .and_then(|field| field.computed.clone())
            .unwrap_or_default();
        let dependencies = graph
            .dependencies(field_name)
            .map(|deps| deps.iter().cloned().collect())
            .unwrap_or_default();
        let external_inputs: Vec<String> = prepared
            .compiled_computed
            .get(field_name)
            .map(|compiled| {
                compiled
                    .references()
                    .iter()
                    .filter(|reference| !compiled_names.contains(*reference))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        if let Some(value) = cache.get(field_name) {
            steps.push(TraceStep {
                field: field_name.clone(),
                expression,
                dependencies,
                external_inputs,
                value: Some(expr_value_to_json(value)),
                error: None,
            });
            continue;
        }
        let compiled = prepared
            .compiled_computed
            .get(field_name)
            .expect("graph node has compiled expression");
        match compiled.evaluate(&context) {
            Ok(value) => {
                context.insert(field_name.clone(), value.clone());
                cache.insert(field_name.clone(), value.clone());
                steps.push(TraceStep {
                    field: field_name.clone(),
                    expression,
                    dependencies,
                    external_inputs,
                    value: Some(expr_value_to_json(&value)),
                    error: None,
                });
            }
            Err(error) => {
                let tool_error = ToolError::new(
                    "DADL_EVAL_ERROR",
                    format!("computed field `{entity_name}.{field_name}` failed: {error}"),
                );
                steps.push(TraceStep {
                    field: field_name.clone(),
                    expression,
                    dependencies,
                    external_inputs,
                    value: None,
                    error: Some(tool_error.clone()),
                });
                report_error = Some(tool_error);
                break;
            }
        }
    }
    let values = cache
        .into_iter()
        .map(|(name, value)| (name, expr_value_to_json(&value)))
        .collect();
    Ok(TraceReport {
        entity: entity_name.to_string(),
        steps,
        values,
        error: report_error,
    })
}
