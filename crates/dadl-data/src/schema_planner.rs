use crate::capabilities::ChangeClass;
use crate::record::DataValue;
use crate::schema::{
    BackfillTransformation, FieldChange, SchemaChange, SchemaChangeKind, SchemaPlan,
};
use dadl_model::{ApplicationModel, EntityModel, FieldModel, FieldType};
use std::collections::{BTreeMap, BTreeSet};

/// Pure schema planner that diffs Application Models by stable identifiers.
pub struct SchemaPlanner;

impl SchemaPlanner {
    /// Build a deterministic schema plan from the current active model to the target.
    pub fn plan(current: Option<&ApplicationModel>, target: &ApplicationModel) -> SchemaPlan {
        Self::plan_with_backfills(current, target, &BTreeMap::new())
    }

    /// Build a plan attaching explicit fill values for required backfills.
    pub fn plan_with_backfills(
        current: Option<&ApplicationModel>,
        target: &ApplicationModel,
        backfills: &BTreeMap<String, DataValue>,
    ) -> SchemaPlan {
        let from_version = current.map(|model| model.version);
        let changes = plan_changes(current, target, backfills);
        SchemaPlan::new(from_version, target.version, changes, target.clone())
    }
}

pub fn is_safe_type_conversion(from: FieldType, to: FieldType) -> bool {
    if from == to {
        return false;
    }
    let text_like = |field_type: FieldType| {
        matches!(
            field_type,
            FieldType::String | FieldType::Email | FieldType::Text | FieldType::Enum
        )
    };
    (text_like(from) && text_like(to))
        || matches!(
            (from, to),
            (FieldType::Integer, FieldType::Decimal) | (FieldType::Date, FieldType::Datetime)
        )
}

fn plan_changes(
    current: Option<&ApplicationModel>,
    target: &ApplicationModel,
    backfills: &BTreeMap<String, DataValue>,
) -> Vec<SchemaChange> {
    let Some(current) = current else {
        return initial_changes(target);
    };

    let current_entities = entities_by_id(current);
    let target_entities = entities_by_id(target);
    let mut changes = Vec::new();

    let mut matched_current_ids = BTreeSet::new();
    let mut matched_target_ids = BTreeSet::new();
    // (target_name, current_name, current_entity, target_entity)
    let mut retained: Vec<(&String, &String, &EntityModel, &EntityModel)> = Vec::new();
    for (target_id, (target_name, target_entity)) in &target_entities {
        if let Some((current_name, current_entity)) = current_entities.get(target_id) {
            matched_current_ids.insert(target_id.clone());
            matched_target_ids.insert(target_id.clone());
            retained.push((*target_name, *current_name, *current_entity, *target_entity));
        }
    }
    let mut entity_adoptions: Vec<(String, String, String)> = Vec::new();
    for (target_id, (target_name, target_entity)) in &target_entities {
        if matched_target_ids.contains(target_id) {
            continue;
        }
        let candidate = current_entities
            .iter()
            .find(|(current_id, (current_name, _))| {
                !matched_current_ids.contains(*current_id)
                    && *current_name == *target_name
                    && **current_id == format!("entity:{current_name}")
                    && *current_id != target_id
            })
            .map(|(current_id, (current_name, current_entity))| {
                (current_id.clone(), *current_name, *current_entity)
            });
        if let Some((current_id, current_name, current_entity)) = candidate {
            matched_current_ids.insert(current_id.clone());
            matched_target_ids.insert(target_id.clone());
            entity_adoptions.push(((*target_name).clone(), current_id, (*target_id).clone()));
            retained.push((*target_name, current_name, current_entity, *target_entity));
        }
    }
    entity_adoptions.sort();

    // 1. Entity renames.
    let mut renamed_entities: Vec<(String, String)> = retained
        .iter()
        .filter(|(target_name, current_name, _, _)| current_name != target_name)
        .map(|(target_name, current_name, _, _)| ((*current_name).clone(), (*target_name).clone()))
        .collect();
    renamed_entities.sort();
    for (from, to) in renamed_entities {
        changes.push(SchemaChange::new(
            ChangeClass::Additive,
            SchemaChangeKind::RenameEntity { from, to },
        ));
    }

    // 2. Entity id adoptions for name-derived ids.
    for (entity, from_id, to_id) in entity_adoptions {
        changes.push(SchemaChange::new(
            ChangeClass::Additive,
            SchemaChangeKind::AdoptEntityId {
                entity,
                from_id,
                to_id,
            },
        ));
    }

    // 3. Field changes within retained entities.
    retained.sort_by(|left, right| left.0.cmp(right.0));
    for (target_entity_name, current_entity_name, current_entity, target_entity) in retained {
        changes.extend(plan_entity_fields(
            target_entity_name,
            current_entity_name,
            current_entity,
            target_entity,
            backfills,
        ));
    }

    // 4. Entity drops.
    let mut dropped: Vec<&String> = current_entities
        .iter()
        .filter(|(id, _)| !matched_current_ids.contains(*id))
        .map(|(_, (name, _))| *name)
        .collect();
    dropped.sort();
    dropped.dedup();
    for entity in dropped {
        changes.push(SchemaChange::new(
            ChangeClass::Destructive,
            SchemaChangeKind::DropEntity {
                entity: entity.clone(),
            },
        ));
    }

    // 5. Entity creates.
    let mut created: Vec<&String> = target_entities
        .iter()
        .filter(|(id, _)| !matched_target_ids.contains(*id))
        .map(|(_, (name, _))| *name)
        .collect();
    created.sort();
    created.dedup();
    for entity in created {
        changes.push(SchemaChange::new(
            ChangeClass::Additive,
            SchemaChangeKind::CreateEntity {
                entity: entity.clone(),
            },
        ));
    }

    changes
}

