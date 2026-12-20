//! Typed Application Model and diagnostics for DADL.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A normalized DADL application description.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationModel {
    pub version: u32,
    pub application: ApplicationMeta,
    pub entities: BTreeMap<String, EntityModel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<PermissionsModel>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub workflows: BTreeMap<String, WorkflowModel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub views: Option<ViewsModel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plugins: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin_lock: Option<String>,
}

impl ApplicationModel {
    /// Serialize the model as deterministic canonical JSON.
    pub fn to_canonical_json(&self) -> String {
        serde_json::to_string(self).expect("ApplicationModel is always serializable")
    }
}

/// Application-level metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationMeta {
    pub id: String,
    pub name: String,
}

/// Role-based authorization configuration declared at the document root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionsModel {
    pub user_entity: String,
    pub role_field: String,
    pub role_name_field: String,
    pub policies: BTreeMap<String, EntityPolicyModel>,
}

/// Policy actions and permitted role names for one entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityPolicyModel {
    #[serde(default)]
    pub actions: BTreeMap<PermissionAction, ActionPolicyModel>,
}

impl EntityPolicyModel {
    /// Return the roles allowed to perform an action, if a policy exists.
    pub fn allowed_roles(&self, action: PermissionAction) -> Option<&[String]> {
        self.policy(action).map(|policy| policy.roles.as_slice())
    }

    /// Return the full action policy including optional record/field rules.
    pub fn policy(&self, action: PermissionAction) -> Option<&ActionPolicyModel> {
        self.actions.get(&action)
    }
}

/// One action policy: allowed roles, optional record condition, optional field list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ActionPolicyModel {
    pub roles: Vec<String>,
    #[serde(rename = "where", skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ActionPolicyRepr {
    Roles(Vec<String>),
    Detailed {
        roles: Vec<String>,
        #[serde(rename = "where", default)]
        condition: Option<String>,
        #[serde(default)]
        fields: Option<Vec<String>>,
    },
}

impl<'de> Deserialize<'de> for ActionPolicyModel {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(match ActionPolicyRepr::deserialize(deserializer)? {
            ActionPolicyRepr::Roles(roles) => Self {
                roles,
                condition: None,
                fields: None,
            },
            ActionPolicyRepr::Detailed {
                roles,
                condition,
                fields,
            } => Self {
                roles,
                condition,
                fields,
            },
        })
    }
}

/// Supported entity action names in permission policies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PermissionAction {
    Create,
    Delete,
    Read,
    Update,
}

impl PermissionAction {
    /// Parse a policy action name from a document.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "read" => Self::Read,
            "create" => Self::Create,
            "update" => Self::Update,
            "delete" => Self::Delete,
            _ => return None,
        })
    }

    /// Return the canonical document name of the action.
    pub fn as_name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Create => "create",
            Self::Update => "update",
            Self::Delete => "delete",
        }
    }
}

/// State-machine workflow declared for one entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowModel {
    pub field: String,
    pub initial: String,
    pub transitions: Vec<WorkflowTransitionModel>,
}

/// One allowed state transition in a workflow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowTransitionModel {
    pub from: String,
    pub to: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guard: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub set: BTreeMap<String, DefaultValue>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub set_expressions: BTreeMap<String, String>,
}

/// Declarative UI views consumed by the DADL web runtime.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewsModel {
    #[serde(rename = "default")]
    pub default_view: String,
    pub navigation: Vec<NavigationItemModel>,
    pub pages: BTreeMap<String, ViewPageModel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<ViewThemeModel>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub components: BTreeMap<String, ViewComponentModel>,
}

/// Optional UI theme mode and design token overrides declared by a model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewThemeModel {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<ViewThemeMode>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tokens: BTreeMap<String, String>,
}

/// Supported theme mode preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewThemeMode {
    Light,
    Dark,
    System,
}

impl ViewThemeMode {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "light" => Self::Light,
            "dark" => Self::Dark,
            "system" => Self::System,
            _ => return None,
        })
    }
}

/// Layout arrangement for custom components and nested sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewLayoutKind {
    Stack,
    Grid,
    Columns,
}

impl ViewLayoutKind {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "stack" => Self::Stack,
            "grid" => Self::Grid,
            "columns" => Self::Columns,
            _ => return None,
        })
    }
}

/// Reusable named display component declared in the views section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewComponentModel {
    pub entity: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<ViewLayoutKind>,
    pub fields: Vec<ViewFieldModel>,
}

/// Recursive layout section grouping fields, components, and nested sections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewSectionModel {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<ViewLayoutKind>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<ViewFieldModel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<ViewSectionModel>,
}

/// One navigation entry pointing at a view page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationItemModel {
    pub label: String,
    pub view: String,
}

/// Supported declarative page kinds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ViewPageModel {
    Table(TableViewModel),
    Form(FormViewModel),
    Card(CardViewModel),
}

