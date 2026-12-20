//! Section analyzers owned by standard plugins.

use dadl_analyzer_support::*;
use dadl_dependencies::*;
use dadl_expressions::*;
use dadl_model::*;
use dadl_parser::*;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) trait SectionAnalysis {
    fn validate_entities(
        &mut self,
        entities: Option<&RawValue>,
        declared_entities: &BTreeSet<String>,
    ) -> BTreeMap<String, EntityModel>;
    fn validate_fields(
        &mut self,
        entity_name: &str,
        entity_path: &str,
        fields: Option<&RawValue>,
        declared_entities: &BTreeSet<String>,
    ) -> BTreeMap<String, FieldModel>;
    fn validate_permissions(
        &mut self,
        value: Option<&RawValue>,
        entities: &BTreeMap<String, EntityModel>,
    ) -> Option<PermissionsModel>;
    fn required_permissions_string(
        &mut self,
        value: Option<&RawValue>,
        path: &str,
        property: &str,
    ) -> Option<String>;
    fn required_workflow_string(
        &mut self,
        value: Option<&RawValue>,
        path: &str,
        property: &str,
    ) -> Option<String>;
    fn validate_workflows(
        &mut self,
        value: Option<&RawValue>,
        entities: &BTreeMap<String, EntityModel>,
        has_permissions: bool,
    ) -> BTreeMap<String, WorkflowModel>;
    fn validate_workflow_literal(
        &mut self,
        value: &RawValue,
        field_type: FieldType,
        enum_values: &[String],
        path: &str,
    ) -> Option<DefaultValue>;
    fn validate_views(
        &mut self,
        value: Option<&RawValue>,
        entities: &BTreeMap<String, EntityModel>,
    ) -> Option<ViewsModel>;
    fn validate_view_theme(
        &mut self,
        value: Option<&RawValue>,
        path: &str,
    ) -> Option<ViewThemeModel>;
    fn validate_view_layout(
        &mut self,
        value: Option<&RawValue>,
        path: &str,
        property: &str,
    ) -> Option<ViewLayoutKind>;
    fn validate_view_components(
        &mut self,
        value: Option<&RawValue>,
        entities: &BTreeMap<String, EntityModel>,
        path: &str,
    ) -> BTreeMap<String, ViewComponentModel>;
    fn validate_view_sections(
        &mut self,
        entity_name: &str,
        entity_model: Option<&EntityModel>,
        value: &RawValue,
        path: &str,
        allow_computed: bool,
        components: &BTreeMap<String, ViewComponentModel>,
    ) -> Vec<ViewSectionModel>;
    fn optional_view_string(
        &mut self,
        value: Option<&RawValue>,
        path: &str,
        property: &str,
    ) -> Option<String>;
    fn validate_view_page(
        &mut self,
        page_path: &str,
        page_value: &RawValue,
        entities: &BTreeMap<String, EntityModel>,
        page_names: &BTreeSet<String>,
        page_meta: &BTreeMap<String, (String, String)>,
        components: &BTreeMap<String, ViewComponentModel>,
    ) -> Option<ViewPageModel>;
    fn validate_view_fields(
        &mut self,
        entity_name: &str,
        entity_model: Option<&EntityModel>,
        value: &RawValue,
        path: &str,
        allow_computed: bool,
    ) -> Vec<ViewFieldModel>;
    fn validate_view_filters(
        &mut self,
        entity_name: &str,
        entity_model: Option<&EntityModel>,
        value: &RawValue,
        path: &str,
    ) -> Vec<ViewFilterModel>;
    fn validate_view_actions(
        &mut self,
        entity_name: &str,
        entity_model: Option<&EntityModel>,
        value: &RawValue,
        path: &str,
        page_names: &BTreeSet<String>,
        page_meta: &BTreeMap<String, (String, String)>,
    ) -> Vec<ViewActionModel>;
    fn validate_view_condition(
        &mut self,
        value: &RawValue,
        entity_model: Option<&EntityModel>,
        path: &str,
    ) -> Option<ViewConditionModel>;
    fn validate_view_literal(
        &mut self,
        value: &RawValue,
        field_model: &FieldModel,
        path: &str,
    ) -> Option<ViewConditionValue>;
    fn required_view_string(
        &mut self,
        value: Option<&RawValue>,
        path: &str,
        property: &str,
    ) -> Option<String>;
    fn validate_computed_fields(&mut self, model: &ApplicationModel);
}

impl SectionAnalysis for AnalysisContext {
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
            if !self.claim_entity_id(normalized_id.clone()) {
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
            if !self.claim_field_id(normalized_id.clone()) {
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
                    if !matches!(key.as_str(), "id" | "type" | "computed" | "materialized") {
                        self.error(
                            "DADL_INVALID_COMPUTED_FIELD",
                            child_path(&field_path, key),
                            format!("property `{key}` is not allowed on computed fields"),
                        );
                    }
                }
                let materialized = self.validate_bool_property(
                    field_value.get("materialized"),
                    &child_path(&field_path, "materialized"),
                    "materialized",
                );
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
                model.materialized = materialized;
                models.insert(field_name.clone(), model);
                continue;
            }

            if field_value.get("materialized").is_some() {
                self.error(
                    "DADL_INVALID_CONSTRAINT",
                    child_path(&field_path, "materialized"),
                    "`materialized` is only allowed on computed fields",
                );
            }

            for (key, _) in field_entries {
                if !matches!(
                    key.as_str(),
                    "id" | "type" | "required" | "unique" | "values" | "target" | "default"
                ) {
                    if key == "materialized" {
                        continue;
                    }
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
                                "entity policy must be a mapping of actions to role lists or rule mappings",
                            );
                            continue;
                        };
                        let mut actions = BTreeMap::new();
                        for (action_name, action_value) in action_entries {
                            let action_path = child_path(&policy_path, action_name);
                            let action = PermissionAction::from_name(action_name);
                            if action.is_none() {
                                self.error(
                                    "DADL_INVALID_PERMISSIONS",
                                    &action_path,
                                    format!("unknown permission action `{action_name}`"),
                                );
                            }
                            let (
                                roles_value,
                                roles_path,
                                condition_value,
                                condition_path,
                                fields_value,
                                fields_path,
                            ) = match action_value.as_mapping() {
                                Some(rule_entries) => {
                                    for (key, _) in rule_entries {
                                        if !matches!(key.as_str(), "roles" | "where" | "fields") {
                                            self.error(
                                                    "DADL_INVALID_PERMISSIONS",
                                                    child_path(&action_path, key),
                                                    format!("unknown permission action rule property `{key}`"),
                                                );
                                        }
                                    }
                                    let roles_entry = rule_entries
                                        .iter()
                                        .find(|(key, _)| key == "roles")
                                        .map(|(_, value)| value);
                                    if roles_entry.is_none() {
                                        self.error(
                                            "DADL_INVALID_PERMISSIONS",
                                            child_path(&action_path, "roles"),
                                            "missing required property `roles`",
                                        );
                                    }
                                    let where_entry = rule_entries
                                        .iter()
                                        .find(|(key, _)| key == "where")
                                        .map(|(_, value)| value);
                                    let fields_entry = rule_entries
                                        .iter()
                                        .find(|(key, _)| key == "fields")
                                        .map(|(_, value)| value);
                                    (
                                        roles_entry,
                                        child_path(&action_path, "roles"),
                                        where_entry,
                                        child_path(&action_path, "where"),
                                        fields_entry,
                                        child_path(&action_path, "fields"),
                                    )
                                }
                                None => (
                                    Some(action_value),
                                    action_path.clone(),
                                    None,
                                    child_path(&action_path, "where"),
                                    None,
                                    child_path(&action_path, "fields"),
                                ),
                            };
                            let Some(roles_value) = roles_value else {
                                continue;
                            };
                            let role_items = match roles_value.as_sequence() {
                                Some(items) => items,
                                None => {
                                    self.error(
                                        "DADL_INVALID_PERMISSIONS",
                                        &roles_path,
                                        "permission action roles must be a role-name list",
                                    );
                                    continue;
                                }
                            };
                            if role_items.is_empty() {
                                self.error(
                                    "DADL_INVALID_PERMISSIONS",
                                    &roles_path,
                                    "permission role list must not be empty",
                                );
                            }
                            let mut roles = Vec::new();
                            let mut seen = BTreeSet::new();
                            let mut duplicate = false;
                            for (index, item) in role_items.iter().enumerate() {
                                let item_path = index_path(&roles_path, index);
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
                                    &roles_path,
                                    "permission role names must be unique",
                                );
                            }

