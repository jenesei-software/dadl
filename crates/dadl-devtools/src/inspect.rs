use dadl_model::{ApplicationModel, DefaultValue, FieldType, ViewPageModel};
use serde::Serialize;
use std::collections::BTreeMap;

/// Serializable model inspection summary for CLI and Studio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InspectReport {
    pub application_id: String,
    pub application_name: String,
    pub entity_count: usize,
    pub field_count: usize,
    pub computed_field_count: usize,
    pub entities: Vec<EntityInspect>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<PermissionsInspect>,
    pub workflows: Vec<WorkflowInspect>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub views: Option<ViewsInspect>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EntityInspect {
    pub name: String,
    pub id: String,
    pub fields: Vec<FieldInspect>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldInspect {
    pub name: String,
    pub id: String,
    #[serde(rename = "type")]
    pub field_type: String,
    pub required: bool,
    pub unique: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub computed: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PermissionsInspect {
    pub user_entity: String,
    pub role_field: String,
    pub role_name_field: String,
    pub policies: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkflowInspect {
    pub entity: String,
    pub field: String,
    pub initial: String,
    pub transitions: Vec<TransitionInspect>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TransitionInspect {
    pub from: String,
    pub to: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guard: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<String>>,
    pub set: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ViewsInspect {
    #[serde(rename = "default")]
    pub default_view: String,
    pub navigation: Vec<NavigationInspect>,
    pub pages: Vec<ViewPageInspect>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NavigationInspect {
    pub label: String,
    pub view: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ViewPageInspect {
    pub id: String,
    pub kind: String,
    pub entity: String,
    pub title: String,
    pub fields: Vec<String>,
    pub filters: Vec<String>,
    pub actions: Vec<String>,
}

/// Build a structured inspection summary from a normalized model.
pub fn inspect_model(model: &ApplicationModel) -> InspectReport {
    let mut entities = Vec::new();
    let mut field_count = 0;
    let mut computed_field_count = 0;
    for (entity_name, entity) in &model.entities {
        let mut fields = Vec::new();
        for (field_name, field) in &entity.fields {
            field_count += 1;
            if field.is_computed() {
                computed_field_count += 1;
            }
            fields.push(FieldInspect {
                name: field_name.clone(),
                id: field.id.clone(),
                field_type: field_type_name(field.field_type).to_string(),
                required: field.required,
                unique: field.unique,
                computed: field.computed.clone(),
                target: field.target.clone(),
                values: field.values.clone(),
                default: field.default.as_ref().map(format_default),
            });
        }
        entities.push(EntityInspect {
            name: entity_name.clone(),
            id: entity.id.clone(),
            fields,
        });
    }

    let permissions = model.permissions.as_ref().map(|permissions| {
        let mut policies = BTreeMap::new();
        for (entity, policy) in &permissions.policies {
            let mut actions = BTreeMap::new();
            for action in policy.actions.keys() {
                let roles = policy.allowed_roles(*action).unwrap_or(&[]).to_vec();
                actions.insert(action.as_name().to_string(), roles);
            }
            policies.insert(entity.clone(), actions);
        }
        PermissionsInspect {
            user_entity: permissions.user_entity.clone(),
            role_field: permissions.role_field.clone(),
            role_name_field: permissions.role_name_field.clone(),
            policies,
        }
    });

    let workflows = model
        .workflows
        .iter()
        .map(|(entity, workflow)| WorkflowInspect {
            entity: entity.clone(),
            field: workflow.field.clone(),
            initial: workflow.initial.clone(),
            transitions: workflow
                .transitions
                .iter()
                .map(|transition| TransitionInspect {
                    from: transition.from.clone(),
                    to: transition.to.clone(),
                    guard: transition.guard.clone(),
                    roles: transition.roles.clone(),
                    set: transition
                        .set
                        .iter()
                        .map(|(field, value)| (field.clone(), format_default(value)))
                        .chain(
                            transition
                                .set_expressions
                                .iter()
                                .map(|(field, expression)| {
                                    (field.clone(), format!("= {expression}"))
                                }),
                        )
                        .collect(),
                })
                .collect(),
        })
        .collect();

    let views = model.views.as_ref().map(|views| ViewsInspect {
        default_view: views.default_view.clone(),
        navigation: views
            .navigation
            .iter()
            .map(|item| NavigationInspect {
                label: item.label.clone(),
                view: item.view.clone(),
            })
            .collect(),
        pages: views
            .pages
            .iter()
            .map(|(id, page)| {
                let (kind, fields, filters, actions) = match page {
                    ViewPageModel::Table(table) => (
                        "table",
                        table
                            .columns
                            .iter()
                            .map(|field| field.field.clone())
                            .collect(),
                        table
                            .filters
                            .iter()
                            .map(|filter| filter.field.clone())
                            .collect(),
                        table
                            .actions
                            .iter()
                            .map(|action| action.kind.as_name().to_string())
                            .collect(),
                    ),
                    ViewPageModel::Form(form) => (
                        "form",
                        form.fields
                            .iter()
                            .map(|field| field.field.clone())
                            .collect(),
                        Vec::new(),
                        Vec::new(),
                    ),
                    ViewPageModel::Card(card) => (
                        "card",
                        card.fields
                            .iter()
                            .map(|field| field.field.clone())
                            .collect(),
                        Vec::new(),
                        card.actions
                            .iter()
                            .map(|action| action.kind.as_name().to_string())
                            .collect(),
                    ),
                };
                let (entity, title) = match page {
                    ViewPageModel::Table(table) => (&table.entity, &table.title),
                    ViewPageModel::Form(form) => (&form.entity, &form.title),
                    ViewPageModel::Card(card) => (&card.entity, &card.title),
                };
                ViewPageInspect {
                    id: id.clone(),
                    kind: kind.to_string(),
                    entity: entity.clone(),
                    title: title.clone(),
                    fields,
                    filters,
                    actions,
                }
            })
            .collect(),
    });

    InspectReport {
        application_id: model.application.id.clone(),
        application_name: model.application.name.clone(),
        entity_count: model.entities.len(),
        field_count,
        computed_field_count,
        entities,
        permissions,
        workflows,
        views,
    }
}

fn field_type_name(field_type: FieldType) -> &'static str {
    match field_type {
        FieldType::String => "string",
        FieldType::Email => "email",
        FieldType::Text => "text",
        FieldType::Integer => "integer",
        FieldType::Decimal => "decimal",
        FieldType::Boolean => "boolean",
        FieldType::Date => "date",
        FieldType::Datetime => "datetime",
        FieldType::Enum => "enum",
        FieldType::Reference => "reference",
    }
}

fn format_default(value: &DefaultValue) -> String {
    match value {
        DefaultValue::Boolean(value) => value.to_string(),
        DefaultValue::Integer(value) => value.to_string(),
        DefaultValue::String(value) => value.clone(),
        DefaultValue::Decimal(value) => value.clone(),
        DefaultValue::Date(value) => value.clone(),
        DefaultValue::DateTime(value) => value.clone(),
    }
}
