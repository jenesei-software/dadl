use crate::ToolError;
use dadl_analyzer::entity_type_environment;
use dadl_dependencies::DependencyGraph;
use dadl_expressions::ExpressionEngine;
use dadl_model::ApplicationModel;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// Dependency graph report across all entities with computed fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GraphReport {
    pub entities: Vec<EntityGraphReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EntityGraphReport {
    pub entity: String,
    pub evaluation_order: Vec<String>,
    pub nodes: Vec<GraphNodeReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GraphNodeReport {
    pub field: String,
    pub expression: String,
    pub dependencies: Vec<String>,
    pub external_inputs: Vec<String>,
}

/// Build computed-field dependency graphs for every entity.
pub fn dependency_graph(model: &ApplicationModel) -> Result<GraphReport, ToolError> {
    let mut entities = Vec::new();
    for (entity_name, entity) in &model.entities {
        let computed_fields: Vec<(&String, &str)> = entity
            .fields
            .iter()
            .filter_map(|(name, field)| {
                field
                    .computed
                    .as_deref()
                    .map(|expression| (name, expression))
            })
            .collect();
        if computed_fields.is_empty() {
            continue;
        }
        let environment = entity_type_environment(model, entity_name).ok_or_else(|| {
            ToolError::new(
                "DADL_UNKNOWN_ENTITY",
                format!("unknown entity `{entity_name}`"),
            )
        })?;
        let computed_names: BTreeSet<String> = computed_fields
            .iter()
            .map(|(name, _)| (*name).clone())
            .collect();
        let mut compiled_map = BTreeMap::new();
        let mut expressions = BTreeMap::new();
        let mut references_map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (field_name, expression) in &computed_fields {
            let compiled =
                ExpressionEngine::compile(expression, &environment).map_err(|error| {
                    ToolError::new(
                        "DADL_INVALID_EXPRESSION",
                        format!("`{entity_name}.{field_name}`: {error}"),
                    )
                })?;
            references_map.insert((*field_name).clone(), compiled.references().clone());
            expressions.insert((*field_name).clone(), (*expression).to_string());
            compiled_map.insert((*field_name).clone(), compiled);
        }
        let graph = DependencyGraph::build(compiled_map).map_err(|error| {
            ToolError::new("DADL_DEPENDENCY_ERROR", format!("`{entity_name}`: {error}"))
        })?;
        let mut nodes = Vec::new();
        for field_name in expressions.keys() {
            let dependencies = graph
                .dependencies(field_name)
                .map(|deps| deps.iter().cloned().collect::<Vec<_>>())
                .unwrap_or_default();
            let external_inputs = references_map
                .get(field_name)
                .map(|refs| {
                    refs.iter()
                        .filter(|reference| !computed_names.contains(*reference))
                        .cloned()
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            nodes.push(GraphNodeReport {
                field: field_name.clone(),
                expression: expressions[field_name].clone(),
                dependencies,
                external_inputs,
            });
        }
        entities.push(EntityGraphReport {
            entity: entity_name.clone(),
            evaluation_order: graph.evaluation_order().to_vec(),
            nodes,
        });
    }
    Ok(GraphReport { entities })
}
