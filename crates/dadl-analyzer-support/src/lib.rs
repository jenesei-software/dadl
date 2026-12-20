//! Shared analysis helpers used by the DADL analyzer and standard plugins.

use dadl_expressions::{TypeEnvironment, ValueType};
use dadl_model::{
    ApplicationMeta, ApplicationModel, DefaultValue, Diagnostic, EntityModel, FieldModel, FieldType,
};
use dadl_parser::{RawValue, StringStyle};
use std::collections::{BTreeMap, BTreeSet};

pub fn child_path(path: &str, key: &str) -> String {
    if path == "$" {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}
pub fn index_path(path: &str, index: usize) -> String {
    if path == "$" {
        format!("$.{index}")
    } else {
        format!("{path}.{index}")
    }
}
pub fn matches_name(value: &str, allow_hyphen: bool) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_lowercase() {
        return false;
    }
    chars.all(|ch| {
        ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || (allow_hyphen && ch == '-')
    })
}
/// Mutable analysis state shared across section validators.
pub struct AnalysisContext {
    pub diagnostics: Vec<Diagnostic>,
    entity_ids: BTreeSet<String>,
    field_ids: BTreeSet<String>,
}

impl Default for AnalysisContext {
    fn default() -> Self {
        Self::new()
    }
}

impl AnalysisContext {
    pub fn new() -> Self {
        Self {
            diagnostics: Vec::new(),
            entity_ids: BTreeSet::new(),
            field_ids: BTreeSet::new(),
        }
    }

    pub fn into_diagnostics(self) -> Vec<Diagnostic> {
        self.diagnostics
    }

    pub fn claim_entity_id(&mut self, id: String) -> bool {
        self.entity_ids.insert(id)
    }

    pub fn claim_field_id(&mut self, id: String) -> bool {
        self.field_ids.insert(id)
    }

    pub fn error(&mut self, code: &str, path: impl Into<String>, message: impl Into<String>) {
        self.diagnostics
            .push(Diagnostic::error(code, path, message));
    }

    pub fn validate_optional_id(&mut self, value: Option<&RawValue>, path: &str) -> Option<String> {
        let value = value?;
        let Some(text) = value.as_str() else {
            self.error("DADL_INVALID_TYPE", path, "`id` must be a string");
            return None;
        };
        if !matches_name(text, true) {
            self.error(
                "DADL_INVALID_ID",
                path,
                "`id` must match ^[a-z][a-z0-9_-]*$",
            );
        }
        Some(text.to_string())
    }

    pub fn validate_application(&mut self, application: Option<&RawValue>) -> ApplicationMeta {
        let Some(application) = application else {
            self.error(
                "DADL_MISSING_PROPERTY",
                "application",
                "missing required property `application`",
            );
            return ApplicationMeta {
                id: String::new(),
                name: String::new(),
            };
        };
        let Some(entries) = application.as_mapping() else {
            self.error(
                "DADL_INVALID_TYPE",
                "application",
                "application must be a mapping",
            );
            return ApplicationMeta {
                id: String::new(),
                name: String::new(),
            };
        };

        for (key, _) in entries {
            if !matches!(key.as_str(), "id" | "name") {
                self.error(
                    "DADL_UNKNOWN_PROPERTY",
                    child_path("application", key),
                    format!("unknown application property `{key}`"),
                );
            }
        }

        let id = self.validate_application_id(application.get("id"));
        let name = self.validate_application_name(application.get("name"));
        ApplicationMeta { id, name }
    }

    pub fn validate_application_id(&mut self, value: Option<&RawValue>) -> String {
        let Some(value) = value else {
            self.error(
                "DADL_MISSING_PROPERTY",
                "application.id",
                "missing required property `application.id`",
            );
            return String::new();
        };
        let Some(text) = value.as_str() else {
            self.error(
                "DADL_INVALID_TYPE",
                "application.id",
                "application.id must be a string",
            );
            return String::new();
        };
        if !matches_name(text, true) {
            self.error(
                "DADL_INVALID_NAME",
                "application.id",
                "application.id must match ^[a-z][a-z0-9-]*$",
            );
        }
        text.to_string()
    }