fn initial_changes(target: &ApplicationModel) -> Vec<SchemaChange> {
    target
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
        .collect()
}

fn entities_by_id(model: &ApplicationModel) -> BTreeMap<String, (&String, &EntityModel)> {
    model
        .entities
        .iter()
        .map(|(name, entity)| (entity.id.clone(), (name, entity)))
        .collect()
}

fn fields_by_id(entity: &EntityModel) -> BTreeMap<String, (&String, &FieldModel)> {
    entity
        .fields
        .iter()
        .filter(|(_, field)| field.has_physical_column())
        .map(|(name, field)| (field.id.clone(), (name, field)))
        .collect()
}

fn plan_entity_fields(
    target_entity_name: &str,
    current_entity_name: &str,
    current_entity: &EntityModel,
    target_entity: &EntityModel,
    backfills: &BTreeMap<String, DataValue>,
) -> Vec<SchemaChange> {
    let current_fields = fields_by_id(current_entity);
    let target_fields = fields_by_id(target_entity);
    let mut changes = Vec::new();

    let mut target_field_names: Vec<&String> = target_entity
        .fields
        .iter()
        .filter(|(_, field)| field.has_physical_column())
        .map(|(name, _)| name)
        .collect();
    target_field_names.sort();

    let mut matched_fields: BTreeMap<String, (&String, &FieldModel)> = BTreeMap::new();
    let mut matched_current_field_ids = BTreeSet::new();
    for (target_field_id, (current_field_name, current_field)) in &current_fields {
        if target_fields.contains_key(target_field_id) {
            matched_fields.insert(
                target_field_id.clone(),
                (*current_field_name, *current_field),
            );
            matched_current_field_ids.insert(target_field_id.clone());
        }
    }
    let mut field_adoptions: Vec<(String, String, String)> = Vec::new();
    for target_field_name in &target_field_names {
        let target_field = &target_entity.fields[*target_field_name];
        if matched_fields.contains_key(&target_field.id) {
            continue;
        }
        if let Some(current_field) = current_entity.fields.get(*target_field_name)
            && current_field.has_physical_column()
        {
            let derived = format!("field:{current_entity_name}.{target_field_name}");
            if current_field.id == derived && !matched_current_field_ids.contains(&current_field.id)
            {
                matched_fields.insert(target_field.id.clone(), (*target_field_name, current_field));
                matched_current_field_ids.insert(current_field.id.clone());
                field_adoptions.push((
                    (*target_field_name).clone(),
                    current_field.id.clone(),
                    target_field.id.clone(),
                ));
            }
        }
    }
    for (field, from_id, to_id) in field_adoptions {
        changes.push(SchemaChange::new(
            ChangeClass::Additive,
            SchemaChangeKind::AdoptFieldId {
                entity: target_entity_name.to_string(),
                field,
                from_id,
                to_id,
            },
        ));
    }

    for target_field_name in target_field_names {
        let target_field = &target_entity.fields[target_field_name];
        if let Some((current_field_name, current_field)) = matched_fields.get(&target_field.id) {
            if *current_field_name != target_field_name {
                changes.push(SchemaChange::new(
                    ChangeClass::Additive,
                    SchemaChangeKind::RenameField {
                        entity: target_entity_name.to_string(),
                        from: (*current_field_name).clone(),
                        to: target_field_name.clone(),
                    },
                ));
            }
            for (class, change, transformation) in field_changes(current_field, target_field) {
                let mut schema_change = SchemaChange::new(
                    class,
                    SchemaChangeKind::AlterField {
                        entity: target_entity_name.to_string(),
                        field: target_field_name.clone(),
                        change,
                    },
                );
                if let Some(transformation) = transformation {
                    schema_change = schema_change.with_transformation(transformation);
                }
                changes.push(schema_change);
            }
        } else if target_field.is_materialized_computed() {
            changes.push(SchemaChange::backfill(
                SchemaChangeKind::AddField {
                    entity: target_entity_name.to_string(),
                    field: target_field_name.clone(),
                },
                BackfillTransformation::FillNulls,
            ));
        } else if !target_field.required || target_field.default.is_some() {
            changes.push(SchemaChange::new(
                ChangeClass::Additive,
                SchemaChangeKind::AddField {
                    entity: target_entity_name.to_string(),
                    field: target_field_name.clone(),
                },
            ));
        } else {
            let key = format!("{target_entity_name}.{target_field_name}");
            let transformation = match backfills.get(&key) {
                Some(value) => BackfillTransformation::FillWith(value.clone()),
                None => BackfillTransformation::FillNulls,
            };
            changes.push(SchemaChange::backfill(
                SchemaChangeKind::AddField {
                    entity: target_entity_name.to_string(),
                    field: target_field_name.clone(),
                },
                transformation,
            ));
        }
    }

    let mut dropped_field_names: Vec<&String> = current_entity
        .fields
        .iter()
        .filter(|(_, field)| {
            field.has_physical_column() && !matched_current_field_ids.contains(&field.id)
        })
        .map(|(name, _)| name)
        .collect();
    dropped_field_names.sort();
    for field_name in dropped_field_names {
        changes.push(SchemaChange::new(
            ChangeClass::Destructive,
            SchemaChangeKind::DropField {
                entity: target_entity_name.to_string(),
                field: field_name.clone(),
            },
        ));
    }

    changes
}