                            let condition = match condition_value {
                                None => None,
                                Some(RawValue::String { value, .. })
                                    if !value.trim().is_empty() =>
                                {
                                    if action == Some(PermissionAction::Create) {
                                        self.error(
                                            "DADL_INVALID_PERMISSIONS",
                                            &condition_path,
                                            "`where` is not supported on create actions",
                                        );
                                    }
                                    if let Some(environment) =
                                        policy_environment_from_entities(entities, entity_name)
                                    {
                                        match ExpressionEngine::compile(value, &environment) {
                                            Ok(compiled) => {
                                                if *compiled.result_type() != ValueType::Boolean {
                                                    self.error(
                                                        "DADL_INVALID_PERMISSIONS",
                                                        &condition_path,
                                                        format!(
                                                            "permission condition must evaluate to boolean, got {}",
                                                            value_type_name(compiled.result_type())
                                                        ),
                                                    );
                                                }
                                            }
                                            Err(error) => self.error(
                                                "DADL_INVALID_PERMISSIONS",
                                                &condition_path,
                                                format!("invalid permission condition: {error}"),
                                            ),
                                        }
                                    }
                                    Some(value.clone())
                                }
                                Some(RawValue::String { .. }) => {
                                    self.error(
                                        "DADL_INVALID_PERMISSIONS",
                                        &condition_path,
                                        "`where` must be a non-empty expression string",
                                    );
                                    None
                                }
                                Some(_) => {
                                    self.error(
                                        "DADL_INVALID_PERMISSIONS",
                                        &condition_path,
                                        "`where` must be an expression string",
                                    );
                                    None
                                }
                            };

                            let fields = match fields_value {
                                None => None,
                                Some(raw_fields) => match raw_fields.as_sequence() {
                                    None => {
                                        self.error(
                                            "DADL_INVALID_PERMISSIONS",
                                            &fields_path,
                                            "`fields` must be a sequence of field names",
                                        );
                                        None
                                    }
                                    Some(items) => {
                                        if items.is_empty() {
                                            self.error(
                                                "DADL_INVALID_PERMISSIONS",
                                                &fields_path,
                                                "`fields` must not be empty",
                                            );
                                        }
                                        let mut parsed = Vec::new();
                                        let mut seen_fields = BTreeSet::new();
                                        let mut duplicate_field = false;
                                        for (index, item) in items.iter().enumerate() {
                                            let item_path = index_path(&fields_path, index);
                                            match item {
                                                RawValue::String { value, .. }
                                                    if !value.is_empty() =>
                                                {
                                                    if !seen_fields.insert(value.clone()) {
                                                        duplicate_field = true;
                                                    }
                                                    if let Some(entity) = entities.get(entity_name)
                                                    {
                                                        match entity.fields.get(value) {
                                                            None => self.error(
                                                                "DADL_INVALID_PERMISSIONS",
                                                                &item_path,
                                                                format!("permission field `{value}` is not declared on `{entity_name}`"),
                                                            ),
                                                            Some(field_model)
                                                                if field_model.is_computed()
                                                                    && matches!(
                                                                        action,
                                                                        Some(PermissionAction::Create | PermissionAction::Update)
                                                                    ) =>
                                                            {
                                                                self.error(
                                                                    "DADL_INVALID_PERMISSIONS",
                                                                    &item_path,
                                                                    format!("computed field `{value}` cannot be written"),
                                                                );
                                                            }
                                                            Some(_) => {}
                                                        }
                                                    }
                                                    parsed.push(value.clone());
                                                }
                                                RawValue::String { .. } => self.error(
                                                    "DADL_INVALID_PERMISSIONS",
                                                    &item_path,
                                                    "permission field name must not be empty",
                                                ),
                                                _ => self.error(
                                                    "DADL_INVALID_PERMISSIONS",
                                                    &item_path,
                                                    "permission field name must be a string",
                                                ),
                                            }
                                        }
                                        if duplicate_field {
                                            self.error(
                                                "DADL_INVALID_PERMISSIONS",
                                                &fields_path,
                                                "permission field names must be unique",
                                            );
                                        }
                                        Some(parsed)
                                    }
                                },
                            };