    pub fn validate_application_name(&mut self, value: Option<&RawValue>) -> String {
        let Some(value) = value else {
            self.error(
                "DADL_MISSING_PROPERTY",
                "application.name",
                "missing required property `application.name`",
            );
            return String::new();
        };
        let Some(text) = value.as_str() else {
            self.error(
                "DADL_INVALID_TYPE",
                "application.name",
                "application.name must be a string",
            );
            return String::new();
        };
        if text.trim().is_empty() {
            self.error(
                "DADL_INVALID_VALUE",
                "application.name",
                "application.name must not be empty",
            );
        }
        text.to_string()
    }

    pub fn validate_field_type(
        &mut self,
        value: Option<&RawValue>,
        type_path: &str,
    ) -> Option<FieldType> {
        match value {
            None => {
                self.error(
                    "DADL_MISSING_PROPERTY",
                    type_path,
                    "missing required property `type`",
                );
                None
            }
            Some(value) => match value.as_str() {
                Some(type_name) => match FieldType::from_name(type_name) {
                    Some(field_type) => Some(field_type),
                    None => {
                        self.error(
                            "DADL_INVALID_FIELD_TYPE",
                            type_path,
                            format!("unknown field type `{type_name}`"),
                        );
                        None
                    }
                },
                None => {
                    self.error(
                        "DADL_INVALID_FIELD_TYPE",
                        type_path,
                        "field type must be a string",
                    );
                    None
                }
            },
        }
    }

    pub fn validate_bool_property(
        &mut self,
        value: Option<&RawValue>,
        path: &str,
        property: &str,
    ) -> bool {
        match value {
            None => false,
            Some(RawValue::Bool(value)) => *value,
            Some(_) => {
                self.error(
                    "DADL_INVALID_TYPE",
                    path,
                    format!("`{property}` must be a boolean"),
                );
                false
            }
        }
    }

    pub fn validate_values(
        &mut self,
        value: Option<&RawValue>,
        field_path: &str,
        field_type: Option<FieldType>,
    ) -> Option<Vec<String>> {
        let values_path = child_path(field_path, "values");
        match field_type {
            Some(FieldType::Enum) => {}
            Some(_) => {
                if value.is_some() {
                    self.error(
                        "DADL_INVALID_CONSTRAINT",
                        &values_path,
                        "`values` is only allowed on enum fields",
                    );
                }
                return None;
            }
            None => return None,
        }

        let Some(value) = value else {
            self.error(
                "DADL_MISSING_PROPERTY",
                &values_path,
                "enum field must declare `values`",
            );
            return None;
        };
        let Some(items) = value.as_sequence() else {
            self.error(
                "DADL_INVALID_TYPE",
                &values_path,
                "enum values must be a sequence",
            );
            return None;
        };
        if items.is_empty() {
            self.error(
                "DADL_INVALID_CONSTRAINT",
                &values_path,
                "enum values must not be empty",
            );
            return Some(Vec::new());
        }

        let mut values = Vec::new();
        let mut seen = BTreeSet::new();
        let mut duplicate = false;
        for (index, item) in items.iter().enumerate() {
            let item_path = index_path(&values_path, index);
            match item {
                RawValue::String { value, .. } if !value.is_empty() => {
                    if !seen.insert(value.clone()) {
                        duplicate = true;
                    }
                    values.push(value.clone());
                }
                RawValue::String { .. } => self.error(
                    "DADL_INVALID_VALUE",
                    &item_path,
                    "enum value must not be empty",
                ),
                _ => self.error(
                    "DADL_INVALID_TYPE",
                    &item_path,
                    "enum value must be a string",
                ),
            }
        }
        if duplicate {
            self.error(
                "DADL_INVALID_CONSTRAINT",
                &values_path,
                "enum values must be unique",
            );
        }
        Some(values)
    }

