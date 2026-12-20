use crate::capabilities::ChangeClass;
use crate::record::DataValue;
use dadl_model::{ApplicationModel, DefaultValue, FieldType};
use sha2::{Digest, Sha256};

/// Current logical schema state known to an adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaState {
    pub active_model: Option<ApplicationModel>,
    pub migrations: Vec<MigrationRecord>,
}

/// A logical field property change with stable identity preserved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldChange {
    Type {
        from: FieldType,
        to: FieldType,
    },
    Required {
        from: bool,
        to: bool,
    },
    Unique {
        from: bool,
        to: bool,
    },
    Values {
        from: Option<Vec<String>>,
        to: Option<Vec<String>>,
    },
    Target {
        from: Option<String>,
        to: Option<String>,
    },
    Default {
        from: Option<DefaultValue>,
        to: Option<DefaultValue>,
    },
}

/// One classified physical change in a schema plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaChangeKind {
    CreateEntity {
        entity: String,
    },
    AddField {
        entity: String,
        field: String,
    },
    DropField {
        entity: String,
        field: String,
    },
    DropEntity {
        entity: String,
    },
    RenameEntity {
        from: String,
        to: String,
    },
    RenameField {
        entity: String,
        from: String,
        to: String,
    },
    AlterField {
        entity: String,
        field: String,
        change: FieldChange,
    },
}

/// Explicit transformation attached to a Backfill schema change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackfillTransformation {
    Convert { from: FieldType, to: FieldType },
    FillNulls,
    FillWith(DataValue),
    Validate,
    RebuildConstraint,
}

/// A classified schema change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaChange {
    pub class: ChangeClass,
    pub kind: SchemaChangeKind,
    pub transformation: Option<BackfillTransformation>,
}

impl SchemaChange {
    pub fn new(class: ChangeClass, kind: SchemaChangeKind) -> Self {
        Self {
            class,
            kind,
            transformation: None,
        }
    }

    pub fn with_transformation(mut self, transformation: BackfillTransformation) -> Self {
        self.transformation = Some(transformation);
        self
    }

    pub fn backfill(kind: SchemaChangeKind, transformation: BackfillTransformation) -> Self {
        Self {
            class: ChangeClass::Backfill,
            kind,
            transformation: Some(transformation),
        }
    }
}

/// Ordered, inspectable schema plan with a deterministic hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaPlan {
    pub from_version: Option<u32>,
    pub to_version: u32,
    pub changes: Vec<SchemaChange>,
    pub target_model: ApplicationModel,
    pub plan_hash: String,
}

impl SchemaPlan {
    pub fn new(
        from_version: Option<u32>,
        to_version: u32,
        changes: Vec<SchemaChange>,
        target_model: ApplicationModel,
    ) -> Self {
        let plan_hash = compute_plan_hash(from_version, to_version, &changes, &target_model);
        Self {
            from_version,
            to_version,
            changes,
            target_model,
            plan_hash,
        }
    }

    /// Build an initial plan that creates every entity in the target model.
    pub fn initial(target_model: ApplicationModel) -> Self {
        let to_version = target_model.version;
        let changes = target_model
            .entities
            .keys()
            .map(|entity| {
                SchemaChange::new(
                    ChangeClass::Additive,
                    SchemaChangeKind::CreateEntity {
                        entity: entity.clone(),
                    },
                )
            })
            .collect();
        Self::new(None, to_version, changes, target_model)
    }
}

/// Options controlling schema-plan application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ApplyOptions {
    pub allow_destructive: bool,
}

/// Outcome status of a recorded migration attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrationStatus {
    Applied,
    Failed,
}

/// Audit record of a schema-plan application attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationRecord {
    pub from_version: Option<u32>,
    pub to_version: u32,
    pub plan_hash: String,
    pub status: MigrationStatus,
    pub message: Option<String>,
}

fn compute_plan_hash(
    from_version: Option<u32>,
    to_version: u32,
    changes: &[SchemaChange],
    target_model: &ApplicationModel,
) -> String {
    let mut input = String::new();
    input.push_str(&format!("from={from_version:?}\n"));
    input.push_str(&format!("to={to_version}\n"));
    for change in changes {
        input.push_str(&format!(
            "class={:?};kind={:?};transform={:?}\n",
            change.class, change.kind, change.transformation
        ));
    }
    input.push_str(&target_model.to_canonical_json());
    let digest = Sha256::digest(input.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dadl_model::{ApplicationMeta, EntityModel};
    use std::collections::BTreeMap;

    fn model() -> ApplicationModel {
        let mut entities = BTreeMap::new();
        entities.insert(
            "issue".to_string(),
            EntityModel {
                id: "entity:issue".to_string(),
                fields: BTreeMap::new(),
            },
        );
        ApplicationModel {
            version: 1,
            application: ApplicationMeta {
                id: "demo".to_string(),
                name: "Demo".to_string(),
            },
            entities,
            permissions: None,
            workflows: BTreeMap::new(),
            views: None,

            plugins: Vec::new(),
            plugin_lock: None,
        }
    }

    #[test]
    fn plan_hash_is_deterministic() {
        let first = SchemaPlan::initial(model());
        let second = SchemaPlan::initial(model());
        assert_eq!(first.plan_hash, second.plan_hash);
        assert_eq!(first.plan_hash.len(), 64);
    }

    #[test]
    fn initial_plan_creates_all_entities_as_additive() {
        let plan = SchemaPlan::initial(model());
        assert_eq!(plan.from_version, None);
        assert_eq!(plan.to_version, 1);
        assert_eq!(plan.changes.len(), 1);
        assert_eq!(plan.changes[0].class, ChangeClass::Additive);
    }
}