/// Tabular collection page with filters and row/top actions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableViewModel {
    pub entity: String,
    pub title: String,
    pub columns: Vec<ViewFieldModel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filters: Vec<ViewFilterModel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<ViewActionModel>,
}

/// Record form page for create or edit operations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormViewModel {
    pub entity: String,
    pub title: String,
    pub fields: Vec<ViewFieldModel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submit_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancel_view: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<ViewSectionModel>,
}

/// Record detail card page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardViewModel {
    pub entity: String,
    pub title: String,
    pub fields: Vec<ViewFieldModel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<ViewActionModel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<ViewSectionModel>,
}

/// A field displayed in a table column, card, or form with optional condition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewFieldModel {
    pub field: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_when: Option<ViewConditionModel>,
}

/// A typed filter control declared on a table page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewFilterModel {
    pub field: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub operators: Vec<ViewFilterOperator>,
}

/// Query operators supported by table filters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewFilterOperator {
    Eq,
    Ne,
    Lt,
    Lte,
    Gt,
    Gte,
    In,
    IsNull,
}

impl ViewFilterOperator {
    /// Parse a filter/condition operator name.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "eq" => Self::Eq,
            "ne" => Self::Ne,
            "lt" => Self::Lt,
            "lte" => Self::Lte,
            "gt" => Self::Gt,
            "gte" => Self::Gte,
            "in" => Self::In,
            "isnull" => Self::IsNull,
            _ => return None,
        })
    }

    /// Return the canonical document name of the operator.
    pub fn as_name(self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Ne => "ne",
            Self::Lt => "lt",
            Self::Lte => "lte",
            Self::Gt => "gt",
            Self::Gte => "gte",
            Self::In => "in",
            Self::IsNull => "isnull",
        }
    }
}

/// Declarative action button/row action on a page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewActionModel {
    pub kind: ViewActionKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_when: Option<ViewConditionModel>,
}

/// Supported action semantics in view pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewActionKind {
    Create,
    View,
    Edit,
    Delete,
    Back,
}

impl ViewActionKind {
    /// Parse an action kind name.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "create" => Self::Create,
            "view" => Self::View,
            "edit" => Self::Edit,
            "delete" => Self::Delete,
            "back" => Self::Back,
            _ => return None,
        })
    }

    /// Return the canonical document name of the action kind.
    pub fn as_name(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::View => "view",
            Self::Edit => "edit",
            Self::Delete => "delete",
            Self::Back => "back",
        }
    }
}

/// Single typed visibility condition evaluated against record fields/computed values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewConditionModel {
    pub field: String,
    pub op: ViewConditionOp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<ViewConditionValue>,
}

/// Supported condition operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewConditionOp {
    Eq,
    Ne,
    Lt,
    Lte,
    Gt,
    Gte,
    In,
    IsNull,
}

impl ViewConditionOp {
    /// Parse a condition operator name.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "eq" => Self::Eq,
            "ne" => Self::Ne,
            "lt" => Self::Lt,
            "lte" => Self::Lte,
            "gt" => Self::Gt,
            "gte" => Self::Gte,
            "in" => Self::In,
            "isnull" => Self::IsNull,
            _ => return None,
        })
    }

    /// Return the canonical document name of the operator.
    pub fn as_name(self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Ne => "ne",
            Self::Lt => "lt",
            Self::Lte => "lte",
            Self::Gt => "gt",
            Self::Gte => "gte",
            Self::In => "in",
            Self::IsNull => "isnull",
        }
    }
}

/// Typed literal value used by view conditions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ViewConditionValue {
    Boolean(bool),
    Integer(i64),
    String(String),
    List(Vec<ViewConditionValue>),
}

/// A normalized entity declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityModel {
    pub id: String,
    pub fields: BTreeMap<String, FieldModel>,
}

/// A normalized field declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldModel {
    pub id: String,
    #[serde(rename = "type")]
    pub field_type: FieldType,
    pub required: bool,
    pub unique: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<DefaultValue>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub computed: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub materialized: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl FieldModel {
    /// Create a normalized field with the materialized default constraints.
    pub fn new(id: impl Into<String>, field_type: FieldType) -> Self {
        Self {
            id: id.into(),
            field_type,
            required: false,
            unique: false,
            values: None,
            target: None,
            default: None,
            computed: None,
            materialized: false,
        }
    }

    /// Return true when this field is computed (virtual or materialized).
    pub fn is_computed(&self) -> bool {
        self.computed.is_some()
    }

    /// Return true when this computed field explicitly opts into physical storage.
    pub fn is_materialized_computed(&self) -> bool {
        self.is_computed() && self.materialized
    }

    /// Return true when the field has a physical storage column.
    pub fn has_physical_column(&self) -> bool {
        !self.is_computed() || self.materialized
    }
}

/// Supported MVP field types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    String,
    Email,
    Text,
    Integer,
    Decimal,
    Boolean,
    Date,
    Datetime,
    Enum,
    Reference,
}

