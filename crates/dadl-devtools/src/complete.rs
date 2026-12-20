use dadl_model::{ApplicationModel, EntityModel, FieldModel, FieldType};
use serde::Serialize;
use std::collections::BTreeSet;

/// One autocomplete suggestion returned by model source completion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompletionItem {
    pub label: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insert_text: Option<String>,
}

const ROOT_KEYWORDS: &[&str] = &[
    "application",
    "entities",
    "permissions",
    "plugins",
    "version",
    "views",
    "workflows",
];

const MODEL_KEYWORDS: &[&str] = &[
    "computed",
    "default",
    "field",
    "fields",
    "guard",
    "id",
    "initial",
    "materialized",
    "required",
    "roles",
    "set",
    "target",
    "transitions",
    "type",
    "unique",
    "values",
];

const FUNCTIONS: &[(&str, &str)] = &[
    ("lower", "(String) -> String"),
    ("upper", "(String) -> String"),
    ("length", "(String) -> Integer"),
    ("concat", "(String, ...) -> String"),
    ("contains", "(String, String) -> Boolean"),
    ("startsWith", "(String, String) -> Boolean"),
    ("endsWith", "(String, String) -> Boolean"),
    ("coalesce", "(T, T, ...) -> T"),
];

fn field_detail(field: &FieldModel) -> String {
    let type_name = match field.field_type {
        FieldType::String => "string",
        FieldType::Email => "email",
        FieldType::Text => "text",
        FieldType::Enum => "enum",
        FieldType::Integer => "integer",
        FieldType::Decimal => "decimal",
        FieldType::Boolean => "boolean",
        FieldType::Date => "date",
        FieldType::Datetime => "datetime",
        FieldType::Reference => "reference",
    };
    if field.is_computed() {
        format!("{type_name} (computed)")
    } else {
        type_name.to_string()
    }
}

fn current_entity_from_source(source: &str, line: usize) -> Option<String> {
    let mut section: Option<String> = None;
    let mut entity: Option<String> = None;
    for raw in source.lines().take(line.saturating_sub(1)) {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = raw
            .chars()
            .take_while(|character| *character == ' ')
            .count();
        if indent == 0 {
            section = trimmed
                .strip_suffix(':')
                .map(|value| value.trim().to_string());
            entity = None;
        } else if section.as_deref() == Some("entities")
            && indent == 2
            && let Some(key) = trimmed.strip_suffix(':')
        {
            entity = Some(key.trim().trim_matches('"').trim_matches('\'').to_string());
        }
    }
    entity
}

fn resolve_target_entity<'a>(
    model: &'a ApplicationModel,
    current_entity: Option<&str>,
    segments: &[&str],
) -> Option<&'a EntityModel> {
    let mut entity_name: String;
    let mut rest = segments;
    if let Some(current) = current_entity {
        entity_name = current.to_string();
    } else {
        let first = *segments.first()?;
        if !model.entities.contains_key(first) {
            return None;
        }
        entity_name = first.to_string();
        rest = &segments[1..];
    }
    for segment in rest {
        let entity = model.entities.get(&entity_name)?;
        let field = entity.fields.get(*segment)?;
        if field.field_type == FieldType::Reference && !field.is_computed() {
            entity_name = field.target.clone()?;
        } else {
            return None;
        }
    }
    model.entities.get(&entity_name)
}

pub fn complete_model(
    model: Option<&ApplicationModel>,
    source: &str,
    line: usize,
    column: usize,
) -> Vec<CompletionItem> {
    let line_text = source.lines().nth(line.saturating_sub(1)).unwrap_or("");
    let prefix: String = line_text.chars().take(column).collect();
    let token: String = prefix
        .chars()
        .rev()
        .take_while(|character| {
            character.is_ascii_alphanumeric() || *character == '_' || *character == '.'
        })
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    let (path_prefix, partial) = match token.rfind('.') {
        Some(index) => (&token[..=index], &token[index + 1..]),
        None => ("", token.as_str()),
    };
    let partial_lower = partial.to_ascii_lowercase();
    let mut items: BTreeSet<(String, String, String)> = BTreeSet::new();
    // (label, kind, detail)

    if !path_prefix.is_empty() {
        if let Some(model) = model {
            let current_entity = current_entity_from_source(source, line);
            let segments: Vec<&str> = path_prefix.trim_end_matches('.').split('.').collect();
            if let Some(target) = resolve_target_entity(model, current_entity.as_deref(), &segments)
            {
                for (field_name, field) in &target.fields {
                    if !field_name.to_ascii_lowercase().starts_with(&partial_lower) {
                        continue;
                    }
                    let label = format!("{path_prefix}{field_name}");
                    items.insert((label, "field".to_string(), field_detail(field)));
                }
            }
        }
        return render_items(items);
    }

    let mut add = |label: String, kind: &str, detail: Option<String>| {
        if !label.to_ascii_lowercase().starts_with(&partial_lower) {
            return;
        }
        items.insert((label, kind.to_string(), detail.unwrap_or_default()));
    };

    for keyword in ROOT_KEYWORDS.iter().chain(MODEL_KEYWORDS.iter()) {
        add((*keyword).to_string(), "keyword", None);
    }
    for (name, signature) in FUNCTIONS {
        add(
            (*name).to_string(),
            "function",
            Some((*signature).to_string()),
        );
    }
    if let Some(model) = model {
        for entity_name in model.entities.keys() {
            add(entity_name.clone(), "entity", Some("entity".to_string()));
        }
        let current_entity = current_entity_from_source(source, line);
        if let Some(entity) = current_entity
            .as_deref()
            .and_then(|name| model.entities.get(name))
        {
            for (field_name, field) in &entity.fields {
                add(field_name.clone(), "field", Some(field_detail(field)));
            }
        } else {
            for entity in model.entities.values() {
                for (field_name, field) in &entity.fields {
                    add(field_name.clone(), "field", Some(field_detail(field)));
                }
            }
        }
    }
    render_items(items)
}

fn render_items(items: BTreeSet<(String, String, String)>) -> Vec<CompletionItem> {
    items
        .into_iter()
        .take(100)
        .map(|(label, kind, detail)| CompletionItem {
            label,
            kind,
            detail: if detail.is_empty() {
                None
            } else {
                Some(detail)
            },
            insert_text: None,
        })
        .collect()
}