    pub fn validate_target(
        &mut self,
        value: Option<&RawValue>,
        field_path: &str,
        field_type: Option<FieldType>,
        declared_entities: &BTreeSet<String>,
    ) -> Option<String> {
        let target_path = child_path(field_path, "target");
        match field_type {
            Some(FieldType::Reference) => {}
            Some(_) => {
                if value.is_some() {
                    self.error(
                        "DADL_INVALID_CONSTRAINT",
                        &target_path,
                        "`target` is only allowed on reference fields",
                    );
                }
                return None;
            }
            None => return None,
        }

        let Some(value) = value else {
            self.error(
                "DADL_MISSING_PROPERTY",
                &target_path,
                "reference field must declare `target`",
            );
            return None;
        };
        let Some(target) = value.as_str() else {
            self.error(
                "DADL_INVALID_TYPE",
                &target_path,
                "reference target must be a string",
            );
            return None;
        };
        if target.is_empty() {
            self.error(
                "DADL_INVALID_VALUE",
                &target_path,
                "reference target must not be empty",
            );
        } else if !declared_entities.contains(target) {
            self.error(
                "DADL_UNKNOWN_REFERENCE",
                &target_path,
                format!("unknown reference target `{target}`"),
            );
        }
        Some(target.to_string())
    }

    pub fn validate_default(
        &mut self,
        value: Option<&RawValue>,
        field_path: &str,
        field_type: Option<FieldType>,
        enum_values: &[String],
    ) -> Option<DefaultValue> {
        let value = value?;
        let field_type = field_type?;
        let default_path = child_path(field_path, "default");
        let invalid = |analyzer: &mut Self, message: String| {
            analyzer.error("DADL_INVALID_DEFAULT", &default_path, message);
            None
        };

        match field_type {
            FieldType::String | FieldType::Email | FieldType::Text => match value {
                RawValue::String { value, .. } => Some(DefaultValue::String(value.clone())),
                _ => invalid(self, "default must be a string".to_string()),
            },
            FieldType::Integer => match value {
                RawValue::Integer(value) => Some(DefaultValue::Integer(*value)),
                _ => invalid(self, "default must be an integer".to_string()),
            },
            FieldType::Decimal => match value {
                RawValue::Decimal(value) => Some(DefaultValue::Decimal(value.clone())),
                RawValue::Integer(value) => Some(DefaultValue::Decimal(value.to_string())),
                _ => invalid(self, "default must be a decimal number".to_string()),
            },
            FieldType::Boolean => match value {
                RawValue::Bool(value) => Some(DefaultValue::Boolean(*value)),
                _ => invalid(self, "default must be a boolean".to_string()),
            },
            FieldType::Date => match value {
                RawValue::String {
                    style: StringStyle::Plain,
                    ..
                } => invalid(
                    self,
                    "date default must be a quoted ISO-8601 date string (YYYY-MM-DD)".to_string(),
                ),
                RawValue::String { value, .. } if is_valid_date(value) => {
                    Some(DefaultValue::Date(value.clone()))
                }
                RawValue::String { .. } => invalid(
                    self,
                    "date default must be a valid ISO-8601 date (YYYY-MM-DD)".to_string(),
                ),
                _ => invalid(
                    self,
                    "date default must be a quoted ISO-8601 date string (YYYY-MM-DD)".to_string(),
                ),
            },
            FieldType::Datetime => match value {
                RawValue::String {
                    style: StringStyle::Plain,
                    ..
                } => invalid(
                    self,
                    "datetime default must be a quoted RFC 3339 timestamp".to_string(),
                ),
                RawValue::String { value, .. } if is_valid_rfc3339(value) => {
                    Some(DefaultValue::DateTime(value.clone()))
                }
                RawValue::String { .. } => invalid(
                    self,
                    "datetime default must be a valid RFC 3339 timestamp".to_string(),
                ),
                _ => invalid(
                    self,
                    "datetime default must be a quoted RFC 3339 timestamp".to_string(),
                ),
            },
            FieldType::Enum => match value {
                RawValue::String { value, .. } if enum_values.contains(value) => {
                    Some(DefaultValue::String(value.clone()))
                }
                RawValue::String { value, .. } => invalid(
                    self,
                    format!("enum default `{value}` is not one of the declared values"),
                ),
                _ => invalid(
                    self,
                    "enum default must be one of the declared string values".to_string(),
                ),
            },
            FieldType::Reference => match value {
                RawValue::String { value, .. } if !value.is_empty() => {
                    Some(DefaultValue::String(value.clone()))
                }
                _ => invalid(
                    self,
                    "reference default must be a non-empty string".to_string(),
                ),
            },
        }
    }
}