                            if let Some(action) = action {
                                actions.insert(
                                    action,
                                    ActionPolicyModel {
                                        roles,
                                        condition,
                                        fields,
                                    },
                                );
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
                                if !matches!(
                                    key.as_str(),
                                    "from" | "to" | "guard" | "roles" | "set"
                                ) {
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

                            let guard_path = child_path(&transition_path, "guard");
                            let guard = match item.get("guard") {
                                None => None,
                                Some(RawValue::String { value, .. })
                                    if !value.trim().is_empty() =>
                                {
                                    if let Some(environment) =
                                        policy_environment_from_entities(entities, entity_name)
                                    {
                                        match ExpressionEngine::compile(value, &environment) {
                                            Ok(compiled) => {
                                                if *compiled.result_type() != ValueType::Boolean {
                                                    self.error(
                                                        "DADL_INVALID_WORKFLOW",
                                                        &guard_path,
                                                        format!(
                                                            "workflow guard must evaluate to boolean, got {}",
                                                            value_type_name(compiled.result_type())
                                                        ),
                                                    );
                                                }
                                            }
                                            Err(error) => self.error(
                                                "DADL_INVALID_WORKFLOW",
                                                &guard_path,
                                                format!("invalid workflow guard: {error}"),
                                            ),
                                        }
                                    }
                                    Some(value.clone())
                                }
                                Some(RawValue::String { .. }) => {
                                    self.error(
                                        "DADL_INVALID_WORKFLOW",
                                        &guard_path,
                                        "`guard` must be a non-empty expression string",
                                    );
                                    None
                                }
                                Some(_) => {
                                    self.error(
                                        "DADL_INVALID_WORKFLOW",
                                        &guard_path,
                                        "`guard` must be an expression string",
                                    );
                                    None
                                }
                            };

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
                            let mut set_expressions = BTreeMap::new();
                            if let Some(raw_set) = item.get("set") {
                                match raw_set.as_mapping() {
                                    None => self.error(
                                        "DADL_INVALID_WORKFLOW",
                                        &set_path,
                                        "`set` must be a mapping of field names to literal or expression values",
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
                                            if let Some(expression_entries) =
                                                literal.as_mapping()
                                            {
                                                let mut expression = None;
                                                for (key, raw_expression) in expression_entries {
                                                    if key != "expression" {
                                                        self.error(
                                                            "DADL_INVALID_WORKFLOW",
                                                            child_path(&target_path, key),
                                                            format!(
                                                                "unknown workflow set expression property `{key}`"
                                                            ),
                                                        );
                                                        continue;
                                                    }
                                                    match raw_expression.as_str() {
                                                        Some(text) if !text.trim().is_empty() => {
                                                            expression = Some(text.to_string())
                                                        }
                                                        Some(_) => self.error(
                                                            "DADL_INVALID_WORKFLOW",
                                                            child_path(&target_path, "expression"),
                                                            "workflow set `expression` must not be empty",
                                                        ),
                                                        None => self.error(
                                                            "DADL_INVALID_WORKFLOW",
                                                            child_path(&target_path, "expression"),
                                                            "workflow set `expression` must be a string",
                                                        ),
                                                    }
                                                }
                                                if let Some(expression) = expression {
                                                    if let Some(environment) =
                                                        policy_environment_from_entities(
                                                            entities,
                                                            entity_name,
                                                        )
                                                    {
                                                        match ExpressionEngine::compile(
                                                            &expression,
                                                            &environment,
                                                        ) {
                                                            Ok(compiled) => {
                                                                let result_type =
                                                                    compiled.result_type();
                                                                let compatible = match field_model
                                                                    .field_type
                                                                {
                                                                    FieldType::String
                                                                    | FieldType::Email
                                                                    | FieldType::Text
                                                                    | FieldType::Enum => {
                                                                        *result_type
                                                                            == ValueType::String
                                                                    }
                                                                    FieldType::Integer => {
                                                                        *result_type
                                                                            == ValueType::Integer
                                                                    }
                                                                    FieldType::Decimal => {
                                                                        matches!(
                                                                            result_type,
                                                                            ValueType::Decimal
                                                                                | ValueType::Integer
                                                                        )
                                                                    }
                                                                    FieldType::Boolean => {
                                                                        *result_type
                                                                            == ValueType::Boolean
                                                                    }
                                                                    FieldType::Date => {
                                                                        *result_type
                                                                            == ValueType::Date
                                                                    }
                                                                    FieldType::Datetime => {
                                                                        *result_type
                                                                            == ValueType::DateTime
                                                                    }
                                                                    FieldType::Reference => {
                                                                        false
                                                                    }
                                                                };
                                                                if !compatible {
                                                                    self.error(
                                                                        "DADL_INVALID_WORKFLOW",
                                                                        &target_path,
                                                                        format!(
                                                                            "workflow set expression result type {} is incompatible with field `{entity_name}.{target_field}`",
                                                                            value_type_name(
                                                                                result_type
                                                                            )
                                                                        ),
                                                                    );
                                                                }
                                                            }
                                                            Err(error) => self.error(
                                                                "DADL_INVALID_WORKFLOW",
                                                                &target_path,
                                                                format!(
                                                                    "invalid workflow set expression: {error}"
                                                                ),
                                                            ),
                                                        }
                                                    }
                                                    set_expressions.insert(
                                                        target_field.clone(),
                                                        expression,
                                                    );
                                                }
                                            } else if let Some(parsed) = self.validate_workflow_literal(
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
                                guard,
                                roles,
                                set,
                                set_expressions,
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

    fn validate_views(
        &mut self,
        value: Option<&RawValue>,
        entities: &BTreeMap<String, EntityModel>,
    ) -> Option<ViewsModel> {
        let value = value?;
        let root_path = "views";
        let Some(entries) = value.as_mapping() else {
            self.error("DADL_INVALID_VIEW", root_path, "`views` must be a mapping");
            return None;
        };
        for (key, _) in entries {
            if !matches!(
                key.as_str(),
                "default" | "navigation" | "pages" | "theme" | "components"
            ) {
                self.error(
                    "DADL_INVALID_VIEW",
                    child_path(root_path, key),
                    format!("unknown views property `{key}`"),
                );
            }
        }
        let theme_path = child_path(root_path, "theme");
        let theme = self.validate_view_theme(value.get("theme"), &theme_path);
        let components_path = child_path(root_path, "components");
        let components =
            self.validate_view_components(value.get("components"), entities, &components_path);
        let default_path = child_path(root_path, "default");
        let default_view =
            self.optional_view_string(value.get("default"), &default_path, "default");

        let pages_path = child_path(root_path, "pages");
        let mut page_names = BTreeSet::new();
        let mut page_meta: BTreeMap<String, (String, String)> = BTreeMap::new();
        let mut pages = BTreeMap::new();
        let raw_pages = match value.get("pages") {
            None => {
                self.error(
                    "DADL_INVALID_VIEW",
                    &pages_path,
                    "missing required property `pages`",
                );
                None
            }
            Some(raw_pages) => match raw_pages.as_mapping() {
                None => {
                    self.error(
                        "DADL_INVALID_VIEW",
                        &pages_path,
                        "`pages` must be a mapping",
                    );
                    None
                }
                Some(raw_pages) => {
                    if raw_pages.is_empty() {
                        self.error(
                            "DADL_INVALID_VIEW",
                            &pages_path,
                            "views must declare at least one page",
                        );
                    }
                    for (page_name, page_value) in raw_pages {
                        let page_path = child_path(&pages_path, page_name);
                        if !matches_name(page_name, false) {
                            self.error(
                                "DADL_INVALID_VIEW",
                                &page_path,
                                format!(
                                    "view page name `{page_name}` must match ^[a-z][a-z0-9_]*$"
                                ),
                            );
                        }
                        page_names.insert(page_name.clone());
                        if let Some(page_entries) = page_value.as_mapping() {
                            let kind = page_entries
                                .iter()
                                .find(|(key, _)| key == "type")
                                .and_then(|(_, value)| value.as_str());
                            let entity = page_entries
                                .iter()
                                .find(|(key, _)| key == "entity")
                                .and_then(|(_, value)| value.as_str());
                            if let (Some(kind), Some(entity)) = (kind, entity) {
                                page_meta.insert(
                                    page_name.clone(),
                                    (kind.to_string(), entity.to_string()),
                                );
                            }
                        }
                    }
                    Some(raw_pages)
                }
            },
        };

        let navigation_path = child_path(root_path, "navigation");
        let mut navigation = Vec::new();
        match value.get("navigation") {
            None => self.error(
                "DADL_INVALID_VIEW",
                &navigation_path,
                "missing required property `navigation`",
            ),
            Some(raw_navigation) => match raw_navigation.as_sequence() {
                None => self.error(
                    "DADL_INVALID_VIEW",
                    &navigation_path,
                    "`navigation` must be a sequence",
                ),
                Some(items) => {
                    if items.is_empty() {
                        self.error(
                            "DADL_INVALID_VIEW",
                            &navigation_path,
                            "navigation must declare at least one item",
                        );
                    }
                    for (index, item) in items.iter().enumerate() {
                        let item_path = index_path(&navigation_path, index);
                        let Some(item_entries) = item.as_mapping() else {
                            self.error(
                                "DADL_INVALID_VIEW",
                                &item_path,
                                "navigation item must be a mapping",
                            );
                            continue;
                        };
                        for (key, _) in item_entries {
                            if !matches!(key.as_str(), "label" | "view") {
                                self.error(
                                    "DADL_INVALID_VIEW",
                                    child_path(&item_path, key),
                                    format!("unknown navigation property `{key}`"),
                                );
                            }
                        }
                        let label_path = child_path(&item_path, "label");
                        let label = self.optional_view_string(
                            item_entries
                                .iter()
                                .find(|(key, _)| key == "label")
                                .map(|(_, value)| value),
                            &label_path,
                            "label",
                        );
                        if label.is_none() && !item_entries.iter().any(|(key, _)| key == "label") {
                            self.error(
                                "DADL_INVALID_VIEW",
                                &label_path,
                                "missing required property `label`",
                            );
                        }
                        let view_path = child_path(&item_path, "view");
                        let view = self.optional_view_string(
                            item_entries
                                .iter()
                                .find(|(key, _)| key == "view")
                                .map(|(_, value)| value),
                            &view_path,
                            "view",
                        );
                        if view.is_none() && !item_entries.iter().any(|(key, _)| key == "view") {
                            self.error(
                                "DADL_INVALID_VIEW",
                                &view_path,
                                "missing required property `view`",
                            );
                        }
                        if let Some(view) = &view
                            && !page_names.contains(view)
                        {
                            self.error(
                                "DADL_INVALID_VIEW",
                                &view_path,
                                format!("navigation item references unknown page `{view}`"),
                            );
                        }
                        navigation.push(NavigationItemModel {
                            label: label.unwrap_or_default(),
                            view: view.unwrap_or_default(),
                        });
                    }
                }
            },
        }
        if let Some(default_view) = &default_view
            && !page_names.contains(default_view)
        {
            self.error(
                "DADL_INVALID_VIEW",
                &default_path,
                format!("default view `{default_view}` is not a declared page"),
            );
        }

        if let Some(raw_pages) = raw_pages {
            for (page_name, page_value) in raw_pages {
                let page_path = child_path(&pages_path, page_name);
                let Some(page_model) = self.validate_view_page(
                    &page_path,
                    page_value,
                    entities,
                    &page_names,
                    &page_meta,
                    &components,
                ) else {
                    continue;
                };
                pages.insert(page_name.clone(), page_model);
            }
        }

        Some(ViewsModel {
            default_view: default_view.unwrap_or_default(),
            navigation,
            pages,
            theme,
            components,
        })
    }

    fn validate_view_theme(
        &mut self,
        value: Option<&RawValue>,
        path: &str,
    ) -> Option<ViewThemeModel> {
        let value = value?;
        let Some(entries) = value.as_mapping() else {
            self.error("DADL_INVALID_VIEW", path, "`theme` must be a mapping");
            return None;
        };
        for (key, _) in entries {
            if !matches!(key.as_str(), "mode" | "tokens") {
                self.error(
                    "DADL_INVALID_VIEW",
                    child_path(path, key),
                    format!("unknown theme property `{key}`"),
                );
            }
        }
        let mode_path = child_path(path, "mode");
        let mode = match entries
            .iter()
            .find(|(key, _)| key == "mode")
            .map(|(_, value)| value)
        {
            None => None,
            Some(RawValue::String { value, .. }) => {
                let parsed = ViewThemeMode::from_name(value);
                if parsed.is_none() {
                    self.error(
                        "DADL_INVALID_VIEW",
                        &mode_path,
                        format!("unknown theme mode `{value}`; expected light, dark, or system"),
                    );
                }
                parsed
            }
            Some(_) => {
                self.error("DADL_INVALID_VIEW", &mode_path, "`mode` must be a string");
                None
            }
        };
        let tokens_path = child_path(path, "tokens");
        let mut tokens = BTreeMap::new();
        if let Some(raw_tokens) = entries
            .iter()
            .find(|(key, _)| key == "tokens")
            .map(|(_, value)| value)
        {
            match raw_tokens.as_mapping() {
                None => self.error(
                    "DADL_INVALID_VIEW",
                    &tokens_path,
                    "`tokens` must be a mapping",
                ),
                Some(token_entries) => {
                    for (token, raw_value) in token_entries {
                        let token_path = child_path(&tokens_path, token);
                        if !matches_name(token, true) {
                            self.error(
                                "DADL_INVALID_VIEW",
                                &token_path,
                                format!("theme token `{token}` must match ^[a-z][a-z0-9-]*$"),
                            );
                        }
                        match raw_value {
                            RawValue::String { value, .. } if !value.trim().is_empty() => {
                                tokens.insert(token.clone(), value.clone());
                            }
                            _ => self.error(
                                "DADL_INVALID_VIEW",
                                &token_path,
                                "theme token value must be a non-empty string",
                            ),
                        }
                    }
                }
            }
        }
        Some(ViewThemeModel { mode, tokens })
    }

    fn validate_view_layout(
        &mut self,
        value: Option<&RawValue>,
        path: &str,
        property: &str,
    ) -> Option<ViewLayoutKind> {
        let value = value?;
        match value {
            RawValue::String { value, .. } => {
                let parsed = ViewLayoutKind::from_name(value);
                if parsed.is_none() {
                    self.error(
                        "DADL_INVALID_VIEW",
                        path,
                        format!("unknown {property} `{value}`; expected stack, grid, or columns"),
                    );
                }
                parsed
            }
            _ => {
                self.error(
                    "DADL_INVALID_VIEW",
                    path,
                    format!("`{property}` must be a string"),
                );
                None
            }
        }
    }

    fn validate_view_components(
        &mut self,
        value: Option<&RawValue>,
        entities: &BTreeMap<String, EntityModel>,
        path: &str,
    ) -> BTreeMap<String, ViewComponentModel> {
        let Some(value) = value else {
            return BTreeMap::new();
        };
        let Some(entries) = value.as_mapping() else {
            self.error("DADL_INVALID_VIEW", path, "`components` must be a mapping");
            return BTreeMap::new();
        };
        let mut components = BTreeMap::new();
        for (name, raw_component) in entries {
            let component_path = child_path(path, name);
            if !matches_name(name, false) {
                self.error(
                    "DADL_INVALID_VIEW",
                    &component_path,
                    format!("component name `{name}` must match ^[a-z][a-z0-9_]*$"),
                );
            }
            let Some(component_entries) = raw_component.as_mapping() else {
                self.error(
                    "DADL_INVALID_VIEW",
                    &component_path,
                    "component must be a mapping",
                );
                continue;
            };
            for (key, _) in component_entries {
                if !matches!(
                    key.as_str(),
                    "entity" | "title" | "description" | "layout" | "fields"
                ) {
                    self.error(
                        "DADL_INVALID_VIEW",
                        child_path(&component_path, key),
                        format!("unknown component property `{key}`"),
                    );
                }
            }
            let entity_path = child_path(&component_path, "entity");
            let entity_name = match component_entries
                .iter()
                .find(|(key, _)| key == "entity")
                .map(|(_, value)| value)
            {
                None => {
                    self.error(
                        "DADL_INVALID_VIEW",
                        &entity_path,
                        "missing required property `entity`",
                    );
                    continue;
                }
                Some(RawValue::String { value, .. }) => {
                    if !entities.contains_key(value) {
                        self.error(
                            "DADL_INVALID_VIEW",
                            &entity_path,
                            format!("component references unknown entity `{value}`"),
                        );
                    }
                    value.clone()
                }
                Some(_) => {
                    self.error(
                        "DADL_INVALID_VIEW",
                        &entity_path,
                        "`entity` must be a string",
                    );
                    continue;
                }
            };
            let entity_model = entities.get(&entity_name);
            let title_path = child_path(&component_path, "title");
            let title = match component_entries
                .iter()
                .find(|(key, _)| key == "title")
                .map(|(_, value)| value)
            {
                None => None,
                Some(value) => self.optional_view_string(Some(value), &title_path, "title"),
            };
            let description_path = child_path(&component_path, "description");
            let description = match component_entries
                .iter()
                .find(|(key, _)| key == "description")
                .map(|(_, value)| value)
            {
                None => None,
                Some(value) => {
                    self.optional_view_string(Some(value), &description_path, "description")
                }
            };
            let layout = self.validate_view_layout(
                component_entries
                    .iter()
                    .find(|(key, _)| key == "layout")
                    .map(|(_, value)| value),
                &child_path(&component_path, "layout"),
                "layout",
            );
            let fields_path = child_path(&component_path, "fields");
            let fields = match component_entries
                .iter()
                .find(|(key, _)| key == "fields")
                .map(|(_, value)| value)
            {
                None => {
                    self.error(
                        "DADL_INVALID_VIEW",
                        &fields_path,
                        "missing required property `fields`",
                    );
                    Vec::new()
                }
                Some(value) => {
                    self.validate_view_fields(&entity_name, entity_model, value, &fields_path, true)
                }
            };
            components.insert(
                name.clone(),
                ViewComponentModel {
                    entity: entity_name,
                    title,
                    description,
                    layout,
                    fields,
                },
            );
        }
        components
    }

    fn validate_view_sections(
        &mut self,
        entity_name: &str,
        entity_model: Option<&EntityModel>,
        value: &RawValue,
        path: &str,
        allow_computed: bool,
        components: &BTreeMap<String, ViewComponentModel>,
    ) -> Vec<ViewSectionModel> {
        let Some(items) = value.as_sequence() else {
            self.error("DADL_INVALID_VIEW", path, "`sections` must be a sequence");
            return Vec::new();
        };
        if items.is_empty() {
            self.error("DADL_INVALID_VIEW", path, "`sections` must not be empty");
        }
        let mut models = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let section_path = index_path(path, index);
            let Some(entries) = item.as_mapping() else {
                self.error(
                    "DADL_INVALID_VIEW",
                    &section_path,
                    "section must be a mapping",
                );
                continue;
            };
            for (key, _) in entries {
                if !matches!(
                    key.as_str(),
                    "title" | "description" | "layout" | "fields" | "components" | "sections"
                ) {
                    self.error(
                        "DADL_INVALID_VIEW",
                        child_path(&section_path, key),
                        format!("unknown section property `{key}`"),
                    );
                }
            }
            let title_path = child_path(&section_path, "title");
            let title = match entries
                .iter()
                .find(|(key, _)| key == "title")
                .map(|(_, value)| value)
            {
                None => None,
                Some(value) => self.optional_view_string(Some(value), &title_path, "title"),
            };
            let description_path = child_path(&section_path, "description");
            let description = match entries
                .iter()
                .find(|(key, _)| key == "description")
                .map(|(_, value)| value)
            {
                None => None,
                Some(value) => {
                    self.optional_view_string(Some(value), &description_path, "description")
                }
            };
            let layout = self.validate_view_layout(
                entries
                    .iter()
                    .find(|(key, _)| key == "layout")
                    .map(|(_, value)| value),
                &child_path(&section_path, "layout"),
                "layout",
            );
            let fields_path = child_path(&section_path, "fields");
            let fields = match entries
                .iter()
                .find(|(key, _)| key == "fields")
                .map(|(_, value)| value)
            {
                None => Vec::new(),
                Some(value) => self.validate_view_fields(
                    entity_name,
                    entity_model,
                    value,
                    &fields_path,
                    allow_computed,
                ),
            };
            let components_path = child_path(&section_path, "components");
            let mut component_names = Vec::new();
            if let Some(raw_components) = entries
                .iter()
                .find(|(key, _)| key == "components")
                .map(|(_, value)| value)
            {
                match raw_components.as_sequence() {
                    None => self.error(
                        "DADL_INVALID_VIEW",
                        &components_path,
                        "`components` must be a sequence",
                    ),
                    Some(items) => {
                        for (item_index, raw_name) in items.iter().enumerate() {
                            let item_path = index_path(&components_path, item_index);
                            match raw_name {
                                RawValue::String { value, .. } => {
                                    if let Some(component) = components.get(value) {
                                        if component.entity != entity_name {
                                            self.error(
                                                "DADL_INVALID_VIEW",
                                                &item_path,
                                                format!(
                                                    "component `{value}` is for entity `{}` but section is for `{entity_name}`",
                                                    component.entity
                                                ),
                                            );
                                        }
                                    } else {
                                        self.error(
                                            "DADL_INVALID_VIEW",
                                            &item_path,
                                            format!("unknown component `{value}`"),
                                        );
                                    }
                                    component_names.push(value.clone());
                                }
                                _ => self.error(
                                    "DADL_INVALID_VIEW",
                                    &item_path,
                                    "component reference must be a string",
                                ),
                            }
                        }
                    }
                }
            }
            let sections_path = child_path(&section_path, "sections");
            let sections = match entries
                .iter()
                .find(|(key, _)| key == "sections")
                .map(|(_, value)| value)
            {
                None => Vec::new(),
                Some(value) => self.validate_view_sections(
                    entity_name,
                    entity_model,
                    value,
                    &sections_path,
                    allow_computed,
                    components,
                ),
            };
            if fields.is_empty() && component_names.is_empty() && sections.is_empty() {
                self.error(
                    "DADL_INVALID_VIEW",
                    &section_path,
                    "section must declare fields, components, or sections",
                );
            }
            models.push(ViewSectionModel {
                title,
                description,
                layout,
                fields,
                components: component_names,
                sections,
            });
        }
        models
    }

    fn optional_view_string(
        &mut self,
        value: Option<&RawValue>,
        path: &str,
        property: &str,
    ) -> Option<String> {
        let value = value?;
        match value {
            RawValue::String { value, .. } if !value.trim().is_empty() => Some(value.clone()),
            RawValue::String { .. } => {
                self.error(
                    "DADL_INVALID_VIEW",
                    path,
                    format!("`{property}` must not be empty"),
                );
                None
            }
            _ => {
                self.error(
                    "DADL_INVALID_VIEW",
                    path,
                    format!("`{property}` must be a string"),
                );
                None
            }
        }
    }

    fn validate_view_page(
        &mut self,
        page_path: &str,
        page_value: &RawValue,
        entities: &BTreeMap<String, EntityModel>,
        page_names: &BTreeSet<String>,
        page_meta: &BTreeMap<String, (String, String)>,
        components: &BTreeMap<String, ViewComponentModel>,
    ) -> Option<ViewPageModel> {
        let page_entries = match page_value.as_mapping() {
            Some(entries) => entries,
            None => {
                self.error(
                    "DADL_INVALID_VIEW",
                    page_path,
                    "view page must be a mapping",
                );
                return None;
            }
        };
        let type_path = child_path(page_path, "type");
        let page_type = match page_entries
            .iter()
            .find(|(key, _)| key == "type")
            .map(|(_, value)| value)
        {
            None => {
                self.error(
                    "DADL_INVALID_VIEW",
                    &type_path,
                    "missing required property `type`",
                );
                return None;
            }
            Some(RawValue::String { value, .. }) => value.clone(),
            Some(_) => {
                self.error("DADL_INVALID_VIEW", &type_path, "`type` must be a string");
                return None;
            }
        };
        let allowed: &[&str] = match page_type.as_str() {
            "table" => &["type", "entity", "title", "columns", "filters", "actions"],
            "form" => &[
                "type",
                "entity",
                "title",
                "fields",
                "submit_label",
                "cancel_view",
                "sections",
            ],
            "card" => &["type", "entity", "title", "fields", "actions", "sections"],
            other => {
                self.error(
                    "DADL_INVALID_VIEW",
                    &type_path,
                    format!("unknown view page type `{other}`"),
                );
                return None;
            }
        };
        for (key, _) in page_entries {
            if !allowed.contains(&key.as_str()) {
                self.error(
                    "DADL_INVALID_VIEW",
                    child_path(page_path, key),
                    format!("unknown view property `{key}`"),
                );
            }
        }
        let entity_path = child_path(page_path, "entity");
        let entity_name = match page_entries
            .iter()
            .find(|(key, _)| key == "entity")
            .map(|(_, value)| value)
        {
            None => {
                self.error(
                    "DADL_INVALID_VIEW",
                    &entity_path,
                    "missing required property `entity`",
                );
                String::new()
            }
            Some(RawValue::String { value, .. }) => {
                if !entities.contains_key(value) {
                    self.error(
                        "DADL_INVALID_VIEW",
                        &entity_path,
                        format!("view references unknown entity `{value}`"),
                    );
                }
                value.clone()
            }
            Some(_) => {
                self.error(
                    "DADL_INVALID_VIEW",
                    &entity_path,
                    "`entity` must be a string",
                );
                String::new()
            }
        };
        let title_path = child_path(page_path, "title");
        let title = match page_entries
            .iter()
            .find(|(key, _)| key == "title")
            .map(|(_, value)| value)
        {
            None => {
                self.error(
                    "DADL_INVALID_VIEW",
                    &title_path,
                    "missing required property `title`",
                );
                String::new()
            }
            Some(value) => self
                .optional_view_string(Some(value), &title_path, "title")
                .unwrap_or_default(),
        };
        let entity_model = entities.get(&entity_name);

        let page = match page_type.as_str() {
            "table" => {
                let columns_path = child_path(page_path, "columns");
                let columns = match page_entries
                    .iter()
                    .find(|(key, _)| key == "columns")
                    .map(|(_, value)| value)
                {
                    None => {
                        self.error(
                            "DADL_INVALID_VIEW",
                            &columns_path,
                            "missing required property `columns`",
                        );
                        Vec::new()
                    }
                    Some(value) => self.validate_view_fields(
                        &entity_name,
                        entity_model,
                        value,
                        &columns_path,
                        true,
                    ),
                };
                let filters_path = child_path(page_path, "filters");
                let filters = match page_entries
                    .iter()
                    .find(|(key, _)| key == "filters")
                    .map(|(_, value)| value)
                {
                    None => Vec::new(),
                    Some(value) => {
                        self.validate_view_filters(&entity_name, entity_model, value, &filters_path)
                    }
                };
                let actions_path = child_path(page_path, "actions");
                let actions = match page_entries
                    .iter()
                    .find(|(key, _)| key == "actions")
                    .map(|(_, value)| value)
                {
                    None => Vec::new(),
                    Some(value) => self.validate_view_actions(
                        &entity_name,
                        entity_model,
                        value,
                        &actions_path,
                        page_names,
                        page_meta,
                    ),
                };
                ViewPageModel::Table(TableViewModel {
                    entity: entity_name,
                    title,
                    columns,
                    filters,
                    actions,
                })
            }
            "form" => {
                let fields_path = child_path(page_path, "fields");
                let fields = match page_entries
                    .iter()
                    .find(|(key, _)| key == "fields")
                    .map(|(_, value)| value)
                {
                    None => {
                        self.error(
                            "DADL_INVALID_VIEW",
                            &fields_path,
                            "missing required property `fields`",
                        );
                        Vec::new()
                    }
                    Some(value) => self.validate_view_fields(
                        &entity_name,
                        entity_model,
                        value,
                        &fields_path,
                        false,
                    ),
                };
                let submit_label = match page_entries
                    .iter()
                    .find(|(key, _)| key == "submit_label")
                    .map(|(_, value)| value)
                {
                    None => None,
                    Some(value) => self.optional_view_string(
                        Some(value),
                        &child_path(page_path, "submit_label"),
                        "submit_label",
                    ),
                };
                let cancel_view = match page_entries
                    .iter()
                    .find(|(key, _)| key == "cancel_view")
                    .map(|(_, value)| value)
                {
                    None => None,
                    Some(value) => {
                        let cancel_path = child_path(page_path, "cancel_view");
                        let cancel =
                            self.optional_view_string(Some(value), &cancel_path, "cancel_view");
                        if let Some(cancel) = &cancel
                            && !page_names.contains(cancel)
                        {
                            self.error(
                                "DADL_INVALID_VIEW",
                                &cancel_path,
                                format!("cancel_view references unknown page `{cancel}`"),
                            );
                        }
                        cancel
                    }
                };
                let sections = match page_entries
                    .iter()
                    .find(|(key, _)| key == "sections")
                    .map(|(_, value)| value)
                {
                    None => Vec::new(),
                    Some(value) => self.validate_view_sections(
                        &entity_name,
                        entity_model,
                        value,
                        &child_path(page_path, "sections"),
                        false,
                        components,
                    ),
                };
                ViewPageModel::Form(FormViewModel {
                    entity: entity_name,
                    title,
                    fields,
                    submit_label,
                    cancel_view,
                    sections,
                })
            }
            "card" => {
                let fields_path = child_path(page_path, "fields");
                let fields = match page_entries
                    .iter()
                    .find(|(key, _)| key == "fields")
                    .map(|(_, value)| value)
                {
                    None => {
                        self.error(
                            "DADL_INVALID_VIEW",
                            &fields_path,
                            "missing required property `fields`",
                        );
                        Vec::new()
                    }
                    Some(value) => self.validate_view_fields(
                        &entity_name,
                        entity_model,
                        value,
                        &fields_path,
                        true,
                    ),
                };
                let actions_path = child_path(page_path, "actions");
                let actions = match page_entries
                    .iter()
                    .find(|(key, _)| key == "actions")
                    .map(|(_, value)| value)
                {
                    None => Vec::new(),
                    Some(value) => self.validate_view_actions(
                        &entity_name,
                        entity_model,
                        value,
                        &actions_path,
                        page_names,
                        page_meta,
                    ),
                };
                let sections = match page_entries
                    .iter()
                    .find(|(key, _)| key == "sections")
                    .map(|(_, value)| value)
                {
                    None => Vec::new(),
                    Some(value) => self.validate_view_sections(
                        &entity_name,
                        entity_model,
                        value,
                        &child_path(page_path, "sections"),
                        true,
                        components,
                    ),
                };
                ViewPageModel::Card(CardViewModel {
                    entity: entity_name,
                    title,
                    fields,
                    actions,
                    sections,
                })
            }
            _ => return None,
        };
        Some(page)
    }

    fn validate_view_fields(
        &mut self,
        entity_name: &str,
        entity_model: Option<&EntityModel>,
        value: &RawValue,
        path: &str,
        allow_computed: bool,
    ) -> Vec<ViewFieldModel> {
        let Some(items) = value.as_sequence() else {
            self.error("DADL_INVALID_VIEW", path, "view fields must be a sequence");
            return Vec::new();
        };
        if items.is_empty() {
            self.error("DADL_INVALID_VIEW", path, "view fields must not be empty");
        }
        let mut models = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let item_path = index_path(path, index);
            let Some(entries) = item.as_mapping() else {
                self.error(
                    "DADL_INVALID_VIEW",
                    &item_path,
                    "view field entry must be a mapping",
                );
                continue;
            };
            for (key, _) in entries {
                if !matches!(key.as_str(), "field" | "label" | "visible_when") {
                    self.error(
                        "DADL_INVALID_VIEW",
                        child_path(&item_path, key),
                        format!("unknown view field property `{key}`"),
                    );
                }
            }
            let field_path = child_path(&item_path, "field");
            let field_name = self.required_view_string(
                entries
                    .iter()
                    .find(|(key, _)| key == "field")
                    .map(|(_, value)| value),
                &field_path,
                "field",
            );
            if let (Some(name), Some(entity)) = (&field_name, entity_model) {
                match entity.fields.get(name) {
                    None => self.error(
                        "DADL_INVALID_VIEW",
                        &field_path,
                        format!("view references unknown field `{entity_name}.{name}`"),
                    ),
                    Some(field_model) if field_model.is_computed() && !allow_computed => {
                        self.error(
                            "DADL_INVALID_VIEW",
                            &field_path,
                            format!(
                                "field `{entity_name}.{name}` is computed and cannot be used here"
                            ),
                        );
                    }
                    Some(_) => {}
                }
            }
            let label = match entries
                .iter()
                .find(|(key, _)| key == "label")
                .map(|(_, value)| value)
            {
                None => None,
                Some(value) => self.optional_view_string(
                    Some(value),
                    &child_path(&item_path, "label"),
                    "label",
                ),
            };
            let visible_when = match entries
                .iter()
                .find(|(key, _)| key == "visible_when")
                .map(|(_, value)| value)
            {
                None => None,
                Some(value) => self.validate_view_condition(
                    value,
                    entity_model,
                    &child_path(&item_path, "visible_when"),
                ),
            };
            models.push(ViewFieldModel {
                field: field_name.unwrap_or_default(),
                label,
                visible_when,
            });
        }
        models
    }

    fn validate_view_filters(
        &mut self,
        entity_name: &str,
        entity_model: Option<&EntityModel>,
        value: &RawValue,
        path: &str,
    ) -> Vec<ViewFilterModel> {
        let Some(items) = value.as_sequence() else {
            self.error("DADL_INVALID_VIEW", path, "filters must be a sequence");
            return Vec::new();
        };
        let mut models = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let item_path = index_path(path, index);
            let Some(entries) = item.as_mapping() else {
                self.error(
                    "DADL_INVALID_VIEW",
                    &item_path,
                    "filter entry must be a mapping",
                );
                continue;
            };
            for (key, _) in entries {
                if !matches!(key.as_str(), "field" | "label" | "operators") {
                    self.error(
                        "DADL_INVALID_VIEW",
                        child_path(&item_path, key),
                        format!("unknown filter property `{key}`"),
                    );
                }
            }
            let field_path = child_path(&item_path, "field");
            let field_name = self.required_view_string(
                entries
                    .iter()
                    .find(|(key, _)| key == "field")
                    .map(|(_, value)| value),
                &field_path,
                "field",
            );
            if let (Some(name), Some(entity)) = (&field_name, entity_model) {
                match entity.fields.get(name) {
                    None => self.error(
                        "DADL_INVALID_VIEW",
                        &field_path,
                        format!("filter references unknown field `{entity_name}.{name}`"),
                    ),
                    Some(field_model) if field_model.is_computed() => self.error(
                        "DADL_INVALID_VIEW",
                        &field_path,
                        format!("filter field `{entity_name}.{name}` must not be computed"),
                    ),
                    Some(_) => {}
                }
            }
            let label = match entries
                .iter()
                .find(|(key, _)| key == "label")
                .map(|(_, value)| value)
            {
                None => None,
                Some(value) => self.optional_view_string(
                    Some(value),
                    &child_path(&item_path, "label"),
                    "label",
                ),
            };
            let operators_path = child_path(&item_path, "operators");
            let operators = match entries
                .iter()
                .find(|(key, _)| key == "operators")
                .map(|(_, value)| value)
            {
                None => vec![ViewFilterOperator::Eq, ViewFilterOperator::Ne],
                Some(raw_operators) => {
                    let mut parsed = Vec::new();
                    match raw_operators.as_sequence() {
                        None => self.error(
                            "DADL_INVALID_VIEW",
                            &operators_path,
                            "`operators` must be a sequence",
                        ),
                        Some(items) => {
                            if items.is_empty() {
                                self.error(
                                    "DADL_INVALID_VIEW",
                                    &operators_path,
                                    "`operators` must not be empty",
                                );
                            }
                            let mut seen = BTreeSet::new();
                            let mut duplicate = false;
                            for (op_index, raw_op) in items.iter().enumerate() {
                                let op_path = index_path(&operators_path, op_index);
                                match raw_op {
                                    RawValue::String { value, .. } => {
                                        match ViewFilterOperator::from_name(value) {
                                            Some(op) => {
                                                if !seen.insert(op) {
                                                    duplicate = true;
                                                }
                                                parsed.push(op);
                                            }
                                            None => self.error(
                                                "DADL_INVALID_VIEW",
                                                &op_path,
                                                format!("unknown filter operator `{value}`"),
                                            ),
                                        }
                                    }
                                    _ => self.error(
                                        "DADL_INVALID_VIEW",
                                        &op_path,
                                        "filter operator must be a string",
                                    ),
                                }
                            }
                            if duplicate {
                                self.error(
                                    "DADL_INVALID_VIEW",
                                    &operators_path,
                                    "filter operators must be unique",
                                );
                            }
                        }
                    }
                    parsed
                }
            };
            models.push(ViewFilterModel {
                field: field_name.unwrap_or_default(),
                label,
                operators,
            });
        }
        models
    }

    #[allow(clippy::too_many_arguments)]
    fn validate_view_actions(
        &mut self,
        entity_name: &str,
        entity_model: Option<&EntityModel>,
        value: &RawValue,
        path: &str,
        page_names: &BTreeSet<String>,
        page_meta: &BTreeMap<String, (String, String)>,
    ) -> Vec<ViewActionModel> {
        let Some(items) = value.as_sequence() else {
            self.error("DADL_INVALID_VIEW", path, "actions must be a sequence");
            return Vec::new();
        };
        let mut models = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let item_path = index_path(path, index);
            let Some(entries) = item.as_mapping() else {
                self.error(
                    "DADL_INVALID_VIEW",
                    &item_path,
                    "action entry must be a mapping",
                );
                continue;
            };
            for (key, _) in entries {
                if !matches!(key.as_str(), "kind" | "label" | "view" | "visible_when") {
                    self.error(
                        "DADL_INVALID_VIEW",
                        child_path(&item_path, key),
                        format!("unknown action property `{key}`"),
                    );
                }
            }
            let kind_path = child_path(&item_path, "kind");
            let kind = match entries
                .iter()
                .find(|(key, _)| key == "kind")
                .map(|(_, value)| value)
            {
                None => {
                    self.error(
                        "DADL_INVALID_VIEW",
                        &kind_path,
                        "missing required property `kind`",
                    );
                    None
                }
                Some(RawValue::String { value, .. }) => {
                    let kind = ViewActionKind::from_name(value);
                    if kind.is_none() {
                        self.error(
                            "DADL_INVALID_VIEW",
                            &kind_path,
                            format!("unknown action kind `{value}`"),
                        );
                    }
                    kind
                }
                Some(_) => {
                    self.error("DADL_INVALID_VIEW", &kind_path, "`kind` must be a string");
                    None
                }
            };
            let label = match entries
                .iter()
                .find(|(key, _)| key == "label")
                .map(|(_, value)| value)
            {
                None => None,
                Some(value) => self.optional_view_string(
                    Some(value),
                    &child_path(&item_path, "label"),
                    "label",
                ),
            };
            let view_path = child_path(&item_path, "view");
            let view = match entries
                .iter()
                .find(|(key, _)| key == "view")
                .map(|(_, value)| value)
            {
                None => None,
                Some(value) => self.optional_view_string(Some(value), &view_path, "view"),
            };
            if let Some(kind) = kind {
                match kind {
                    ViewActionKind::Create | ViewActionKind::Edit => {
                        let expected = "form";
                        match &view {
                            None => self.error(
                                "DADL_INVALID_VIEW",
                                &view_path,
                                "create/edit action requires a target form view",
                            ),
                            Some(target) => match page_meta.get(target) {
                                None => self.error(
                                    "DADL_INVALID_VIEW",
                                    &view_path,
                                    format!("action references unknown view `{target}`"),
                                ),
                                Some((target_type, target_entity)) => {
                                    if target_type != expected {
                                        self.error(
                                            "DADL_INVALID_VIEW",
                                            &view_path,
                                            format!(
                                                "create/edit action target `{target}` must be a form view"
                                            ),
                                        );
                                    }
                                    if target_entity != entity_name {
                                        self.error(
                                            "DADL_INVALID_VIEW",
                                            &view_path,
                                            format!(
                                                "action target view `{target}` must target entity `{entity_name}`"
                                            ),
                                        );
                                    }
                                }
                            },
                        }
                    }
                    ViewActionKind::View => match &view {
                        None => self.error(
                            "DADL_INVALID_VIEW",
                            &view_path,
                            "view action requires a target card view",
                        ),
                        Some(target) => match page_meta.get(target) {
                            None => self.error(
                                "DADL_INVALID_VIEW",
                                &view_path,
                                format!("action references unknown view `{target}`"),
                            ),
                            Some((target_type, target_entity)) => {
                                if target_type != "card" {
                                    self.error(
                                        "DADL_INVALID_VIEW",
                                        &view_path,
                                        format!(
                                            "view action target `{target}` must be a card view"
                                        ),
                                    );
                                }
                                if target_entity != entity_name {
                                    self.error(
                                        "DADL_INVALID_VIEW",
                                        &view_path,
                                        format!(
                                            "action target view `{target}` must target entity `{entity_name}`"
                                        ),
                                    );
                                }
                            }
                        },
                    },
                    ViewActionKind::Delete => {
                        if view.is_some() {
                            self.error(
                                "DADL_INVALID_VIEW",
                                &view_path,
                                "delete action must not declare a view target",
                            );
                        }
                    }
                    ViewActionKind::Back => {
                        if let Some(target) = &view
                            && !page_names.contains(target)
                        {
                            self.error(
                                "DADL_INVALID_VIEW",
                                &view_path,
                                format!("back action references unknown view `{target}`"),
                            );
                        }
                    }
                }
            }
            let visible_when = match entries
                .iter()
                .find(|(key, _)| key == "visible_when")
                .map(|(_, value)| value)
            {
                None => None,
                Some(value) => self.validate_view_condition(
                    value,
                    entity_model,
                    &child_path(&item_path, "visible_when"),
                ),
            };
            models.push(ViewActionModel {
                kind: kind.unwrap_or(ViewActionKind::Back),
                label,
                view,
                visible_when,
            });
        }
        models
    }

    fn validate_view_condition(
        &mut self,
        value: &RawValue,
        entity_model: Option<&EntityModel>,
        path: &str,
    ) -> Option<ViewConditionModel> {
        let Some(entries) = value.as_mapping() else {
            self.error(
                "DADL_INVALID_VIEW",
                path,
                "`visible_when` must be a mapping",
            );
            return None;
        };
        for (key, _) in entries {
            if !matches!(key.as_str(), "field" | "op" | "value") {
                self.error(
                    "DADL_INVALID_VIEW",
                    child_path(path, key),
                    format!("unknown condition property `{key}`"),
                );
            }
        }
        let field_path = child_path(path, "field");
        let field_name = self.required_view_string(
            entries
                .iter()
                .find(|(key, _)| key == "field")
                .map(|(_, value)| value),
            &field_path,
            "field",
        );
        let field_model = match (&field_name, entity_model) {
            (Some(name), Some(entity)) => match entity.fields.get(name) {
                Some(model) => Some(model),
                None => {
                    self.error(
                        "DADL_INVALID_VIEW",
                        &field_path,
                        format!("condition references unknown field `{name}`"),
                    );
                    None
                }
            },
            _ => None,
        };
        let op_path = child_path(path, "op");
        let op = match entries
            .iter()
            .find(|(key, _)| key == "op")
            .map(|(_, value)| value)
        {
            None => {
                self.error(
                    "DADL_INVALID_VIEW",
                    &op_path,
                    "missing required property `op`",
                );
                None
            }
            Some(RawValue::String { value, .. }) => {
                let op = ViewConditionOp::from_name(value);
                if op.is_none() {
                    self.error(
                        "DADL_INVALID_VIEW",
                        &op_path,
                        format!("unknown condition operator `{value}`"),
                    );
                }
                op
            }
            Some(_) => {
                self.error("DADL_INVALID_VIEW", &op_path, "`op` must be a string");
                None
            }
        };
        let value_path = child_path(path, "value");
        let raw_value = entries
            .iter()
            .find(|(key, _)| key == "value")
            .map(|(_, value)| value);
        let mut normalized_value = None;
        if let Some(op) = op {
            match op {
                ViewConditionOp::IsNull => match raw_value {
                    None => {}
                    Some(RawValue::Bool(value)) => {
                        normalized_value = Some(ViewConditionValue::Boolean(*value));
                    }
                    Some(_) => self.error(
                        "DADL_INVALID_VIEW",
                        &value_path,
                        "isnull condition value must be a boolean",
                    ),
                },
                ViewConditionOp::In => match raw_value {
                    None => self.error(
                        "DADL_INVALID_VIEW",
                        &value_path,
                        "`in` condition requires a value list",
                    ),
                    Some(RawValue::Sequence(items)) => {
                        if items.is_empty() {
                            self.error(
                                "DADL_INVALID_VIEW",
                                &value_path,
                                "`in` condition value list must not be empty",
                            );
                        }
                        let mut parsed = Vec::new();
                        for (item_index, item) in items.iter().enumerate() {
                            let item_path = index_path(&value_path, item_index);
                            if let Some(field_model) = field_model
                                && let Some(value) =
                                    self.validate_view_literal(item, field_model, &item_path)
                            {
                                parsed.push(value);
                            }
                        }
                        normalized_value = Some(ViewConditionValue::List(parsed));
                    }
                    Some(_) => self.error(
                        "DADL_INVALID_VIEW",
                        &value_path,
                        "`in` condition value must be a list",
                    ),
                },
                _ => match raw_value {
                    None => self.error(
                        "DADL_INVALID_VIEW",
                        &value_path,
                        "condition requires a value",
                    ),
                    Some(raw_value) => {
                        if let Some(field_model) = field_model {
                            normalized_value =
                                self.validate_view_literal(raw_value, field_model, &value_path);
                        }
                    }
                },
            }
        }
        Some(ViewConditionModel {
            field: field_name.unwrap_or_default(),
            op: op.unwrap_or(ViewConditionOp::Eq),
            value: normalized_value,
        })
    }

    fn validate_view_literal(
        &mut self,
        value: &RawValue,
        field_model: &FieldModel,
        path: &str,
    ) -> Option<ViewConditionValue> {
        let invalid = |analyzer: &mut Self, message: String| {
            analyzer.error("DADL_INVALID_VIEW", path, message);
            None
        };
        match field_model.field_type {
            FieldType::String | FieldType::Email | FieldType::Text => match value {
                RawValue::String { value, .. } => Some(ViewConditionValue::String(value.clone())),
                _ => invalid(self, "condition value must be a string".to_string()),
            },
            FieldType::Integer => match value {
                RawValue::Integer(value) => Some(ViewConditionValue::Integer(*value)),
                _ => invalid(self, "condition value must be an integer".to_string()),
            },
            FieldType::Decimal => match value {
                RawValue::Decimal(value) => Some(ViewConditionValue::String(value.clone())),
                RawValue::Integer(value) => Some(ViewConditionValue::String(value.to_string())),
                _ => invalid(self, "condition value must be a decimal number".to_string()),
            },
            FieldType::Boolean => match value {
                RawValue::Bool(value) => Some(ViewConditionValue::Boolean(*value)),
                _ => invalid(self, "condition value must be a boolean".to_string()),
            },
            FieldType::Date => match value {
                RawValue::String { value, .. } if is_valid_date(value) => {
                    Some(ViewConditionValue::String(value.clone()))
                }
                _ => invalid(
                    self,
                    "condition value must be a valid ISO-8601 date".to_string(),
                ),
            },
            FieldType::Datetime => match value {
                RawValue::String { value, .. } if is_valid_rfc3339(value) => {
                    Some(ViewConditionValue::String(value.clone()))
                }
                _ => invalid(
                    self,
                    "condition value must be a valid RFC 3339 timestamp".to_string(),
                ),
            },
            FieldType::Enum => match value {
                RawValue::String { value, .. }
                    if field_model
                        .values
                        .as_ref()
                        .is_some_and(|values| values.contains(value)) =>
                {
                    Some(ViewConditionValue::String(value.clone()))
                }
                RawValue::String { value, .. } => invalid(
                    self,
                    format!("condition value `{value}` is not one of the enum values"),
                ),
                _ => invalid(
                    self,
                    "condition value must be an enum string value".to_string(),
                ),
            },
            FieldType::Reference => match value {
                RawValue::String { value, .. } if !value.is_empty() => {
                    Some(ViewConditionValue::String(value.clone()))
                }
                _ => invalid(
                    self,
                    "condition value must be a reference UUID string".to_string(),
                ),
            },
        }
    }

    fn required_view_string(
        &mut self,
        value: Option<&RawValue>,
        path: &str,
        property: &str,
    ) -> Option<String> {
        match value {
            None => {
                self.error(
                    "DADL_INVALID_VIEW",
                    path,
                    format!("missing required property `{property}`"),
                );
                None
            }
            Some(value) => self.optional_view_string(Some(value), path, property),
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