impl FieldType {
    /// Parse a DADL field type name from a document.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "string" => Self::String,
            "email" => Self::Email,
            "text" => Self::Text,
            "integer" => Self::Integer,
            "decimal" => Self::Decimal,
            "boolean" => Self::Boolean,
            "date" => Self::Date,
            "datetime" => Self::Datetime,
            "enum" => Self::Enum,
            "reference" => Self::Reference,
            _ => return None,
        })
    }
}

/// A typed default value carried by the normalized model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DefaultValue {
    Boolean(bool),
    Integer(i64),
    String(String),
    Decimal(String),
    Date(String),
    DateTime(String),
}

/// Severity of a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

/// A path-scoped, machine-readable diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: String,
    pub path: String,
    pub message: String,
}

impl Diagnostic {
    /// Create an error diagnostic.
    pub fn error(
        code: impl Into<String>,
        path: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            severity: Severity::Error,
            code: code.into(),
            path: path.into(),
            message: message.into(),
        }
    }
}

/// Order diagnostics deterministically by path, code, and message.
pub fn sort_diagnostics(diagnostics: &mut [Diagnostic]) {
    diagnostics.sort_by(|left, right| {
        left.path
            .cmp(&right.path)
            .then_with(|| left.code.cmp(&right.code))
            .then_with(|| left.message.cmp(&right.message))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn new_field_materializes_defaults() {
        let field = FieldModel::new("field:issue.title", FieldType::String);
        assert!(!field.required);
        assert!(!field.unique);
        assert_eq!(field.values, None);
        assert_eq!(field.target, None);
        assert_eq!(field.default, None);
    }

    #[test]
    fn canonical_json_sorts_entities_and_fields() {
        let mut issue_fields = BTreeMap::new();
        issue_fields.insert(
            "z".to_string(),
            FieldModel::new("field:issue.z", FieldType::String),
        );
        issue_fields.insert(
            "a".to_string(),
            FieldModel::new("field:issue.a", FieldType::Integer),
        );
        let mut entities = BTreeMap::new();
        entities.insert(
            "issue".to_string(),
            EntityModel {
                id: "entity:issue".to_string(),
                fields: issue_fields,
            },
        );
        entities.insert(
            "user".to_string(),
            EntityModel {
                id: "entity:user".to_string(),
                fields: BTreeMap::new(),
            },
        );
        let model = ApplicationModel {
            version: 1,
            application: ApplicationMeta {
                id: "app".to_string(),
                name: "App".to_string(),
            },
            entities,
            permissions: None,
            workflows: BTreeMap::new(),
            views: None,

            plugins: Vec::new(),
            plugin_lock: None,
        };

        let json: Value = serde_json::from_str(&model.to_canonical_json()).unwrap();
        let entity_names: Vec<&str> = json["entities"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(entity_names, vec!["issue", "user"]);
        let field_names: Vec<&str> = json["entities"]["issue"]["fields"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(field_names, vec!["a", "z"]);
        assert_eq!(json["entities"]["issue"]["fields"]["a"]["required"], false);
        assert_eq!(json["entities"]["issue"]["fields"]["a"]["unique"], false);
        assert!(
            json["entities"]["issue"]["fields"]["a"]
                .get("materialized")
                .is_none()
        );
    }

    #[test]
    fn materialized_flag_serializes_only_when_true() {
        let mut field = FieldModel::new("field:issue.display", FieldType::String);
        field.computed = Some("title".to_string());
        assert!(!field.is_materialized_computed());
        assert!(!field.has_physical_column());
        assert!(
            !serde_json::to_string(&field)
                .unwrap()
                .contains("materialized")
        );
        field.materialized = true;
        assert!(field.is_materialized_computed());
        assert!(field.has_physical_column());
        assert!(
            serde_json::to_string(&field)
                .unwrap()
                .contains("\"materialized\":true")
        );
    }

    #[test]
    fn permission_action_policies_accept_legacy_and_detailed_forms() {
        let policy: EntityPolicyModel = serde_json::from_str(
            r#"{
              "actions": {
                "read": ["admin", "member"],
                "update": {
                  "roles": ["admin"],
                  "where": "actor.role == \"admin\"",
                  "fields": ["title"]
                }
              }
            }"#,
        )
        .unwrap();
        let read = policy.policy(PermissionAction::Read).unwrap();
        assert_eq!(read.roles, vec!["admin", "member"]);
        assert_eq!(read.condition, None);
        assert_eq!(read.fields, None);
        let update = policy.policy(PermissionAction::Update).unwrap();
        assert_eq!(update.roles, vec!["admin"]);
        assert_eq!(update.condition.as_deref(), Some("actor.role == \"admin\""));
        assert_eq!(update.fields, Some(vec!["title".to_string()]));
        let serialized = serde_json::to_value(&policy).unwrap();
        assert_eq!(serialized["actions"]["read"]["roles"][0], "admin");
        assert_eq!(
            serialized["actions"]["update"]["where"],
            "actor.role == \"admin\""
        );
    }
}