fn field_changes(
    current: &FieldModel,
    target: &FieldModel,
) -> Vec<(ChangeClass, FieldChange, Option<BackfillTransformation>)> {
    let mut changes = Vec::new();
    if current.field_type != target.field_type {
        let safe = is_safe_type_conversion(current.field_type, target.field_type);
        let class = if safe {
            ChangeClass::Backfill
        } else {
            ChangeClass::Destructive
        };
        let transformation = safe.then_some(BackfillTransformation::Convert {
            from: current.field_type,
            to: target.field_type,
        });
        changes.push((
            class,
            FieldChange::Type {
                from: current.field_type,
                to: target.field_type,
            },
            transformation,
        ));
    }
    if current.required != target.required {
        let (class, transformation) = if current.required && !target.required {
            (ChangeClass::Additive, None)
        } else {
            (
                ChangeClass::Backfill,
                Some(BackfillTransformation::FillNulls),
            )
        };
        changes.push((
            class,
            FieldChange::Required {
                from: current.required,
                to: target.required,
            },
            transformation,
        ));
    }
    if current.unique != target.unique {
        changes.push((
            ChangeClass::Backfill,
            FieldChange::Unique {
                from: current.unique,
                to: target.unique,
            },
            Some(BackfillTransformation::Validate),
        ));
    }
    if current.values != target.values {
        changes.push((
            ChangeClass::Backfill,
            FieldChange::Values {
                from: current.values.clone(),
                to: target.values.clone(),
            },
            Some(BackfillTransformation::RebuildConstraint),
        ));
    }
    if current.target != target.target {
        changes.push((
            ChangeClass::Backfill,
            FieldChange::Target {
                from: current.target.clone(),
                to: target.target.clone(),
            },
            Some(BackfillTransformation::RebuildConstraint),
        ));
    }
    if current.default != target.default {
        changes.push((
            ChangeClass::Additive,
            FieldChange::Default {
                from: current.default.clone(),
                to: target.default.clone(),
            },
            None,
        ));
    }
    changes
}
