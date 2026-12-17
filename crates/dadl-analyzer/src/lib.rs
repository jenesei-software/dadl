//! Semantic analyzer and normalizer for DADL documents.

use dadl_dependencies::{DependencyError, DependencyGraph};
use dadl_expressions::{ExpressionEngine, TypeEnvironment, ValueType};
use dadl_model::{
    ApplicationMeta, ApplicationModel, DefaultValue, Diagnostic, EntityModel, EntityPolicyModel,
    FieldModel, FieldType, PermissionAction, PermissionsModel, WorkflowModel,
    WorkflowTransitionModel, sort_diagnostics,
};
use dadl_parser::{DocumentFormat, RawValue, StringStyle, parse_document};
use std::collections::{BTreeMap, BTreeSet};

/// Result of validating and normalizing a DADL document.
#[derive(Debug)]
pub struct CheckResult {
    pub valid: bool,
    pub model: Option<ApplicationModel>,
    pub diagnostics: Vec<Diagnostic>,
}

/// Parse, validate, and normalize a DADL document.
pub fn check_document(source: &str, format: DocumentFormat) -> CheckResult {
    let root = match parse_document(source, format) {
        Ok(root) => root,
        Err(mut diagnostics) => {
            sort_diagnostics(&mut diagnostics);
            return CheckResult {
                valid: false,
                model: None,
                diagnostics,
            };
        }
    };

    let (model, mut diagnostics) = analyze_root(&root);
    sort_diagnostics(&mut diagnostics);
    let valid = diagnostics.is_empty();
    CheckResult {
        valid,
        model: valid.then_some(model.expect("model exists when document is valid")),
        diagnostics,
    }
}

