//! Semantic analyzer and normalizer for DADL documents.

use dadl_analyzer_support::*;
use dadl_expressions::TypeEnvironment;
use dadl_kernel::{PluginRegistry, ResolvedPlugins, SectionContribution};
use dadl_model::{ApplicationModel, Diagnostic, sort_diagnostics};
use dadl_parser::{DocumentFormat, RawValue, parse_document};
use std::collections::{BTreeMap, BTreeSet};

/// Result of validating and normalizing a DADL document.
#[derive(Debug)]
pub struct CheckResult {
    pub valid: bool,
    pub model: Option<ApplicationModel>,
    pub diagnostics: Vec<Diagnostic>,
    pub plugins: Vec<String>,
    pub plugin_lock: Option<String>,
}

/// Parse, validate, and normalize a DADL document against the standard plugin registry.
pub fn check_document(source: &str, format: DocumentFormat) -> CheckResult {
    check_document_with_registry(source, format, &dadl_standard_plugins::standard_registry())
}

/// Parse, validate, and normalize a DADL document against an explicit plugin registry.
pub fn check_document_with_registry(
    source: &str,
    format: DocumentFormat,
    registry: &PluginRegistry,
) -> CheckResult {
    let root = match parse_document(source, format) {
        Ok(root) => root,
        Err(mut diagnostics) => {
            sort_diagnostics(&mut diagnostics);
            return CheckResult {
                valid: false,
                model: None,
                diagnostics,
                plugins: Vec::new(),
                plugin_lock: None,
            };
        }
    };

    let (model, mut diagnostics, resolved) = analyze_root(&root, registry);
    sort_diagnostics(&mut diagnostics);
    let valid = diagnostics.is_empty();
    CheckResult {
        valid,
        model: valid.then_some(model.expect("model exists when document is valid")),
        diagnostics,
        plugins: resolved.ids(),
        plugin_lock: (!resolved.plugins.is_empty()).then(|| resolved.lock_hash.clone()),
    }
}