pub fn policy_environment_from_entities(
    entities: &BTreeMap<String, EntityModel>,
    entity_name: &str,
) -> Option<TypeEnvironment> {
    let entity = entities.get(entity_name)?;
    let mut environment = TypeEnvironment::new();
    let mut visiting = BTreeSet::new();
    visiting.insert(entity_name.to_string());
    for (field_name, field_model) in &entity.fields {
        if field_model.is_computed() {
            continue;
        }
        environment.insert(
            field_name.clone(),
            policy_field_env_type(entities, field_model, &mut visiting),
        );
    }
    let mut actor = BTreeMap::new();
    actor.insert("id".to_string(), ValueType::String);
    actor.insert("role".to_string(), ValueType::String);
    environment.insert("actor", ValueType::Object(actor));
    environment.insert("record_id", ValueType::String);
    Some(environment)
}

fn policy_field_env_type(
    entities: &BTreeMap<String, EntityModel>,
    field: &FieldModel,
    visiting: &mut BTreeSet<String>,
) -> ValueType {
    match field.field_type {
        FieldType::String | FieldType::Email | FieldType::Text | FieldType::Enum => {
            ValueType::String
        }
        FieldType::Integer => ValueType::Integer,
        FieldType::Decimal => ValueType::Decimal,
        FieldType::Boolean => ValueType::Boolean,
        FieldType::Date => ValueType::Date,
        FieldType::Datetime => ValueType::DateTime,
        FieldType::Reference => {
            let mut fields = BTreeMap::new();
            fields.insert("id".to_string(), ValueType::String);
            let Some(target) = field.target.as_deref() else {
                return ValueType::Object(fields);
            };
            let Some(target_entity) = entities.get(target) else {
                return ValueType::Object(fields);
            };
            if !visiting.insert(target.to_string()) {
                return ValueType::Object(fields);
            }
            for (name, field_model) in &target_entity.fields {
                if field_model.is_computed() {
                    continue;
                }
                fields.insert(
                    name.clone(),
                    policy_field_env_type(entities, field_model, visiting),
                );
            }
            visiting.remove(target);
            ValueType::Object(fields)
        }
    }
}

pub fn field_env_type(
    field: &FieldModel,
    model: &ApplicationModel,
    visiting: &mut BTreeSet<String>,
) -> ValueType {
    match field.field_type {
        FieldType::String | FieldType::Email | FieldType::Text | FieldType::Enum => {
            ValueType::String
        }
        FieldType::Integer => ValueType::Integer,
        FieldType::Decimal => ValueType::Decimal,
        FieldType::Boolean => ValueType::Boolean,
        FieldType::Date => ValueType::Date,
        FieldType::Datetime => ValueType::DateTime,
        FieldType::Reference => {
            let Some(target) = field.target.as_deref() else {
                return ValueType::Object(BTreeMap::new());
            };
            let Some(target_entity) = model.entities.get(target) else {
                return ValueType::Object(BTreeMap::new());
            };
            if !visiting.insert(target.to_string()) {
                return ValueType::Object(BTreeMap::new());
            }
            let fields = target_entity
                .fields
                .iter()
                .map(|(name, field_model)| {
                    (name.clone(), field_env_type(field_model, model, visiting))
                })
                .collect();
            visiting.remove(target);
            ValueType::Object(fields)
        }
    }
}