fn child_path(path: &str, key: &str) -> String {
    if path == "$" {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

fn index_path(path: &str, index: usize) -> String {
    if path == "$" {
        format!("$.{index}")
    } else {
        format!("{path}.{index}")
    }
}

fn matches_name(value: &str, allow_hyphen: bool) -> bool {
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

struct Analyzer {
    diagnostics: Vec<Diagnostic>,
    entity_ids: BTreeSet<String>,
    field_ids: BTreeSet<String>,
}

impl Analyzer {
    fn new() -> Self {
        Self {
            diagnostics: Vec::new(),
            entity_ids: BTreeSet::new(),
            field_ids: BTreeSet::new(),
        }
    }

    fn error(&mut self, code: &str, path: impl Into<String>, message: impl Into<String>) {
        self.diagnostics
            .push(Diagnostic::error(code, path, message));
    }

    fn validate_optional_id(&mut self, value: Option<&RawValue>, path: &str) -> Option<String> {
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

    fn validate_application(&mut self, application: Option<&RawValue>) -> ApplicationMeta {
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

    fn validate_application_id(&mut self, value: Option<&RawValue>) -> String {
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

    fn validate_application_name(&mut self, value: Option<&RawValue>) -> String {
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

    fn validate_entities(
        &mut self,
        entities: Option<&RawValue>,
        declared_entities: &BTreeSet<String>,
    ) -> BTreeMap<String, EntityModel> {
        let Some(entities) = entities else {
            self.error(
                "DADL_MISSING_PROPERTY",
                "entities",
                "missing required property `entities`",
            );
            return BTreeMap::new();
        };
        let Some(entries) = entities.as_mapping() else {
            self.error(
                "DADL_INVALID_TYPE",
                "entities",
                "entities must be a mapping",
            );
            return BTreeMap::new();
        };
        if entries.is_empty() {
            self.error(
                "DADL_INVALID_VALUE",
                "entities",
                "entities must declare at least one entity",
            );
            return BTreeMap::new();
        }

        let mut models = BTreeMap::new();
        for (entity_name, entity_value) in entries {
            let entity_path = child_path("entities", entity_name);
            if !matches_name(entity_name, false) {
                self.error(
                    "DADL_INVALID_NAME",
                    &entity_path,
                    format!("entity name `{entity_name}` must match ^[a-z][a-z0-9_]*$"),
                );
            }
            let Some(entity_entries) = entity_value.as_mapping() else {
                self.error(
                    "DADL_INVALID_TYPE",
                    &entity_path,
                    "entity must be a mapping",
                );
                continue;
            };
            for (key, _) in entity_entries {
                if !matches!(key.as_str(), "id" | "fields") {
                    self.error(
                        "DADL_UNKNOWN_PROPERTY",
                        child_path(&entity_path, key),
                        format!("unknown entity property `{key}`"),
                    );
                }
            }
            let explicit_id =
                self.validate_optional_id(entity_value.get("id"), &child_path(&entity_path, "id"));
            let normalized_id = match &explicit_id {
                Some(id) => format!("entity:{id}"),
                None => format!("entity:{entity_name}"),
            };
            if !self.entity_ids.insert(normalized_id.clone()) {
                let id_path = if entity_value.get("id").is_some() {
                    child_path(&entity_path, "id")
                } else {
                    entity_path.clone()
                };
                self.error(
                    "DADL_DUPLICATE_ID",
                    id_path,
                    format!("duplicate entity id `{normalized_id}`"),
                );
            }
            let fields = self.validate_fields(
                entity_name,
                &entity_path,
                entity_value.get("fields"),
                declared_entities,
            );
            models.insert(
                entity_name.clone(),
                EntityModel {
                    id: normalized_id,
                    fields,
                },
            );
        }
        models
    }

    fn validate_fields(
        &mut self,
        entity_name: &str,
        entity_path: &str,
        fields: Option<&RawValue>,
        declared_entities: &BTreeSet<String>,
    ) -> BTreeMap<String, FieldModel> {
        let fields_path = child_path(entity_path, "fields");
        let Some(fields) = fields else {
            self.error(
                "DADL_MISSING_PROPERTY",
                &fields_path,
                "missing required property `fields`",
            );
            return BTreeMap::new();
        };
        let Some(entries) = fields.as_mapping() else {
            self.error(
                "DADL_INVALID_TYPE",
                &fields_path,
                "fields must be a mapping",
            );
            return BTreeMap::new();
        };
        if entries.is_empty() {
            self.error(
                "DADL_INVALID_VALUE",
                &fields_path,
                "entity must declare at least one field",
            );
            return BTreeMap::new();
        }

        let mut models = BTreeMap::new();
        for (field_name, field_value) in entries {
            let field_path = child_path(&fields_path, field_name);
            if !matches_name(field_name, false) {
                self.error(
                    "DADL_INVALID_NAME",
                    &field_path,
                    format!("field name `{field_name}` must match ^[a-z][a-z0-9_]*$"),
                );
            }
            let Some(field_entries) = field_value.as_mapping() else {
                self.error("DADL_INVALID_TYPE", &field_path, "field must be a mapping");
                continue;
            };
            let explicit_id =
                self.validate_optional_id(field_value.get("id"), &child_path(&field_path, "id"));
            let normalized_id = match &explicit_id {
                Some(id) => format!("field:{id}"),
                None => format!("field:{entity_name}.{field_name}"),
            };
            if !self.field_ids.insert(normalized_id.clone()) {
                let id_path = if field_value.get("id").is_some() {
                    child_path(&field_path, "id")
                } else {
                    field_path.clone()
                };
                self.error(
                    "DADL_DUPLICATE_ID",
                    id_path,
                    format!("duplicate field id `{normalized_id}`"),
                );
            }

            let type_path = child_path(&field_path, "type");
            if field_value.get("computed").is_some() {
                for (key, _) in field_entries {
                    if !matches!(key.as_str(), "id" | "type" | "computed") {
                        self.error(
                            "DADL_INVALID_COMPUTED_FIELD",
                            child_path(&field_path, key),
                            format!("property `{key}` is not allowed on computed fields"),
                        );
                    }
                }
                let field_type = self.validate_field_type(field_value.get("type"), &type_path);
                if matches!(field_type, Some(FieldType::Enum | FieldType::Reference)) {
                    self.error(
                        "DADL_INVALID_COMPUTED_FIELD",
                        &type_path,
                        "computed field type must be a scalar type (enum and reference are not supported)",
                    );
                }
                let computed_path = child_path(&field_path, "computed");
                let expression = match field_value.get("computed") {
                    Some(RawValue::String { value, .. }) if !value.trim().is_empty() => {
                        Some(value.clone())
                    }
                    Some(RawValue::String { .. }) => {
                        self.error(
                            "DADL_INVALID_COMPUTED_FIELD",
                            &computed_path,
                            "`computed` must be a non-empty expression string",
                        );
                        None
                    }
                    _ => {
                        self.error(
                            "DADL_INVALID_COMPUTED_FIELD",
                            &computed_path,
                            "`computed` must be a string expression",
                        );
                        None
                    }
                };
                let effective_type = field_type.unwrap_or(FieldType::String);
                let mut model = FieldModel::new(normalized_id, effective_type);
                model.computed = expression;
                models.insert(field_name.clone(), model);
                continue;
            }

            for (key, _) in field_entries {
                if !matches!(
                    key.as_str(),
                    "id" | "type" | "required" | "unique" | "values" | "target" | "default"
                ) {
                    self.error(
                        "DADL_UNKNOWN_PROPERTY",
                        child_path(&field_path, key),
                        format!("unknown field property `{key}`"),
                    );
                }
            }

            let required = self.validate_bool_property(
                field_value.get("required"),
                &child_path(&field_path, "required"),
                "required",
            );
            let unique = self.validate_bool_property(
                field_value.get("unique"),
                &child_path(&field_path, "unique"),
                "unique",
            );

            let field_type = self.validate_field_type(field_value.get("type"), &type_path);

            let values = self.validate_values(field_value.get("values"), &field_path, field_type);
            let target = self.validate_target(
                field_value.get("target"),
                &field_path,
                field_type,
                declared_entities,
            );
            let default = self.validate_default(
                field_value.get("default"),
                &field_path,
                field_type,
                values.as_deref().unwrap_or(&[]),
            );

            let effective_type = field_type.unwrap_or(FieldType::String);
            let mut model = FieldModel::new(normalized_id, effective_type);
            model.required = required;
            model.unique = unique;
            if effective_type == FieldType::Enum {
                model.values = values;
            }
            if effective_type == FieldType::Reference {
                model.target = target;
            }
            model.default = default;
            models.insert(field_name.clone(), model);
        }
        models
    }

    fn validate_field_type(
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

    fn validate_bool_property(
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

    fn validate_values(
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

    fn validate_target(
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

    fn validate_default(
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

    fn validate_permissions(
        &mut self,
        value: Option<&RawValue>,
        entities: &BTreeMap<String, EntityModel>,
    ) -> Option<PermissionsModel> {
        let value = value?;
        let permissions_path = "permissions";
        let Some(entries) = value.as_mapping() else {
            self.error(
                "DADL_INVALID_PERMISSIONS",
                permissions_path,
                "`permissions` must be a mapping",
            );
            return None;
        };
        for (key, _) in entries {
            if !matches!(
                key.as_str(),
                "user_entity" | "role_field" | "role_name_field" | "policies"
            ) {
                self.error(
                    "DADL_INVALID_PERMISSIONS",
                    child_path(permissions_path, key),
                    format!("unknown permissions property `{key}`"),
                );
            }
        }

        let user_entity = self.required_permissions_string(
            value.get("user_entity"),
            &child_path(permissions_path, "user_entity"),
            "user_entity",
        );
        let user_entity_model = user_entity
            .as_ref()
            .and_then(|name| entities.get(name))
            .or_else(|| {
                if let Some(name) = &user_entity {
                    self.error(
                        "DADL_INVALID_PERMISSIONS",
                        child_path(permissions_path, "user_entity"),
                        format!("`user_entity` references unknown entity `{name}`"),
                    );
                }
                None
            });

        let role_field = self.required_permissions_string(
            value.get("role_field"),
            &child_path(permissions_path, "role_field"),
            "role_field",
        );
        let mut role_entity: Option<String> = None;
        if let (Some(user_name), Some(field_name), Some(entity_model)) =
            (&user_entity, &role_field, user_entity_model)
        {
            let field_path = child_path(permissions_path, "role_field");
            match entity_model.fields.get(field_name) {
                Some(field_model) if field_model.is_computed() => self.error(
                    "DADL_INVALID_PERMISSIONS",
                    &field_path,
                    format!("`role_field` `{user_name}.{field_name}` must not be computed"),
                ),
                Some(field_model) if field_model.field_type != FieldType::Reference => self.error(
                    "DADL_INVALID_PERMISSIONS",
                    &field_path,
                    format!("`role_field` `{user_name}.{field_name}` must be a reference field"),
                ),
                Some(field_model) => match field_model.target.clone() {
                    Some(target) if entities.contains_key(&target) => role_entity = Some(target),
                    Some(target) => self.error(
                        "DADL_INVALID_PERMISSIONS",
                        &field_path,
                        format!("`role_field` targets unknown role entity `{target}`"),
                    ),
                    None => self.error(
                        "DADL_INVALID_PERMISSIONS",
                        &field_path,
                        format!("`role_field` `{user_name}.{field_name}` has no target"),
                    ),
                },
                None => self.error(
                    "DADL_INVALID_PERMISSIONS",
                    &field_path,
                    format!("`role_field` `{user_name}.{field_name}` is not declared"),
                ),
            }
        }

        let role_name_field = self.required_permissions_string(
            value.get("role_name_field"),
            &child_path(permissions_path, "role_name_field"),
            "role_name_field",
        );
        if let (Some(role_name), Some(field_name)) = (&role_entity, &role_name_field) {
            let field_path = child_path(permissions_path, "role_name_field");
            match entities
                .get(role_name)
                .and_then(|entity| entity.fields.get(field_name))
            {
                Some(field_model) if field_model.is_computed() => self.error(
                    "DADL_INVALID_PERMISSIONS",
                    &field_path,
                    format!("`role_name_field` `{role_name}.{field_name}` must not be computed"),
                ),
                Some(field_model)
                    if !matches!(
                        field_model.field_type,
                        FieldType::String | FieldType::Email | FieldType::Text | FieldType::Enum
                    ) =>
                {
                    self.error(
                        "DADL_INVALID_PERMISSIONS",
                        &field_path,
                        format!(
                            "`role_name_field` `{role_name}.{field_name}` must be a string-like field"
                        ),
                    );
                }
                Some(_) => {}
                None => self.error(
                    "DADL_INVALID_PERMISSIONS",
                    &field_path,
                    format!("`role_name_field` `{role_name}.{field_name}` is not declared"),
                ),
            }
        }

        let policies_path = child_path(permissions_path, "policies");
        let mut policies = BTreeMap::new();
        match value.get("policies") {
            None => self.error(
                "DADL_INVALID_PERMISSIONS",
                &policies_path,
                "missing required property `policies`",
            ),
            Some(raw_policies) => match raw_policies.as_mapping() {
                None => self.error(
                    "DADL_INVALID_PERMISSIONS",
                    &policies_path,
                    "`policies` must be a mapping",
                ),
                Some(policy_entries) => {
                    for (entity_name, policy_value) in policy_entries {
                        let policy_path = child_path(&policies_path, entity_name);
                        if !entities.contains_key(entity_name) {
                            self.error(
                                "DADL_INVALID_PERMISSIONS",
                                &policy_path,
                                format!("policy references unknown entity `{entity_name}`"),
                            );
                        }
                        let Some(action_entries) = policy_value.as_mapping() else {
                            self.error(
                                "DADL_INVALID_PERMISSIONS",
                                &policy_path,
                                "entity policy must be a mapping of actions to role lists",
                            );
                            continue;
                        };
                        let mut actions = BTreeMap::new();
                        for (action_name, roles_value) in action_entries {
                            let action_path = child_path(&policy_path, action_name);
                            let action = PermissionAction::from_name(action_name);
                            if action.is_none() {
                                self.error(
                                    "DADL_INVALID_PERMISSIONS",
                                    &action_path,
                                    format!("unknown permission action `{action_name}`"),
                                );
                            }
                            let Some(role_items) = roles_value.as_sequence() else {
                                self.error(
                                    "DADL_INVALID_PERMISSIONS",
                                    &action_path,
                                    "permission action must be a role-name list",
                                );
                                continue;
                            };
                            if role_items.is_empty() {
                                self.error(
                                    "DADL_INVALID_PERMISSIONS",
                                    &action_path,
                                    "permission role list must not be empty",
                                );
                            }
                            let mut roles = Vec::new();
                            let mut seen = BTreeSet::new();
                            let mut duplicate = false;
                            for (index, item) in role_items.iter().enumerate() {
                                let item_path = index_path(&action_path, index);
                                match item {
                                    RawValue::String { value, .. } if !value.trim().is_empty() => {
                                        if !seen.insert(value.clone()) {
                                            duplicate = true;
                                        }
                                        roles.push(value.clone());
                                    }
                                    RawValue::String { .. } => self.error(
                                        "DADL_INVALID_PERMISSIONS",
                                        &item_path,
                                        "role name must not be empty",
                                    ),
                                    _ => self.error(
                                        "DADL_INVALID_PERMISSIONS",
                                        &item_path,
                                        "role name must be a string",
                                    ),
                                }
                            }
                            if duplicate {
                                self.error(
                                    "DADL_INVALID_PERMISSIONS",
                                    &action_path,
                                    "permission role names must be unique",
                                );
                            }
                            if let Some(action) = action {
                                actions.insert(action, roles);
                            }
                        }
                        policies.insert(entity_name.clone(), EntityPolicyModel { actions });
                    }
                }
            },
        }

        Some(PermissionsModel {
            user_entity: user_entity.unwrap_or_default(),
            role_field: role_field.unwrap_or_default(),
            role_name_field: role_name_field.unwrap_or_default(),
            policies,
        })
    }

    fn required_permissions_string(
        &mut self,
        value: Option<&RawValue>,
        path: &str,
        property: &str,
    ) -> Option<String> {
        match value {
            None => {
                self.error(
                    "DADL_INVALID_PERMISSIONS",
                    path,
                    format!("missing required property `{property}`"),
                );
                None
            }
            Some(RawValue::String { value, .. }) if !value.trim().is_empty() => Some(value.clone()),
            Some(RawValue::String { .. }) => {
                self.error(
                    "DADL_INVALID_PERMISSIONS",
                    path,
                    format!("`{property}` must not be empty"),
                );
                None
            }
            Some(_) => {
                self.error(
                    "DADL_INVALID_PERMISSIONS",
                    path,
                    format!("`{property}` must be a string"),
                );
                None
            }
        }
    }

    fn required_workflow_string(
        &mut self,
        value: Option<&RawValue>,
        path: &str,
        property: &str,
    ) -> Option<String> {
        match value {
            None => {
                self.error(
                    "DADL_INVALID_WORKFLOW",
                    path,
                    format!("missing required property `{property}`"),
                );
                None
            }
            Some(RawValue::String { value, .. }) if !value.trim().is_empty() => Some(value.clone()),
            Some(RawValue::String { .. }) => {
                self.error(
                    "DADL_INVALID_WORKFLOW",
                    path,
                    format!("`{property}` must not be empty"),
                );
                None
            }
            Some(_) => {
                self.error(
                    "DADL_INVALID_WORKFLOW",
                    path,
                    format!("`{property}` must be a string"),
                );
                None
            }
        }
    }

    fn validate_workflows(
        &mut self,
        value: Option<&RawValue>,
        entities: &BTreeMap<String, EntityModel>,
        has_permissions: bool,
    ) -> BTreeMap<String, WorkflowModel> {
        let Some(value) = value else {
            return BTreeMap::new();
        };
        let root_path = "workflows";
        let Some(entries) = value.as_mapping() else {
            self.error(
                "DADL_INVALID_WORKFLOW",
                root_path,
                "`workflows` must be a mapping",
            );
            return BTreeMap::new();
        };
        let mut workflows = BTreeMap::new();
        for (entity_name, workflow_value) in entries {
            let workflow_path = child_path(root_path, entity_name);
            let entity = entities.get(entity_name);
            if entity.is_none() {
                self.error(
                    "DADL_INVALID_WORKFLOW",
                    &workflow_path,
                    format!("workflow references unknown entity `{entity_name}`"),
                );
            }
            let Some(workflow_entries) = workflow_value.as_mapping() else {
                self.error(
                    "DADL_INVALID_WORKFLOW",
                    &workflow_path,
                    "workflow must be a mapping",
                );
                continue;
            };
            for (key, _) in workflow_entries {
                if !matches!(key.as_str(), "field" | "initial" | "transitions") {
                    self.error(
                        "DADL_INVALID_WORKFLOW",
                        child_path(&workflow_path, key),
                        format!("unknown workflow property `{key}`"),
                    );
                }
            }

            let field_path = child_path(&workflow_path, "field");
            let field_name =
                self.required_workflow_string(workflow_value.get("field"), &field_path, "field");
            let mut enum_values: Option<Vec<String>> = None;
            if let (Some(name), Some(entity)) = (&field_name, entity) {
                match entity.fields.get(name) {
                    Some(field_model) if field_model.is_computed() => self.error(
                        "DADL_INVALID_WORKFLOW",
                        &field_path,
                        format!("workflow field `{entity_name}.{name}` must not be computed"),
                    ),
                    Some(field_model) if field_model.field_type != FieldType::Enum => self.error(
                        "DADL_INVALID_WORKFLOW",
                        &field_path,
                        format!("workflow field `{entity_name}.{name}` must be an enum field"),
                    ),
                    Some(field_model) => {
                        enum_values = Some(field_model.values.clone().unwrap_or_default());
                    }
                    None => self.error(
                        "DADL_INVALID_WORKFLOW",
                        &field_path,
                        format!("workflow field `{entity_name}.{name}` is not declared"),
                    ),
                }
            }

            let initial_path = child_path(&workflow_path, "initial");
            let initial = self.required_workflow_string(
                workflow_value.get("initial"),
                &initial_path,
                "initial",
            );
            if let (Some(initial), Some(values)) = (&initial, &enum_values) {
                if !values.contains(initial) {
                    self.error(
                        "DADL_INVALID_WORKFLOW",
                        &initial_path,
                        format!("initial state `{initial}` is not one of the enum values"),
                    );
                }
                if let (Some(field_name), Some(entity)) = (&field_name, entity)
                    && let Some(field_model) = entity.fields.get(field_name)
                    && let Some(DefaultValue::String(default)) = &field_model.default
                    && default != initial
                {
                    self.error(
                        "DADL_INVALID_WORKFLOW",
                        &initial_path,
                        format!("initial state `{initial}` must match field default `{default}`"),
                    );
                }
            }

            let transitions_path = child_path(&workflow_path, "transitions");
            let mut transitions = Vec::new();
            let mut seen_pairs = BTreeSet::new();
            match workflow_value.get("transitions") {
                None => self.error(
                    "DADL_INVALID_WORKFLOW",
                    &transitions_path,
                    "missing required property `transitions`",
                ),
                Some(raw_transitions) => match raw_transitions.as_sequence() {
                    None => self.error(
                        "DADL_INVALID_WORKFLOW",
                        &transitions_path,
                        "`transitions` must be a sequence",
                    ),
                    Some(items) => {
                        if items.is_empty() {
                            self.error(
                                "DADL_INVALID_WORKFLOW",
                                &transitions_path,
                                "workflow transitions must not be empty",
                            );
                        }
                        for (index, item) in items.iter().enumerate() {
                            let transition_path = index_path(&transitions_path, index);
                            let Some(transition_entries) = item.as_mapping() else {
                                self.error(
                                    "DADL_INVALID_WORKFLOW",
                                    &transition_path,
                                    "workflow transition must be a mapping",
                                );
                                continue;
                            };
                            for (key, _) in transition_entries {
                                if !matches!(key.as_str(), "from" | "to" | "roles" | "set") {
                                    self.error(
                                        "DADL_INVALID_WORKFLOW",
                                        child_path(&transition_path, key),
                                        format!("unknown transition property `{key}`"),
                                    );
                                }
                            }
                            let from_path = child_path(&transition_path, "from");
                            let to_path = child_path(&transition_path, "to");
                            let from =
                                self.required_workflow_string(item.get("from"), &from_path, "from");
                            let to = self.required_workflow_string(item.get("to"), &to_path, "to");
                            if let (Some(from), Some(to)) = (&from, &to) {
                                if from == to {
                                    self.error(
                                        "DADL_INVALID_WORKFLOW",
                                        &transition_path,
                                        "transition `from` and `to` states must differ",
                                    );
                                }
                                if let Some(values) = &enum_values {
                                    if !values.contains(from) {
                                        self.error(
                                            "DADL_INVALID_WORKFLOW",
                                            &from_path,
                                            format!(
                                                "transition state `{from}` is not one of the enum values"
                                            ),
                                        );
                                    }
                                    if !values.contains(to) {
                                        self.error(
                                            "DADL_INVALID_WORKFLOW",
                                            &to_path,
                                            format!(
                                                "transition state `{to}` is not one of the enum values"
                                            ),
                                        );
                                    }
                                }
                                if !seen_pairs.insert((from.clone(), to.clone())) {
                                    self.error(
                                        "DADL_INVALID_WORKFLOW",
                                        &transition_path,
                                        format!("duplicate workflow transition `{from}` -> `{to}`"),
                                    );
                                }
                            }

                            let roles_path = child_path(&transition_path, "roles");
                            let mut roles = None;
                            if let Some(raw_roles) = item.get("roles") {
                                if !has_permissions {
                                    self.error(
                                        "DADL_INVALID_WORKFLOW",
                                        &roles_path,
                                        "workflow transition roles require a `permissions` section",
                                    );
                                }
                                match raw_roles.as_sequence() {
                                    None => self.error(
                                        "DADL_INVALID_WORKFLOW",
                                        &roles_path,
                                        "`roles` must be a role-name sequence",
                                    ),
                                    Some(role_items) => {
                                        if role_items.is_empty() {
                                            self.error(
                                                "DADL_INVALID_WORKFLOW",
                                                &roles_path,
                                                "transition role list must not be empty",
                                            );
                                        }
                                        let mut parsed_roles = Vec::new();
                                        let mut seen_roles = BTreeSet::new();
                                        let mut duplicate = false;
                                        for (role_index, role_item) in role_items.iter().enumerate()
                                        {
                                            let role_path = index_path(&roles_path, role_index);
                                            match role_item {
                                                RawValue::String { value, .. }
                                                    if !value.trim().is_empty() =>
                                                {
                                                    if !seen_roles.insert(value.clone()) {
                                                        duplicate = true;
                                                    }
                                                    parsed_roles.push(value.clone());
                                                }
                                                RawValue::String { .. } => self.error(
                                                    "DADL_INVALID_WORKFLOW",
                                                    &role_path,
                                                    "transition role must not be empty",
                                                ),
                                                _ => self.error(
                                                    "DADL_INVALID_WORKFLOW",
                                                    &role_path,
                                                    "transition role must be a string",
                                                ),
                                            }
                                        }
                                        if duplicate {
                                            self.error(
                                                "DADL_INVALID_WORKFLOW",
                                                &roles_path,
                                                "transition roles must be unique",
                                            );
                                        }
                                        roles = Some(parsed_roles);
                                    }
                                }
                            }

                            let set_path = child_path(&transition_path, "set");
                            let mut set = BTreeMap::new();
                            if let Some(raw_set) = item.get("set") {
                                match raw_set.as_mapping() {
                                    None => self.error(
                                        "DADL_INVALID_WORKFLOW",
                                        &set_path,
                                        "`set` must be a mapping of field names to literal values",
                                    ),
                                    Some(set_entries) => {
                                        for (target_field, literal) in set_entries {
                                            let target_path = child_path(&set_path, target_field);
                                            let Some(entity) = entity else {
                                                continue;
                                            };
                                            let Some(field_model) = entity.fields.get(target_field)
                                            else {
                                                self.error(
                                                    "DADL_INVALID_WORKFLOW",
                                                    &target_path,
                                                    format!(
                                                        "workflow set target `{entity_name}.{target_field}` is not declared"
                                                    ),
                                                );
                                                continue;
                                            };
                                            if field_model.is_computed() {
                                                self.error(
                                                    "DADL_INVALID_WORKFLOW",
                                                    &target_path,
                                                    format!(
                                                        "workflow set target `{entity_name}.{target_field}` must not be computed"
                                                    ),
                                                );
                                                continue;
                                            }
                                            if field_name.as_deref() == Some(target_field) {
                                                self.error(
                                                    "DADL_INVALID_WORKFLOW",
                                                    &target_path,
                                                    "workflow set must not assign the workflow field",
                                                );
                                                continue;
                                            }
                                            if field_model.field_type == FieldType::Reference {
                                                self.error(
                                                    "DADL_INVALID_WORKFLOW",
                                                    &target_path,
                                                    "workflow set cannot assign reference fields",
                                                );
                                                continue;
                                            }
                                            if let Some(parsed) = self.validate_workflow_literal(
                                                literal,
                                                field_model.field_type,
                                                field_model.values.as_deref().unwrap_or(&[]),
                                                &target_path,
                                            ) {
                                                set.insert(target_field.clone(), parsed);
                                            }
                                        }
                                    }
                                }
                            }

                            transitions.push(WorkflowTransitionModel {
                                from: from.unwrap_or_default(),
                                to: to.unwrap_or_default(),
                                roles,
                                set,
                            });
                        }
                    }
                },
            }

            workflows.insert(
                entity_name.clone(),
                WorkflowModel {
                    field: field_name.unwrap_or_default(),
                    initial: initial.unwrap_or_default(),
                    transitions,
                },
            );
        }
        workflows
    }

    fn validate_workflow_literal(
        &mut self,
        value: &RawValue,
        field_type: FieldType,
        enum_values: &[String],
        path: &str,
    ) -> Option<DefaultValue> {
        let invalid = |analyzer: &mut Self, message: String| {
            analyzer.error("DADL_INVALID_WORKFLOW", path, message);
            None
        };
        match field_type {
            FieldType::String | FieldType::Email | FieldType::Text => match value {
                RawValue::String { value, .. } => Some(DefaultValue::String(value.clone())),
                _ => invalid(self, "set value must be a string".to_string()),
            },
            FieldType::Integer => match value {
                RawValue::Integer(value) => Some(DefaultValue::Integer(*value)),
                _ => invalid(self, "set value must be an integer".to_string()),
            },
            FieldType::Decimal => match value {
                RawValue::Decimal(value) => Some(DefaultValue::Decimal(value.clone())),
                RawValue::Integer(value) => Some(DefaultValue::Decimal(value.to_string())),
                _ => invalid(self, "set value must be a decimal number".to_string()),
            },
            FieldType::Boolean => match value {
                RawValue::Bool(value) => Some(DefaultValue::Boolean(*value)),
                _ => invalid(self, "set value must be a boolean".to_string()),
            },
            FieldType::Date => match value {
                RawValue::String {
                    style: StringStyle::Plain,
                    ..
                } => invalid(
                    self,
                    "set value must be a quoted ISO-8601 date string (YYYY-MM-DD)".to_string(),
                ),
                RawValue::String { value, .. } if is_valid_date(value) => {
                    Some(DefaultValue::Date(value.clone()))
                }
                RawValue::String { .. } => {
                    invalid(self, "set value must be a valid ISO-8601 date".to_string())
                }
                _ => invalid(
                    self,
                    "set value must be a quoted ISO-8601 date string (YYYY-MM-DD)".to_string(),
                ),
            },
            FieldType::Datetime => match value {
                RawValue::String {
                    style: StringStyle::Plain,
                    ..
                } => invalid(
                    self,
                    "set value must be a quoted RFC 3339 timestamp".to_string(),
                ),
                RawValue::String { value, .. } if is_valid_rfc3339(value) => {
                    Some(DefaultValue::DateTime(value.clone()))
                }
                RawValue::String { .. } => invalid(
                    self,
                    "set value must be a valid RFC 3339 timestamp".to_string(),
                ),
                _ => invalid(
                    self,
                    "set value must be a quoted RFC 3339 timestamp".to_string(),
                ),
            },
            FieldType::Enum => match value {
                RawValue::String { value, .. } if enum_values.contains(value) => {
                    Some(DefaultValue::String(value.clone()))
                }
                RawValue::String { value, .. } => invalid(
                    self,
                    format!("set value `{value}` is not one of the enum values"),
                ),
                _ => invalid(
                    self,
                    "set value must be one of the enum string values".to_string(),
                ),
            },
            FieldType::Reference => invalid(
                self,
                "workflow set cannot assign reference fields".to_string(),
            ),
        }
    }

    fn validate_computed_fields(&mut self, model: &ApplicationModel) {
        for (entity_name, entity) in &model.entities {
            let has_computed = entity.fields.values().any(|field| field.computed.is_some());
            if !has_computed {
                continue;
            }
            let mut environment = TypeEnvironment::new();
            let mut visiting = BTreeSet::new();
            visiting.insert(entity_name.clone());
            for (field_name, field_model) in &entity.fields {
                environment.insert(
                    field_name.clone(),
                    field_env_type(field_model, model, &mut visiting),
                );
            }

            let mut compiled_map = BTreeMap::new();
            let mut all_compiled = true;
            for (field_name, field_model) in &entity.fields {
                let Some(expression) = &field_model.computed else {
                    continue;
                };
                let path = format!("entities.{entity_name}.fields.{field_name}.computed");
                match ExpressionEngine::compile(expression, &environment) {
                    Ok(compiled) => {
                        if let Some(expected) = declared_computed_value_type(field_model.field_type)
                            && *compiled.result_type() != expected
                        {
                            self.error(
                                "DADL_INVALID_EXPRESSION",
                                &path,
                                format!(
                                    "expression result type {} does not match declared type {}",
                                    value_type_name(compiled.result_type()),
                                    value_type_name(&expected)
                                ),
                            );
                        }
                        compiled_map.insert(field_name.clone(), compiled);
                    }
                    Err(error) => {
                        all_compiled = false;
                        self.error("DADL_INVALID_EXPRESSION", &path, error.to_string());
                    }
                }
            }

            if all_compiled && !compiled_map.is_empty() {
                match DependencyGraph::build(compiled_map) {
                    Ok(_) => {}
                    Err(DependencyError::Cycle { cycle }) => self.error(
                        "DADL_DEPENDENCY_CYCLE",
                        format!("entities.{entity_name}"),
                        format!("computed dependency cycle: {}", cycle.join(" -> ")),
                    ),
                    Err(error) => self.error(
                        "DADL_INVALID_EXPRESSION",
                        format!("entities.{entity_name}"),
                        error.to_string(),
                    ),
                }
            }
        }
    }
}

fn field_env_type(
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

fn declared_computed_value_type(field_type: FieldType) -> Option<ValueType> {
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

fn value_type_name(value: &ValueType) -> String {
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

fn is_valid_date(value: &str) -> bool {
    parse_date(value).is_some()
}

fn parse_date(value: &str) -> Option<(i32, u32, u32)> {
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

fn is_valid_rfc3339(value: &str) -> bool {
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

fn analyze_root(root: &RawValue) -> (Option<ApplicationModel>, Vec<Diagnostic>) {
    let mut analyzer = Analyzer::new();
    let Some(entries) = root.as_mapping() else {
        analyzer.error("DADL_INVALID_TYPE", "$", "document root must be a mapping");
        return (None, analyzer.diagnostics);
    };

    for (key, _) in entries {
        if !matches!(
            key.as_str(),
            "version" | "application" | "entities" | "permissions" | "workflows"
        ) {
            analyzer.error(
                "DADL_UNKNOWN_PROPERTY",
                key,
                format!("unknown root property `{key}`"),
            );
        }
    }

    let version = match root.get("version") {
        None => {
            analyzer.error(
                "DADL_MISSING_PROPERTY",
                "version",
                "missing required property `version`",
            );
            0
        }
        Some(RawValue::Integer(1)) => 1,
        Some(_) => {
            analyzer.error(
                "DADL_INVALID_VALUE",
                "version",
                "version must be the integer 1",
            );
            0
        }
    };

    let application = analyzer.validate_application(root.get("application"));
    let mut declared_entities = BTreeSet::new();
    if let Some(entities) = root.get("entities")
        && let Some(entity_entries) = entities.as_mapping()
    {
        for (entity_name, _) in entity_entries {
            declared_entities.insert(entity_name.clone());
        }
    }
    let entities = analyzer.validate_entities(root.get("entities"), &declared_entities);
    let permissions = analyzer.validate_permissions(root.get("permissions"), &entities);
    let workflows =
        analyzer.validate_workflows(root.get("workflows"), &entities, permissions.is_some());

    let model = ApplicationModel {
        version,
        application,
        entities,
        permissions,
        workflows,
    };
    analyzer.validate_computed_fields(&model);
    (Some(model), analyzer.diagnostics)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dadl_model::Severity;

    const MINIMAL: &str = r#"
version: 1
application:
  id: demo-app
  name: Demo App
entities:
  user:
    fields:
      name:
        type: string
        required: true
"#;

    fn diagnostics(source: &str) -> Vec<Diagnostic> {
        check_document(source, DocumentFormat::Yaml).diagnostics
    }

    fn has(diagnostics: &[Diagnostic], code: &str, path: &str) -> bool {
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == code && diagnostic.path == path)
    }

    #[test]
    fn validates_minimal_document() {
        let result = check_document(MINIMAL, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        assert_eq!(model.application.id, "demo-app");
        let field = &model.entities["user"].fields["name"];
        assert_eq!(field.id, "field:user.name");
        assert!(field.required);
        assert!(!field.unique);
    }

    #[test]
    fn rejects_invalid_root() {
        let result = check_document("version: 2\nfoo: bar\n", DocumentFormat::Yaml);
        assert!(!result.valid);
        let diagnostics = result.diagnostics;
        assert!(has(&diagnostics, "DADL_INVALID_VALUE", "version"));
        assert!(has(&diagnostics, "DADL_UNKNOWN_PROPERTY", "foo"));
        assert!(has(&diagnostics, "DADL_MISSING_PROPERTY", "application"));
        assert!(has(&diagnostics, "DADL_MISSING_PROPERTY", "entities"));
    }

    #[test]
    fn rejects_invalid_entity_and_field_names() {
        let source = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  _bad:
    fields:
      BadName:
        type: string
"#;
        let diagnostics = diagnostics(source);
        assert!(has(&diagnostics, "DADL_INVALID_NAME", "entities._bad"));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_NAME",
            "entities._bad.fields.BadName"
        ));
    }

    #[test]
    fn accepts_all_mvp_types() {
        let source = r#"
version: 1
application:
  id: types
  name: Types
entities:
  other:
    fields:
      id:
        type: string
  record:
    fields:
      s:
        type: string
      e:
        type: email
      t:
        type: text
      i:
        type: integer
        default: 42
      d:
        type: decimal
        default: 12.50
      b:
        type: boolean
        default: true
      dt:
        type: date
        default: "2026-12-17"
      ts:
        type: datetime
        default: "2026-12-17T12:30:00Z"
      status:
        type: enum
        values: [open, done]
        default: open
      ref:
        type: reference
        target: other
        default: abc
"#;
        let result = check_document(source, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        let fields = &model.entities["record"].fields;
        assert_eq!(fields["i"].default, Some(DefaultValue::Integer(42)));
        assert_eq!(
            fields["d"].default,
            Some(DefaultValue::Decimal("12.5".to_string()))
        );
        assert_eq!(
            fields["dt"].default,
            Some(DefaultValue::Date("2026-12-17".to_string()))
        );
        assert_eq!(
            fields["status"].values,
            Some(vec!["open".into(), "done".into()])
        );
    }

    #[test]
    fn rejects_unknown_field_type_and_property() {
        let source = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  issue:
    fields:
      title:
        type: strings
        weird: true
"#;
        let diagnostics = diagnostics(source);
        assert!(has(
            &diagnostics,
            "DADL_INVALID_FIELD_TYPE",
            "entities.issue.fields.title.type"
        ));
        assert!(has(
            &diagnostics,
            "DADL_UNKNOWN_PROPERTY",
            "entities.issue.fields.title.weird"
        ));
    }

    #[test]
    fn rejects_invalid_enum_and_reference_constraints() {
        let source = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  issue:
    fields:
      status:
        type: enum
        values: []
      owner:
        type: reference
      title:
        type: string
        values: [a]
        target: issue
"#;
        let diagnostics = diagnostics(source);
        assert!(has(
            &diagnostics,
            "DADL_INVALID_CONSTRAINT",
            "entities.issue.fields.status.values"
        ));
        assert!(has(
            &diagnostics,
            "DADL_MISSING_PROPERTY",
            "entities.issue.fields.owner.target"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_CONSTRAINT",
            "entities.issue.fields.title.values"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_CONSTRAINT",
            "entities.issue.fields.title.target"
        ));
    }

    #[test]
    fn rejects_invalid_defaults() {
        let source = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  issue:
    fields:
      status:
        type: enum
        values: [open, done]
        default: closed
      count:
        type: integer
        default: "many"
      due:
        type: date
        default: 2026-12-17
      required:
        type: boolean
        required: "yes"
"#;
        let diagnostics = diagnostics(source);
        assert!(has(
            &diagnostics,
            "DADL_INVALID_DEFAULT",
            "entities.issue.fields.status.default"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_DEFAULT",
            "entities.issue.fields.count.default"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_DEFAULT",
            "entities.issue.fields.due.default"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_TYPE",
            "entities.issue.fields.required.required"
        ));
    }

    #[test]
    fn rejects_unknown_reference_target() {
        let source = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  issue:
    fields:
      assignee:
        type: reference
        target: user
"#;
        let diagnostics = diagnostics(source);
        assert!(has(
            &diagnostics,
            "DADL_UNKNOWN_REFERENCE",
            "entities.issue.fields.assignee.target"
        ));
    }

    #[test]
    fn collects_multiple_semantic_errors_and_sorts() {
        let source = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  a:
    fields:
      ref1:
        type: reference
        target: missing
      ref2:
        type: enum
        values: [x]
        default: y
"#;
        let diagnostics = diagnostics(source);
        assert!(diagnostics.len() >= 2);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "DADL_UNKNOWN_REFERENCE")
        );
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "DADL_INVALID_DEFAULT")
        );
        let mut sorted = diagnostics.clone();
        sorted.sort_by(|left, right| {
            left.path
                .cmp(&right.path)
                .then_with(|| left.code.cmp(&right.code))
                .then_with(|| left.message.cmp(&right.message))
        });
        assert_eq!(diagnostics, sorted);
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.severity == Severity::Error)
        );
    }

    #[test]
    fn equivalent_yaml_and_json_produce_same_model() {
        let yaml = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  issue:
    fields:
      status:
        type: enum
        values: [open, done]
        default: open
"#;
        let json = r#"{
          "version": 1,
          "application": {"id": "demo", "name": "Demo"},
          "entities": {
            "issue": {
              "fields": {
                "status": {
                  "type": "enum",
                  "values": ["open", "done"],
                  "default": "open"
                }
              }
            }
          }
        }"#;
        let yaml_result = check_document(yaml, DocumentFormat::Yaml);
        let json_result = check_document(json, DocumentFormat::Json);
        assert!(yaml_result.valid, "{:?}", yaml_result.diagnostics);
        assert!(json_result.valid, "{:?}", json_result.diagnostics);
        assert_eq!(
            yaml_result.model.unwrap().to_canonical_json(),
            json_result.model.unwrap().to_canonical_json()
        );
    }

    #[test]
    fn rejects_unknown_out_of_scope_properties() {
        let source = r#"
version: 1
application:
  id: demo
  name: Demo
  computed:
    total: "1 + 1"
entities:
  issue:
    fields:
      title:
        type: string
"#;
        let diagnostics = diagnostics(source);
        assert!(has(
            &diagnostics,
            "DADL_UNKNOWN_PROPERTY",
            "application.computed"
        ));
    }

    #[test]
    fn explicit_stable_ids_are_normalized() {
        let source = r#"
version: 1
application:
  id: stable-ids
  name: Stable IDs
entities:
  work_item:
    id: issue-core
    fields:
      summary:
        id: issue_title
        type: string
      status:
        id: issue_status
        type: enum
        values: [open, done]
"#;
        let result = check_document(source, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        let entity = &model.entities["work_item"];
        assert_eq!(entity.id, "entity:issue-core");
        assert_eq!(entity.fields["summary"].id, "field:issue_title");
        assert_eq!(entity.fields["status"].id, "field:issue_status");
    }

    #[test]
    fn omitted_ids_keep_derived_identity() {
        let result = check_document(MINIMAL, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        assert_eq!(model.entities["user"].id, "entity:user");
        assert_eq!(model.entities["user"].fields["name"].id, "field:user.name");
    }

    #[test]
    fn rejects_invalid_explicit_ids() {
        let source = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  issue:
    id: Bad-ID
    fields:
      title:
        id: 123
        type: string
      body:
        id: bad.id
        type: string
"#;
        let diagnostics = diagnostics(source);
        assert!(has(&diagnostics, "DADL_INVALID_ID", "entities.issue.id"));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_TYPE",
            "entities.issue.fields.title.id"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_ID",
            "entities.issue.fields.body.id"
        ));
    }

    #[test]
    fn rejects_duplicate_stable_ids() {
        let source = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  alpha:
    id: shared
    fields:
      title:
        id: shared_field
        type: string
  beta:
    id: shared
    fields:
      title:
        id: shared_field
        type: string
  shared:
    fields:
      title:
        type: string
"#;
        let diagnostics = diagnostics(source);
        assert!(has(&diagnostics, "DADL_DUPLICATE_ID", "entities.beta.id"));
        assert!(has(&diagnostics, "DADL_DUPLICATE_ID", "entities.shared"));
        assert!(has(
            &diagnostics,
            "DADL_DUPLICATE_ID",
            "entities.beta.fields.title.id"
        ));
    }

    #[test]
    fn rename_preserves_explicit_identity() {
        let before = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  issue:
    id: issue-core
    fields:
      title:
        id: issue_title
        type: string
"#;
        let after = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  work_item:
    id: issue-core
    fields:
      summary:
        id: issue_title
        type: string
"#;
        let before = check_document(before, DocumentFormat::Yaml);
        let after = check_document(after, DocumentFormat::Yaml);
        assert!(before.valid, "{:?}", before.diagnostics);
        assert!(after.valid, "{:?}", after.diagnostics);
        let before_model = before.model.unwrap();
        let after_model = after.model.unwrap();
        assert_eq!(
            before_model.entities["issue"].id,
            after_model.entities["work_item"].id
        );
        assert_eq!(
            before_model.entities["issue"].fields["title"].id,
            after_model.entities["work_item"].fields["summary"].id
        );
    }

    #[test]
    fn validates_computed_fields_and_chains() {
        let source = r#"
version: 1
application:
  id: computed-fields
  name: Computed Fields
entities:
  order:
    fields:
      price:
        type: decimal
        required: true
      quantity:
        type: integer
        required: true
      customer:
        type: string
      subtotal:
        id: order_subtotal
        type: decimal
        computed: "price * quantity"
      doubled:
        type: decimal
        computed: "subtotal * 2"
      greeting:
        type: string
        computed: 'concat("Hello, ", customer)'
"#;
        let result = check_document(source, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        let fields = &model.entities["order"].fields;
        assert_eq!(fields["subtotal"].id, "field:order_subtotal");
        assert_eq!(fields["subtotal"].field_type, FieldType::Decimal);
        assert_eq!(
            fields["subtotal"].computed.as_deref(),
            Some("price * quantity")
        );
        assert_eq!(fields["doubled"].computed.as_deref(), Some("subtotal * 2"));
        assert_eq!(
            fields["greeting"].computed.as_deref(),
            Some("concat(\"Hello, \", customer)")
        );
        let json = model.to_canonical_json();
        assert!(json.contains("\"computed\":\"price * quantity\""));
    }

    #[test]
    fn validates_computed_nested_reference_paths() {
        let source = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  user:
    fields:
      name:
        type: string
  issue:
    fields:
      assignee:
        type: reference
        target: user
      assignee_name:
        type: string
        computed: "assignee.name"
"#;
        let result = check_document(source, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        assert_eq!(
            model.entities["issue"].fields["assignee_name"]
                .computed
                .as_deref(),
            Some("assignee.name")
        );
    }

    #[test]
    fn rejects_invalid_computed_field_declarations() {
        let source = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  issue:
    fields:
      price:
        type: decimal
      bad_enum:
        type: enum
        computed: "price * 2"
      bad_ref:
        type: reference
        computed: "price"
      empty_expr:
        type: decimal
        computed: ""
      non_string:
        type: decimal
        computed: 123
      constrained:
        type: decimal
        computed: "price * 2"
        required: true
        unique: true
"#;
        let diagnostics = diagnostics(source);
        assert!(has(
            &diagnostics,
            "DADL_INVALID_COMPUTED_FIELD",
            "entities.issue.fields.bad_enum.type"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_COMPUTED_FIELD",
            "entities.issue.fields.bad_ref.type"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_COMPUTED_FIELD",
            "entities.issue.fields.empty_expr.computed"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_COMPUTED_FIELD",
            "entities.issue.fields.non_string.computed"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_COMPUTED_FIELD",
            "entities.issue.fields.constrained.required"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_COMPUTED_FIELD",
            "entities.issue.fields.constrained.unique"
        ));
    }

    #[test]
    fn rejects_invalid_computed_expressions_and_type_mismatches() {
        let source = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  issue:
    fields:
      price:
        type: decimal
      syntax:
        type: decimal
        computed: "price +"
      unknown:
        type: decimal
        computed: "missing + 1"
      mismatch:
        type: integer
        computed: "price * 2"
"#;
        let diagnostics = diagnostics(source);
        assert!(has(
            &diagnostics,
            "DADL_INVALID_EXPRESSION",
            "entities.issue.fields.syntax.computed"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_EXPRESSION",
            "entities.issue.fields.unknown.computed"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_EXPRESSION",
            "entities.issue.fields.mismatch.computed"
        ));
    }

    #[test]
    fn rejects_computed_dependency_cycles() {
        let mutual = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  issue:
    fields:
      a:
        type: integer
        computed: "b + 1"
      b:
        type: integer
        computed: "a + 1"
"#;
        let mutual_diagnostics = diagnostics(mutual);
        assert!(has(
            &mutual_diagnostics,
            "DADL_DEPENDENCY_CYCLE",
            "entities.issue"
        ));

        let self_reference = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  issue:
    fields:
      x:
        type: integer
        computed: "x + 1"
"#;
        let self_diagnostics = diagnostics(self_reference);
        assert!(has(
            &self_diagnostics,
            "DADL_DEPENDENCY_CYCLE",
            "entities.issue"
        ));
    }

    #[test]
    fn validates_and_normalizes_permissions() {
        let source = r#"
version: 1
application:
  id: permissions-demo
  name: Permissions Demo
entities:
  role:
    fields:
      name:
        type: string
        required: true
  user:
    fields:
      name:
        type: string
        required: true
      role:
        type: reference
        target: role
  issue:
    fields:
      title:
        type: string
        required: true
permissions:
  user_entity: user
  role_field: role
  role_name_field: name
  policies:
    issue:
      read:
        - admin
        - member
      create: [admin, member]
      update: [admin, member]
      delete: [admin]
"#;
        let result = check_document(source, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        let permissions = model.permissions.expect("permissions normalized");
        assert_eq!(permissions.user_entity, "user");
        assert_eq!(permissions.role_field, "role");
        assert_eq!(permissions.role_name_field, "name");
        let issue_policy = &permissions.policies["issue"];
        assert_eq!(
            issue_policy.allowed_roles(PermissionAction::Delete),
            Some(["admin".to_string()].as_slice())
        );
        assert_eq!(
            issue_policy.allowed_roles(PermissionAction::Read),
            Some(["admin".to_string(), "member".to_string()].as_slice())
        );
        assert!(
            issue_policy
                .allowed_roles(PermissionAction::Create)
                .is_some()
        );
    }

    #[test]
    fn rejects_invalid_permissions_references() {
        let bad_user_field = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  role:
    fields:
      name:
        type: string
  user:
    fields:
      name:
        type: string
permissions:
  user_entity: user
  role_field: name
  role_name_field: name
  policies:
    user:
      read: [admin]
"#;
        let field_diagnostics = diagnostics(bad_user_field);
        assert!(has(
            &field_diagnostics,
            "DADL_INVALID_PERMISSIONS",
            "permissions.role_field"
        ));

        let bad_role_name = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  role:
    fields:
      code:
        type: integer
      name:
        type: string
  user:
    fields:
      role:
        type: reference
        target: role
  issue:
    fields:
      title:
        type: string
permissions:
  user_entity: user
  role_field: role
  role_name_field: code
  policies:
    issue:
      read: [admin]
"#;
        let role_diagnostics = diagnostics(bad_role_name);
        assert!(has(
            &role_diagnostics,
            "DADL_INVALID_PERMISSIONS",
            "permissions.role_name_field"
        ));

        let unknown_entity = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  role:
    fields:
      name:
        type: string
  user:
    fields:
      role:
        type: reference
        target: role
permissions:
  user_entity: ghost
  role_field: role
  role_name_field: name
  policies:
    ghost:
      read: [admin]
"#;
        let entity_diagnostics = diagnostics(unknown_entity);
        assert!(has(
            &entity_diagnostics,
            "DADL_INVALID_PERMISSIONS",
            "permissions.user_entity"
        ));
        assert!(has(
            &entity_diagnostics,
            "DADL_INVALID_PERMISSIONS",
            "permissions.policies.ghost"
        ));
    }

    #[test]
    fn rejects_invalid_permission_policy_entries() {
        let source = r#"
version: 1
application:
  id: demo
  name: Demo
entities:
  role:
    fields:
      name:
        type: string
  user:
    fields:
      role:
        type: reference
        target: role
  issue:
    fields:
      title:
        type: string
permissions:
  user_entity: user
  role_field: role
  role_name_field: name
  unknown_key: true
  policies:
    issue:
      read: []
      update: [admin, admin]
      delete: [admin, ""]
      publish: [admin]
"#;
        let diagnostics = diagnostics(source);
        assert!(has(
            &diagnostics,
            "DADL_INVALID_PERMISSIONS",
            "permissions.unknown_key"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_PERMISSIONS",
            "permissions.policies.issue.read"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_PERMISSIONS",
            "permissions.policies.issue.update"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_PERMISSIONS",
            "permissions.policies.issue.delete.1"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_PERMISSIONS",
            "permissions.policies.issue.publish"
        ));
    }

    #[test]
    fn validates_and_normalizes_workflows() {
        let source = r#"
version: 1
application:
  id: workflow-demo
  name: Workflow Demo
entities:
  role:
    fields:
      name:
        type: string
        required: true
  user:
    fields:
      role:
        type: reference
        target: role
  issue:
    fields:
      title:
        type: string
        required: true
      resolution:
        type: string
      status:
        type: enum
        values: [open, in_progress, done]
permissions:
  user_entity: user
  role_field: role
  role_name_field: name
  policies:
    issue:
      read: [admin]
      update: [admin, member]
workflows:
  issue:
    field: status
    initial: open
    transitions:
      - from: open
        to: in_progress
        roles: [admin, member]
      - from: in_progress
        to: done
        roles: [admin, member]
        set:
          resolution: done
      - from: open
        to: done
        roles: [admin]
"#;
        let result = check_document(source, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        let workflow = &model.workflows["issue"];
        assert_eq!(workflow.field, "status");
        assert_eq!(workflow.initial, "open");
        assert_eq!(workflow.transitions.len(), 3);
        assert_eq!(workflow.transitions[0].from, "open");
        assert_eq!(workflow.transitions[0].to, "in_progress");
        assert_eq!(
            workflow.transitions[0].roles,
            Some(vec!["admin".to_string(), "member".to_string()])
        );
        assert_eq!(
            workflow.transitions[1].set.get("resolution"),
            Some(&DefaultValue::String("done".to_string()))
        );
        let json: serde_json::Value =
            serde_json::from_str(&model.to_canonical_json()).expect("canonical model JSON");
        assert_eq!(json["workflows"]["issue"]["initial"], "open");
    }

    #[test]
    fn rejects_invalid_workflow_states() {
        let source = r#"
version: 1
application:
  id: workflow-invalid
  name: Workflow Invalid
entities:
  issue:
    fields:
      title:
        type: string
      status:
        type: enum
        values: [open, done]
        default: done
  other:
    fields:
      status:
        type: enum
        values: [open, done]
      computed_status:
        type: string
        computed: "status"
workflows:
  ghost:
    field: status
    initial: open
    transitions:
      - from: open
        to: done
  issue:
    unknown_key: true
    field: status
    initial: missing
    transitions:
      - from: open
        to: open
      - from: open
        to: done
      - from: open
        to: done
      - from: open
        to: nope
  other:
    field: computed_status
    initial: open
    transitions:
      - from: open
        to: done
"#;
        let diagnostics = diagnostics(source);
        assert!(has(
            &diagnostics,
            "DADL_INVALID_WORKFLOW",
            "workflows.ghost"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_WORKFLOW",
            "workflows.issue.unknown_key"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_WORKFLOW",
            "workflows.issue.initial"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_WORKFLOW",
            "workflows.issue.transitions.0"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_WORKFLOW",
            "workflows.issue.transitions.2"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_WORKFLOW",
            "workflows.issue.transitions.3.to"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_WORKFLOW",
            "workflows.other.field"
        ));
    }

    #[test]
    fn rejects_invalid_workflow_roles_and_set_actions() {
        let no_permissions = r#"
version: 1
application:
  id: workflow-roles
  name: Workflow Roles
entities:
  issue:
    fields:
      status:
        type: enum
        values: [open, done]
workflows:
  issue:
    field: status
    initial: open
    transitions:
      - from: open
        to: done
        roles: [admin]
"#;
        let role_diagnostics = diagnostics(no_permissions);
        assert!(has(
            &role_diagnostics,
            "DADL_INVALID_WORKFLOW",
            "workflows.issue.transitions.0.roles"
        ));

        let bad_set = r#"
version: 1
application:
  id: workflow-set
  name: Workflow Set
entities:
  role:
    fields:
      name:
        type: string
  user:
    fields:
      role:
        type: reference
        target: role
  issue:
    fields:
      status:
        type: enum
        values: [open, done]
      resolution:
        type: string
      closed:
        type: boolean
      computed_note:
        type: string
        computed: "resolution"
      owner:
        type: reference
        target: user
permissions:
  user_entity: user
  role_field: role
  role_name_field: name
  policies:
    issue:
      update: [admin]
workflows:
  issue:
    field: status
    initial: open
    transitions:
      - from: open
        to: done
        roles: []
        set:
          status: done
          missing: x
          computed_note: x
          owner: x
          closed: "yes"
          resolution: 42
"#;
        let set_diagnostics = diagnostics(bad_set);
        assert!(has(
            &set_diagnostics,
            "DADL_INVALID_WORKFLOW",
            "workflows.issue.transitions.0.roles"
        ));
        for field in [
            "status",
            "missing",
            "computed_note",
            "owner",
            "closed",
            "resolution",
        ] {
            let path = format!("workflows.issue.transitions.0.set.{field}");
            assert!(
                has(&set_diagnostics, "DADL_INVALID_WORKFLOW", &path),
                "missing diagnostic at {path}: {set_diagnostics:?}"
            );
        }
    }
}