fn analyze_root(
    root: &RawValue,
    registry: &PluginRegistry,
) -> (Option<ApplicationModel>, Vec<Diagnostic>, ResolvedPlugins) {
    let mut analyzer = AnalysisContext::new();
    let resolution = registry.resolve_raw(root);
    analyzer.diagnostics.extend(resolution.diagnostics);
    let resolved = resolution.resolved;
    let Some(entries) = root.as_mapping() else {
        analyzer.error("DADL_INVALID_TYPE", "$", "document root must be a mapping");
        return (None, analyzer.diagnostics, resolved);
    };

    let declared_sections: Vec<String> = entries.iter().map(|(key, _)| key.clone()).collect();
    for (key, _) in entries {
        if matches!(key.as_str(), "version" | "application" | "plugins")
            || resolved.provides_section(key)
        {
            continue;
        }
        let suggestions = registry.suggestions_for_section(key);
        if suggestions.is_empty() {
            analyzer.error(
                "DADL_UNKNOWN_PROPERTY",
                key,
                format!("unknown root property `{key}`"),
            );
        } else {
            let suggestion_text = suggestions
                .iter()
                .map(|id| format!("`{id}`"))
                .collect::<Vec<_>>()
                .join(" or ");
            analyzer.error(
                "DADL_MISSING_CAPABILITY",
                key,
                format!(
                    "root section `{key}` requires an enabled plugin: enable {suggestion_text}"
                ),
            );
        }
    }
    for section in &declared_sections {
        if !resolved.provides_section(section) {
            continue;
        }
        for plugin_id in resolved.section_providers(section) {
            if let Some(plugin) = registry.plugin(&plugin_id) {
                plugin.validate_section(section, root, &mut analyzer.diagnostics);
            }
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
    let mut model = ApplicationModel {
        version,
        application,
        entities: BTreeMap::new(),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    };
    for section in ["entities", "permissions", "workflows", "views"] {
        if root.get(section).is_none() || !resolved.provides_section(section) {
            continue;
        }
        for plugin_id in resolved.section_providers(section) {
            let Some(plugin) = registry.plugin(&plugin_id) else {
                continue;
            };
            if let Some(contribution) =
                plugin.compile_section(section, root, &model, &mut analyzer.diagnostics)
            {
                match contribution {
                    SectionContribution::Entities(entities) => model.entities = entities,
                    SectionContribution::Permissions(permissions) => {
                        model.permissions = permissions
                    }
                    SectionContribution::Workflows(workflows) => model.workflows = workflows,
                    SectionContribution::Views(views) => model.views = views,
                }
                break;
            }
        }
    }
    let resolved_ids: Vec<String> = resolved
        .plugins
        .iter()
        .map(|plugin| plugin.id.clone())
        .collect();
    model.plugins = resolved_ids.clone();
    model.plugin_lock = (!resolved.plugins.is_empty()).then(|| resolved.lock_hash.clone());
    for plugin_id in resolved_ids {
        if let Some(plugin) = registry.plugin(&plugin_id) {
            plugin.validate_model(&model, &mut analyzer.diagnostics);
        }
    }
    (Some(model), analyzer.diagnostics, resolved)
}

/// Build the expression type environment for one entity, including nested reference
/// object types with a cycle guard.
pub fn entity_type_environment(
    model: &ApplicationModel,
    entity_name: &str,
) -> Option<TypeEnvironment> {
    let entity = model.entities.get(entity_name)?;
    let mut environment = TypeEnvironment::new();
    let mut visiting = BTreeSet::new();
    visiting.insert(entity_name.to_string());
    for (field_name, field_model) in &entity.fields {
        environment.insert(
            field_name.clone(),
            field_env_type(field_model, model, &mut visiting),
        );
    }
    Some(environment)
}

/// Build the type environment for permission `where` expressions: stored entity
/// fields (references expose `id` plus target stored fields), `actor {id, role}`, and
/// `record_id`.
pub fn policy_type_environment(
    model: &ApplicationModel,
    entity_name: &str,
) -> Option<TypeEnvironment> {
    policy_environment_from_entities(&model.entities, entity_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dadl_model::{
        DefaultValue, FieldType, PermissionAction, Severity, ViewActionKind, ViewConditionOp,
        ViewConditionValue, ViewFilterOperator, ViewPageModel,
    };

    fn check_standard(source: &str, format: DocumentFormat) -> CheckResult {
        let has_plugins = source
            .lines()
            .any(|line| line.trim_start().starts_with("plugins:"));
        if has_plugins {
            return super::check_document(source, format);
        }
        let patched = match format {
            DocumentFormat::Yaml => source.replacen(
                "version: 1",
                "version: 1\nplugins:\n  - \"@dadl/preset-app\"",
                1,
            ),
            DocumentFormat::Json => source.replacen(
                "\"version\": 1,",
                "\"version\": 1,\n          \"plugins\": [\"@dadl/preset-app\"],",
                1,
            ),
        };
        super::check_document(&patched, format)
    }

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
        check_standard(source, DocumentFormat::Yaml).diagnostics
    }

    fn has(diagnostics: &[Diagnostic], code: &str, path: &str) -> bool {
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == code && diagnostic.path == path)
    }

    #[test]
    fn validates_minimal_document() {
        let result = check_standard(MINIMAL, DocumentFormat::Yaml);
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
        let result = check_standard("version: 2\nfoo: bar\n", DocumentFormat::Yaml);
        assert!(!result.valid);
        let diagnostics = result.diagnostics;
        assert!(has(&diagnostics, "DADL_INVALID_VALUE", "version"));
        assert!(has(&diagnostics, "DADL_UNKNOWN_PROPERTY", "foo"));
        assert!(has(&diagnostics, "DADL_MISSING_PROPERTY", "application"));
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
        let result = check_standard(source, DocumentFormat::Yaml);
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
        let yaml_result = check_standard(yaml, DocumentFormat::Yaml);
        let json_result = check_standard(json, DocumentFormat::Json);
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
        let result = check_standard(source, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        let entity = &model.entities["work_item"];
        assert_eq!(entity.id, "entity:issue-core");
        assert_eq!(entity.fields["summary"].id, "field:issue_title");
        assert_eq!(entity.fields["status"].id, "field:issue_status");
    }

    #[test]
    fn omitted_ids_keep_derived_identity() {
        let result = check_standard(MINIMAL, DocumentFormat::Yaml);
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
        let before = check_standard(before, DocumentFormat::Yaml);
        let after = check_standard(after, DocumentFormat::Yaml);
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
        materialized: true
      doubled:
        type: decimal
        computed: "subtotal * 2"
      greeting:
        type: string
        computed: 'concat("Hello, ", customer)'
"#;
        let result = check_standard(source, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        let fields = &model.entities["order"].fields;
        assert_eq!(fields["subtotal"].id, "field:order_subtotal");
        assert_eq!(fields["subtotal"].field_type, FieldType::Decimal);
        assert_eq!(
            fields["subtotal"].computed.as_deref(),
            Some("price * quantity")
        );
        assert!(fields["subtotal"].materialized);
        assert!(!fields["doubled"].materialized);
        assert_eq!(fields["doubled"].computed.as_deref(), Some("subtotal * 2"));
        assert_eq!(
            fields["greeting"].computed.as_deref(),
            Some("concat(\"Hello, \", customer)")
        );
        let json = model.to_canonical_json();
        assert!(json.contains("\"computed\":\"price * quantity\""));
        assert!(json.contains("\"materialized\":true"));
        assert_eq!(json.matches("\"materialized\"").count(), 1);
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
        let result = check_standard(source, DocumentFormat::Yaml);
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
        materialized: true
      bad_materialized:
        type: decimal
        computed: "price * 2"
        materialized: "yes"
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
            "DADL_INVALID_CONSTRAINT",
            "entities.issue.fields.price.materialized"
        ));
        assert!(has(
            &diagnostics,
            "DADL_INVALID_TYPE",
            "entities.issue.fields.bad_materialized.materialized"
        ));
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
        let result = check_standard(source, DocumentFormat::Yaml);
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
        guard: 'title != ""'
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
        let result = check_standard(source, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        let workflow = &model.workflows["issue"];
        assert_eq!(workflow.field, "status");
        assert_eq!(workflow.initial, "open");
        assert_eq!(workflow.transitions.len(), 3);
        assert_eq!(workflow.transitions[0].from, "open");
        assert_eq!(workflow.transitions[0].to, "in_progress");
        assert_eq!(
            workflow.transitions[0].guard.as_deref(),
            Some("title != \"\"")
        );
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
    fn rejects_invalid_workflow_guards() {
        let source = r#"
version: 1
application:
  id: workflow-guards
  name: Workflow Guards
entities:
  issue:
    fields:
      title:
        type: string
      status:
        type: enum
        values: [open, in_progress, done, archived]
workflows:
  issue:
    field: status
    initial: open
    transitions:
      - from: open
        to: in_progress
        guard: ""
      - from: in_progress
        to: done
        guard: 123
      - from: open
        to: done
        guard: "missing == 1"
      - from: in_progress
        to: archived
        guard: "title"
"#;
        let diagnostics = diagnostics(source);
        for index in 0..4 {
            let path = format!("workflows.issue.transitions.{index}.guard");
            assert!(
                has(&diagnostics, "DADL_INVALID_WORKFLOW", &path),
                "missing diagnostic at {path}: {diagnostics:?}"
            );
        }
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

    #[test]
    fn validates_workflow_expression_set_actions() {
        let valid = r#"
version: 1
application:
  id: workflow-expr
  name: Workflow Expr
entities:
  issue:
    fields:
      title:
        type: string
        required: true
      status:
        type: enum
        values: [open, done]
      resolution:
        type: string
      count:
        type: integer
workflows:
  issue:
    field: status
    initial: open
    transitions:
      - from: open
        to: done
        guard: 'resolution == "Done: fix"'
        set:
          resolution:
            expression: 'concat("Done: ", title)'
          count:
            expression: "1 + 1"
"#;
        let result = check_standard(valid, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        let transition = &model.workflows["issue"].transitions[0];
        assert_eq!(
            transition
                .set_expressions
                .get("resolution")
                .map(String::as_str),
            Some("concat(\"Done: \", title)")
        );
        assert_eq!(
            transition.set_expressions.get("count").map(String::as_str),
            Some("1 + 1")
        );
        assert!(transition.set.is_empty());
        let json: serde_json::Value =
            serde_json::from_str(&model.to_canonical_json()).expect("canonical model JSON");
        assert_eq!(
            json["workflows"]["issue"]["transitions"][0]["set_expressions"]["count"],
            "1 + 1"
        );

        let invalid = r#"
version: 1
application:
  id: workflow-expr-bad
  name: Workflow Expr Bad
entities:
  issue:
    fields:
      title:
        type: string
      status:
        type: enum
        values: [open, done]
      resolution:
        type: string
      other:
        type: string
      broken:
        type: string
      weird:
        type: string
workflows:
  issue:
    field: status
    initial: open
    transitions:
      - from: open
        to: done
        set:
          resolution:
            expression: "1 + 1"
          other:
            expression: ""
          broken:
            expression: "missing + 1"
          weird:
            expression: "title"
            extra: true
"#;
        let diagnostics = diagnostics(invalid);
        for path in [
            "workflows.issue.transitions.0.set.resolution",
            "workflows.issue.transitions.0.set.other.expression",
            "workflows.issue.transitions.0.set.broken",
            "workflows.issue.transitions.0.set.weird.extra",
        ] {
            assert!(
                has(&diagnostics, "DADL_INVALID_WORKFLOW", path),
                "missing diagnostic at {path}: {diagnostics:?}"
            );
        }
        let _ = diagnostics;
    }

    #[test]
    fn validates_and_normalizes_views() {
        let source = r#"
version: 1
application:
  id: views-demo
  name: Views Demo
entities:
  role:
    fields:
      name:
        type: string
  user:
    fields:
      name:
        type: string
      role:
        type: reference
        target: role
  issue:
    fields:
      title:
        type: string
        required: true
      status:
        type: enum
        values: [open, done]
      assignee:
        type: reference
        target: user
      display:
        type: string
        computed: "title"
views:
  default: issue_list
  navigation:
    - label: Issues
      view: issue_list
  pages:
    issue_list:
      type: table
      entity: issue
      title: Issues
      columns:
        - field: title
        - field: display
        - field: status
          visible_when:
            field: status
            op: in
            value: [open, done]
      filters:
        - field: title
          label: Title
        - field: status
          operators: [eq, ne, isnull]
      actions:
        - kind: create
          label: New
          view: issue_form
        - kind: view
          view: issue_detail
        - kind: delete
          visible_when:
            field: status
            op: ne
            value: done
    issue_form:
      type: form
      entity: issue
      title: Edit Issue
      fields:
        - field: title
        - field: status
      submit_label: Save
      cancel_view: issue_list
    issue_detail:
      type: card
      entity: issue
      title: Issue
      fields:
        - field: display
        - field: status
          visible_when:
            field: status
            op: isnull
            value: false
      actions:
        - kind: edit
          view: issue_form
        - kind: back
          view: issue_list
"#;
        let result = check_standard(source, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        let views = model.views.as_ref().expect("views normalized");
        assert_eq!(views.default_view, "issue_list");
        assert_eq!(views.navigation.len(), 1);
        assert_eq!(views.navigation[0].label, "Issues");
        assert_eq!(views.navigation[0].view, "issue_list");
        match &views.pages["issue_list"] {
            ViewPageModel::Table(table) => {
                assert_eq!(table.entity, "issue");
                assert_eq!(table.title, "Issues");
                assert_eq!(table.columns.len(), 3);
                assert_eq!(table.columns[1].field, "display");
                let condition = table.columns[2].visible_when.as_ref().unwrap();
                assert_eq!(condition.op, ViewConditionOp::In);
                assert_eq!(
                    condition.value,
                    Some(ViewConditionValue::List(vec![
                        ViewConditionValue::String("open".to_string()),
                        ViewConditionValue::String("done".to_string()),
                    ]))
                );
                assert_eq!(
                    table.filters[0].operators,
                    vec![ViewFilterOperator::Eq, ViewFilterOperator::Ne]
                );
                assert_eq!(
                    table.filters[1].operators,
                    vec![
                        ViewFilterOperator::Eq,
                        ViewFilterOperator::Ne,
                        ViewFilterOperator::IsNull
                    ]
                );
                assert_eq!(table.actions[0].kind, ViewActionKind::Create);
                assert_eq!(table.actions[0].view.as_deref(), Some("issue_form"));
                assert_eq!(table.actions[2].kind, ViewActionKind::Delete);
                assert_eq!(
                    table.actions[2]
                        .visible_when
                        .as_ref()
                        .and_then(|condition| condition.value.clone()),
                    Some(ViewConditionValue::String("done".to_string()))
                );
            }
            other => panic!("expected table page, got {other:?}"),
        }
        match &views.pages["issue_form"] {
            ViewPageModel::Form(form) => {
                assert_eq!(form.submit_label.as_deref(), Some("Save"));
                assert_eq!(form.cancel_view.as_deref(), Some("issue_list"));
                assert_eq!(form.fields.len(), 2);
            }
            other => panic!("expected form page, got {other:?}"),
        }
        match &views.pages["issue_detail"] {
            ViewPageModel::Card(card) => {
                assert_eq!(card.fields.len(), 2);
                assert_eq!(
                    card.fields[1]
                        .visible_when
                        .as_ref()
                        .and_then(|condition| condition.value.clone()),
                    Some(ViewConditionValue::Boolean(false))
                );
            }
            other => panic!("expected card page, got {other:?}"),
        }
        let json: serde_json::Value =
            serde_json::from_str(&model.to_canonical_json()).expect("canonical model JSON");
        assert_eq!(json["views"]["default"], "issue_list");
        assert_eq!(json["views"]["pages"]["issue_list"]["type"], "table");
        assert_eq!(
            json["views"]["pages"]["issue_detail"]["fields"][0]["field"],
            "display"
        );
    }

    #[test]
    fn rejects_invalid_view_pages_and_fields() {
        let source = r#"
version: 1
application:
  id: views-invalid
  name: Views Invalid
entities:
  issue:
    fields:
      title:
        type: string
      computed_title:
        type: string
        computed: "title"
views:
  unknown_key: true
  default: missing
  navigation:
    - label: Bad
      view: missing
    - label: ""
      view: issue_list
  pages:
    issue_list:
      type: table
      entity: issue
      title: List
      columns:
        - field: ghost_field
      filters:
        - field: computed_title
          operators: [eq, nope, eq]
    ghost_page:
      type: table
      entity: ghost
      title: Ghost
      columns:
        - field: title
    Bad-Page:
      type: card
      entity: issue
      title: Bad
      fields:
        - field: title
      extra: true
    form_bad:
      type: form
      entity: issue
      title: ""
      fields:
        - field: computed_title
      cancel_view: missing_form
      extra: true
    bad_type:
      type: grid
      entity: issue
      title: Grid
"#;
        let diagnostics = diagnostics(source);
        for path in [
            "views.unknown_key",
            "views.default",
            "views.navigation.0.view",
            "views.navigation.1.label",
            "views.pages.issue_list.columns.0.field",
            "views.pages.issue_list.filters.0.field",
            "views.pages.issue_list.filters.0.operators.1",
            "views.pages.issue_list.filters.0.operators",
            "views.pages.ghost_page.entity",
            "views.pages.Bad-Page",
            "views.pages.Bad-Page.extra",
            "views.pages.form_bad.title",
            "views.pages.form_bad.fields.0.field",
            "views.pages.form_bad.cancel_view",
            "views.pages.form_bad.extra",
            "views.pages.bad_type.type",
        ] {
            assert!(
                has(&diagnostics, "DADL_INVALID_VIEW", path),
                "missing diagnostic at {path}: {diagnostics:?}"
            );
        }
    }

    #[test]
    fn rejects_invalid_view_actions_and_conditions() {
        let source = r#"
version: 1
application:
  id: actions-invalid
  name: Actions Invalid
entities:
  issue:
    fields:
      title:
        type: string
      status:
        type: enum
        values: [open, done]
      count:
        type: integer
views:
  default: issue_list
  navigation:
    - label: Issues
      view: issue_list
  pages:
    issue_list:
      type: table
      entity: issue
      title: Issues
      columns:
        - field: status
          visible_when:
            field: missing
            op: eq
            value: open
        - field: status
          visible_when:
            field: status
            op: like
            value: open
        - field: status
          visible_when:
            field: status
            op: eq
            value: nope
        - field: count
          visible_when:
            field: count
            op: eq
            value: nope
        - field: status
          visible_when:
            field: status
            op: in
            value: open
        - field: status
          visible_when:
            field: status
            op: isnull
            value: open
      actions:
        - kind: create
          view: issue_card
        - kind: view
          view: issue_form
        - kind: edit
          view: missing_page
        - kind: delete
          view: issue_form
        - kind: back
          view: missing_page
        - kind: publish
          view: issue_form
    issue_form:
      type: form
      entity: issue
      title: Form
      fields:
        - field: title
    issue_card:
      type: card
      entity: issue
      title: Card
      fields:
        - field: title
"#;
        let diagnostics = diagnostics(source);
        for path in [
            "views.pages.issue_list.columns.0.visible_when.field",
            "views.pages.issue_list.columns.1.visible_when.op",
            "views.pages.issue_list.columns.2.visible_when.value",
            "views.pages.issue_list.columns.3.visible_when.value",
            "views.pages.issue_list.columns.4.visible_when.value",
            "views.pages.issue_list.columns.5.visible_when.value",
            "views.pages.issue_list.actions.0.view",
            "views.pages.issue_list.actions.1.view",
            "views.pages.issue_list.actions.2.view",
            "views.pages.issue_list.actions.3.view",
            "views.pages.issue_list.actions.4.view",
            "views.pages.issue_list.actions.5.kind",
        ] {
            assert!(
                has(&diagnostics, "DADL_INVALID_VIEW", path),
                "missing diagnostic at {path}: {diagnostics:?}"
            );
        }
    }

    #[test]
    fn validates_record_and_field_permission_rules() {
        let source = r#"
version: 1
application:
  id: scoped-permissions
  name: Scoped Permissions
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
      email:
        type: email
        required: true
      role:
        type: reference
        target: role
  note:
    fields:
      title:
        type: string
        required: true
      owner:
        type: reference
        target: user
      secret:
        type: string
      status:
        type: enum
        values: [draft, published]
      owner_label:
        type: string
        computed: 'coalesce(owner.name, "Unassigned")'
permissions:
  user_entity: user
  role_field: role
  role_name_field: name
  policies:
    note:
      read:
        roles: [admin, member]
        where: 'actor.role == "admin" || owner.id == actor.id'
        fields: [title, owner, owner_label]
      create:
        roles: [admin, member]
        fields: [title, owner, status]
      update:
        roles: [admin, member]
        where: 'actor.role == "admin" || owner.id == actor.id'
        fields: [title, status]
      delete: [admin]
"#;
        let result = check_standard(source, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        let model = result.model.unwrap();
        let policy = &model.permissions.as_ref().unwrap().policies["note"];
        let read = policy.policy(PermissionAction::Read).unwrap();
        assert_eq!(read.roles, vec!["admin".to_string(), "member".to_string()]);
        assert_eq!(
            read.condition.as_deref(),
            Some(r#"actor.role == "admin" || owner.id == actor.id"#)
        );
        assert_eq!(
            read.fields,
            Some(vec![
                "title".to_string(),
                "owner".to_string(),
                "owner_label".to_string()
            ])
        );
        let create = policy.policy(PermissionAction::Create).unwrap();
        assert_eq!(create.condition, None);
        assert_eq!(
            create.fields,
            Some(vec![
                "title".to_string(),
                "owner".to_string(),
                "status".to_string()
            ])
        );
        assert_eq!(
            policy.allowed_roles(PermissionAction::Delete),
            Some(["admin".to_string()].as_slice())
        );
        let json: serde_json::Value = serde_json::from_str(&model.to_canonical_json()).unwrap();
        assert_eq!(
            json["permissions"]["policies"]["note"]["actions"]["read"]["where"],
            "actor.role == \"admin\" || owner.id == actor.id"
        );
        assert_eq!(
            json["permissions"]["policies"]["note"]["actions"]["delete"]["roles"][0],
            "admin"
        );
    }

    #[test]
    fn rejects_invalid_record_field_permission_rules() {
        let source = r#"
version: 1
application:
  id: scoped-invalid
  name: Scoped Invalid
entities:
  role:
    fields:
      name:
        type: string
  user:
    fields:
      name:
        type: string
      role:
        type: reference
        target: role
  note:
    fields:
      title:
        type: string
      owner:
        type: reference
        target: user
      owner_label:
        type: string
        computed: 'coalesce(owner.name, "Unassigned")'
permissions:
  user_entity: user
  role_field: role
  role_name_field: name
  policies:
    note:
      read:
        roles: [admin]
        where: 'owner.name + 1'
        fields: [title, title, missing]
        extra: true
      create:
        roles: [admin]
        where: 'actor.role == "admin"'
        fields: [owner_label]
      update:
        roles: []
        where: 123
        fields: []
      delete:
        roles: []
"#;
        let diagnostics = diagnostics(source);
        for path in [
            "permissions.policies.note.read.where",
            "permissions.policies.note.read.fields",
            "permissions.policies.note.read.fields.2",
            "permissions.policies.note.read.extra",
            "permissions.policies.note.create.where",
            "permissions.policies.note.create.fields.0",
            "permissions.policies.note.update.roles",
            "permissions.policies.note.update.where",
            "permissions.policies.note.update.fields",
            "permissions.policies.note.delete.roles",
        ] {
            assert!(
                has(&diagnostics, "DADL_INVALID_PERMISSIONS", path),
                "missing diagnostic at {path}: {diagnostics:?}"
            );
        }
    }

    #[test]
    fn kernel_bare_envelope_and_missing_capability_diagnostics() {
        let bare = "version: 1\napplication:\n  id: bare\n  name: Bare\n";
        let result = super::check_document(bare, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        assert!(result.plugins.is_empty());
        assert!(result.plugin_lock.is_none());
        assert!(result.model.unwrap().entities.is_empty());

        let no_plugins =
            format!("{bare}entities:\n  user:\n    fields:\n      name:\n        type: string\n");
        let result = super::check_document(&no_plugins, DocumentFormat::Yaml);
        assert!(!result.valid);
        let diagnostic = result
            .diagnostics
            .iter()
            .find(|diagnostic| {
                diagnostic.code == "DADL_MISSING_CAPABILITY" && diagnostic.path == "entities"
            })
            .expect("missing capability diagnostic for entities");
        assert!(
            diagnostic.message.contains("@dadl/plugin-data-core"),
            "{}",
            diagnostic.message
        );
        assert!(
            diagnostic.message.contains("@dadl/preset-app"),
            "{}",
            diagnostic.message
        );
    }

    #[test]
    fn kernel_disabled_standard_capability_does_not_run_section_validators() {
        let source = r#"
version: 1
application:
  id: disabled-validation
  name: Disabled Validation
entities:
  user:
    fields:
      name:
        type: ghost
"#;
        let result = super::check_document(source, DocumentFormat::Yaml);
        assert!(!result.valid);
        assert!(has(
            &result.diagnostics,
            "DADL_MISSING_CAPABILITY",
            "entities"
        ));
        assert!(
            !result
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "DADL_INVALID_FIELD_TYPE")
        );
    }

    #[test]
    fn kernel_explicit_plugin_gates_only_its_capability() {
        let source = r#"
version: 1
application:
  id: partial
  name: Partial
plugins:
  - "@dadl/plugin-data-core"
entities:
  user:
    fields:
      name:
        type: string
permissions: {}
"#;
        let result = super::check_document(source, DocumentFormat::Yaml);
        assert!(!result.valid);
        assert!(has(
            &result.diagnostics,
            "DADL_MISSING_CAPABILITY",
            "permissions"
        ));
        assert!(!has(
            &result.diagnostics,
            "DADL_MISSING_CAPABILITY",
            "entities"
        ));
        assert_eq!(result.plugins, vec!["@dadl/plugin-data-core"]);
        assert!(
            result
                .plugin_lock
                .as_deref()
                .is_some_and(|hash| hash.starts_with("sha256:"))
        );
    }

    #[test]
    fn kernel_preset_keeps_standard_models_valid_and_reports_locks() {
        let source = format!(
            "version: 1\nplugins:\n  - \"@dadl/preset-app\"\napplication:\n  id: demo-app\n  name: Demo App\n{}",
            MINIMAL
                .split_once("application:\n  id: demo-app\n  name: Demo App\n")
                .unwrap()
                .1
        );
        let result = super::check_document(&source, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        assert_eq!(
            result.plugins,
            vec![
                "@dadl/plugin-data-core",
                "@dadl/plugin-permissions",
                "@dadl/plugin-workflows",
                "@dadl/plugin-views",
                "@dadl/plugin-storage-memory",
                "@dadl/plugin-storage-postgres",
                "@dadl/plugin-runtime-http",
                "@dadl/plugin-web-runtime",
                "@dadl/preset-app",
            ]
        );
        assert!(result.plugin_lock.is_some());
        let model = result.model.unwrap();
        assert_eq!(model.plugins, result.plugins);
        assert_eq!(model.plugin_lock, result.plugin_lock);
        assert!(model.entities.contains_key("user"));
    }

    #[test]
    fn kernel_invokes_plugin_section_validation_hooks() {
        let valid = r#"
version: 1
application:
  id: site-demo
  name: Site Demo
plugins:
  - "@dadl/preset-site"
site:
  title: Site Demo
  pages:
    landing:
      body:
        - element: main
          text: Hello
  routes:
    - path: /
      page: landing
"#;
        let result = super::check_document(valid, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        assert!(result.plugins.contains(&"@dadl/plugin-site".to_string()));
        assert!(result.model.unwrap().entities.is_empty());

        let invalid = valid.replace("element: main", "element: BadTag");
        let result = super::check_document(&invalid, DocumentFormat::Yaml);
        assert!(!result.valid);
        assert!(has(
            &result.diagnostics,
            "DADL_INVALID_SITE",
            "site.pages.landing.body.0.element"
        ));

        let no_plugin = r#"
version: 1
application:
  id: site-missing
  name: Site Missing
site:
  pages:
    landing:
      body:
        - element: BadTag
  routes:
    - path: /
      page: landing
"#;
        let result = super::check_document(no_plugin, DocumentFormat::Yaml);
        assert!(!result.valid);
        assert!(has(&result.diagnostics, "DADL_MISSING_CAPABILITY", "site"));
        assert!(
            !result
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "DADL_INVALID_SITE")
        );
    }

    #[test]
    fn kernel_invokes_docs_plugin_validation_hook() {
        let valid = r#"
version: 1
application:
  id: docs-site
  name: Docs Site
plugins:
  - "@dadl/preset-site"
site:
  pages:
    home:
      body:
        - element: p
          text: Home
  routes:
    - path: /
      page: home
docs:
  title: Documentation
  sources: [README.md, docs/*.md]
"#;
        let result = super::check_document(valid, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        assert!(result.plugins.contains(&"@dadl/plugin-docs".to_string()));

        let invalid = valid.replace("sources: [README.md, docs/*.md]", "sources: []");
        let result = super::check_document(&invalid, DocumentFormat::Yaml);
        assert!(!result.valid);
        assert!(has(
            &result.diagnostics,
            "DADL_INVALID_DOCS",
            "docs.sources"
        ));

        let no_docs_plugin = r#"
version: 1
application:
  id: docs-missing
  name: Docs Missing
plugins:
  - "@dadl/plugin-data-core"
docs:
  sources: []
"#;
        let result = super::check_document(no_docs_plugin, DocumentFormat::Yaml);
        assert!(!result.valid);
        assert!(has(&result.diagnostics, "DADL_MISSING_CAPABILITY", "docs"));
        assert!(
            !result
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "DADL_INVALID_DOCS")
        );
    }

    #[test]
    fn kernel_invokes_wordmark_plugin_validation_hook() {
        let valid = r##"
version: 1
application:
  id: wordmark-site
  name: Wordmark Site
plugins:
  - "@dadl/preset-site"
site:
  pages:
    landing:
      body:
        - component: particle_wordmark
          props:
            text: DADL
            colors: ["#F3F2EE", "#7CC2F5"]
  routes:
    - path: /
      page: landing
"##;
        let result = super::check_document(valid, DocumentFormat::Yaml);
        assert!(result.valid, "{:?}", result.diagnostics);
        assert!(
            result
                .plugins
                .contains(&"@dadl/plugin-particle-wordmark".to_string())
        );

        let invalid = valid.replace("text: DADL", "text: \"\"\n            extra: true");
        let result = super::check_document(&invalid, DocumentFormat::Yaml);
        assert!(!result.valid);
        assert!(has(
            &result.diagnostics,
            "DADL_INVALID_WORDMARK",
            "site.pages.landing.body.0.props.text"
        ));
        assert!(has(
            &result.diagnostics,
            "DADL_INVALID_WORDMARK",
            "site.pages.landing.body.0.props.extra"
        ));
    }

    #[test]
    fn kernel_reports_unknown_and_invalid_plugin_declarations() {
        let source = r#"
version: 1
application:
  id: bad-plugin
  name: Bad Plugin
plugins:
  - "@dadl/missing"
"#;
        let result = super::check_document(source, DocumentFormat::Yaml);
        assert!(!result.valid);
        assert!(has(&result.diagnostics, "DADL_UNKNOWN_PLUGIN", "plugins.0"));

        let source = r#"
version: 1
application:
  id: bad-plugin
  name: Bad Plugin
plugins:
  - id: "@dadl/plugin-data-core"
    version: "not-semver"
"#;
        let result = super::check_document(source, DocumentFormat::Yaml);
        assert!(!result.valid);
        assert!(has(
            &result.diagnostics,
            "DADL_INVALID_PLUGIN",
            "plugins.0.version"
        ));
    }

    #[test]
    fn validates_theme_components_and_nested_view_sections() {
        let source = r##"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: views-x03
  name: Views X03
entities:
  issue:
    fields:
      title:
        type: string
      status:
        type: enum
        values: [open, done]
      summary:
        type: string
        computed: "title"
views:
  default: issue_card
  theme:
    mode: dark
    tokens:
      bg: "#101010"
      radius: 12px
  components:
    issue_summary:
      entity: issue
      title: Summary
      description: Compact issue details
      layout: columns
      fields:
        - field: title
        - field: summary
  navigation:
    - label: Issues
      view: issue_card
  pages:
    issue_card:
      type: card
      entity: issue
      title: Issue
      fields:
        - field: title
      sections:
        - title: Details
          layout: grid
          fields:
            - field: status
          components:
            - issue_summary
          sections:
            - title: Nested
              layout: columns
              fields:
                - field: summary
    issue_form:
      type: form
      entity: issue
      title: Issue Form
      fields:
        - field: title
      sections:
        - title: More
          layout: stack
          fields:
            - field: status
"##;
        let result = super::check_document(source, DocumentFormat::Yaml);
        assert!(
            result.valid,
            "expected valid model: {:?}",
            result.diagnostics
        );
        let model = result.model.expect("valid model");
        let views = model.views.as_ref().expect("views");
        let theme = views.theme.as_ref().expect("theme");
        assert_eq!(theme.mode, Some(dadl_model::ViewThemeMode::Dark));
        assert_eq!(theme.tokens.get("bg").map(String::as_str), Some("#101010"));
        let component = views.components.get("issue_summary").expect("component");
        assert_eq!(component.entity, "issue");
        assert_eq!(component.fields.len(), 2);
        match &views.pages["issue_card"] {
            dadl_model::ViewPageModel::Card(card) => {
                assert_eq!(card.sections.len(), 1);
                assert_eq!(card.sections[0].components, vec!["issue_summary"]);
                assert_eq!(card.sections[0].sections.len(), 1);
                assert_eq!(card.sections[0].sections[0].fields.len(), 1);
            }
            other => panic!("expected card, got {other:?}"),
        }
        let json = serde_json::to_value(&model).unwrap();
        assert_eq!(json["views"]["theme"]["mode"], "dark");
        assert_eq!(
            json["views"]["components"]["issue_summary"]["layout"],
            "columns"
        );
        assert_eq!(
            json["views"]["pages"]["issue_card"]["sections"][0]["layout"],
            "grid"
        );

        let invalid = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: views-x03-bad
  name: Views X03 Bad
entities:
  issue:
    fields:
      title:
        type: string
  note:
    fields:
      title:
        type: string
views:
  default: issue_card
  theme:
    mode: neon
    tokens:
      Bad_Token: ""
  components:
    shared:
      entity: note
      fields:
        - field: title
    broken:
      entity: issue
      layout: carousel
      fields:
        - field: title
  navigation:
    - label: Issues
      view: issue_card
  pages:
    issue_card:
      type: card
      entity: issue
      title: Issue
      fields:
        - field: title
      sections:
        - layout: carousel
          components:
            - missing_component
            - shared
          sections: []
"#;
        let result = super::check_document(invalid, DocumentFormat::Yaml);
        assert!(!result.valid);
        for path in [
            "views.theme.mode",
            "views.theme.tokens.Bad_Token",
            "views.components.broken.layout",
            "views.pages.issue_card.sections.0.layout",
            "views.pages.issue_card.sections.0.components.0",
            "views.pages.issue_card.sections.0.components.1",
            "views.pages.issue_card.sections.0.sections",
        ] {
            assert!(
                has(&result.diagnostics, "DADL_INVALID_VIEW", path),
                "missing diagnostic at {path}: {:?}",
                result.diagnostics
            );
        }
    }
}