pub fn declared_computed_value_type(field_type: FieldType) -> Option<ValueType> {
    Some(match field_type {
        FieldType::String | FieldType::Email | FieldType::Text => ValueType::String,
        FieldType::Integer => ValueType::Integer,
        FieldType::Decimal => ValueType::Decimal,
        FieldType::Boolean => ValueType::Boolean,
        FieldType::Date => ValueType::Date,
        FieldType::Datetime => ValueType::DateTime,
        FieldType::Enum | FieldType::Reference => return None,
    })
}

pub fn value_type_name(value: &ValueType) -> String {
    match value {
        ValueType::Null => "null".to_string(),
        ValueType::Boolean => "boolean".to_string(),
        ValueType::Integer => "integer".to_string(),
        ValueType::Decimal => "decimal".to_string(),
        ValueType::String => "string".to_string(),
        ValueType::Date => "date".to_string(),
        ValueType::DateTime => "datetime".to_string(),
        ValueType::Object(_) => "object".to_string(),
    }
}

pub fn is_valid_date(value: &str) -> bool {
    parse_date(value).is_some()
}

pub fn parse_date(value: &str) -> Option<(i32, u32, u32)> {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    if !bytes[..4].iter().all(u8::is_ascii_digit)
        || !bytes[5..7].iter().all(u8::is_ascii_digit)
        || !bytes[8..].iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    let year: i32 = value[..4].parse().ok()?;
    let month: u32 = value[5..7].parse().ok()?;
    let day: u32 = value[8..].parse().ok()?;
    if year == 0 || !(1..=12).contains(&month) {
        return None;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    (day >= 1 && day <= max_day).then_some((year, month, day))
}

pub fn is_valid_rfc3339(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 20 {
        return false;
    }
    let separator = bytes[10];
    if separator != b'T' && separator != b't' {
        return false;
    }
    if parse_date(&value[..10]).is_none() {
        return false;
    }
    let time_and_zone = &value[11..];
    let (time, offset) = if let Some(time) = time_and_zone.strip_suffix(['Z', 'z']) {
        (time, None)
    } else if time_and_zone.len() >= 6 {
        let split = time_and_zone.len() - 6;
        let zone = &time_and_zone[split..];
        if zone.as_bytes()[0] != b'+' && zone.as_bytes()[0] != b'-' {
            return false;
        }
        if zone.as_bytes()[3] != b':' {
            return false;
        }
        let hours = &zone[1..3];
        let minutes = &zone[4..6];
        if !hours.bytes().all(|byte| byte.is_ascii_digit())
            || !minutes.bytes().all(|byte| byte.is_ascii_digit())
        {
            return false;
        }
        let hours: u32 = hours.parse().unwrap_or(99);
        let minutes: u32 = minutes.parse().unwrap_or(99);
        if hours > 23 || minutes > 59 {
            return false;
        }
        (&time_and_zone[..split], Some(zone))
    } else {
        return false;
    };
    let _ = offset;

    let (main_time, fraction) = match time.split_once('.') {
        Some((main, fraction)) => (main, Some(fraction)),
        None => (time, None),
    };
    if let Some(fraction) = fraction
        && (fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return false;
    }
    let parts: Vec<&str> = main_time.split(':').collect();
    if parts.len() != 3 {
        return false;
    }
    if parts
        .iter()
        .any(|part| part.len() != 2 || !part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return false;
    }
    let hours: u32 = parts[0].parse().unwrap_or(99);
    let minutes: u32 = parts[1].parse().unwrap_or(99);
    let seconds: u32 = parts[2].parse().unwrap_or(99);
    hours <= 23 && minutes <= 59 && seconds <= 59
}
