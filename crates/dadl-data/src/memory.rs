use crate::capabilities::{ChangeClass, FilterOperator, IsolationLevel, StorageCapabilities};
use crate::error::{ConstraintKind, DataError};
use crate::expression::{
    MaterializedFieldValues, build_computed_runtimes, compile_policy_condition,
    computed_values_for_record, evaluate_materialized_fields,
    evaluate_materialized_fields_for_records, evaluate_policy_condition,
};
use crate::port::StoragePort;
use crate::query::{ComparisonOperator, Filter, Page, PageRequest, Query, SortDirection};
use crate::record::{
    DataValue, NewRecord, Record, RecordId, RecordPatch, compare_values, is_valid_decimal_literal,
};
use crate::schema::{
    ApplyOptions, BackfillTransformation, FieldChange, MigrationRecord, MigrationStatus,
    SchemaChange, SchemaChangeKind, SchemaPlan, SchemaState,
};
use crate::workflow::{NewWorkflowAuditEntry, WorkflowAuditEntry};
use async_trait::async_trait;
use dadl_model::{ApplicationModel, DefaultValue, EntityModel, FieldModel, FieldType};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

#[derive(Debug, Clone, Default)]
struct State {
    model: Option<ApplicationModel>,
    tables: BTreeMap<String, BTreeMap<Uuid, Record>>,
    migrations: Vec<MigrationRecord>,
    workflow_audit: Vec<WorkflowAuditEntry>,
    revoked_tokens: BTreeSet<String>,
}

/// In-memory conformance adapter implementing the logical storage port.
#[derive(Debug, Default)]
pub struct InMemoryStorage {
    committed: State,
    transaction: Option<State>,
}

impl InMemoryStorage {
    pub fn new() -> Self {
        Self::default()
    }

    fn read_state(&self) -> &State {
        self.transaction.as_ref().unwrap_or(&self.committed)
    }

    fn mutation_state(&mut self) -> Result<&mut State, DataError> {
        self.transaction
            .as_mut()
            .ok_or_else(|| DataError::adapter_failure("mutations require an active transaction"))
    }
}

#[async_trait]
impl StoragePort for InMemoryStorage {
    fn provider_ids(&self) -> &'static [&'static str] {
        &["storage:memory"]
    }

    fn capabilities(&self) -> StorageCapabilities {
        let filter_operators = BTreeSet::from([
            FilterOperator::Eq,
            FilterOperator::Ne,
            FilterOperator::Lt,
            FilterOperator::Lte,
            FilterOperator::Gt,
            FilterOperator::Gte,
            FilterOperator::In,
            FilterOperator::IsNull,
        ]);
        let isolation_levels = BTreeSet::from([IsolationLevel::Serializable]);
        let schema_change_classes = BTreeSet::from([
            ChangeClass::Additive,
            ChangeClass::Backfill,
            ChangeClass::Destructive,
        ]);
        StorageCapabilities {
            transactions: true,
            isolation_levels,
            transactional_ddl: true,
            json_extension: true,
            filter_operators,
            sort: true,
            pagination: true,
            optimistic_concurrency: true,
            schema_change_classes,
            materialized_computed_fields: true,
        }
    }

    async fn schema_state(&self) -> Result<SchemaState, DataError> {
        Ok(SchemaState {
            active_model: self.committed.model.clone(),
            migrations: self.committed.migrations.clone(),
        })
    }

    async fn apply_schema_plan(
        &mut self,
        plan: SchemaPlan,
        options: ApplyOptions,
    ) -> Result<MigrationRecord, DataError> {
        if self.transaction.is_some() {
            return Err(DataError::schema_conflict(
                "schema cannot change while a transaction is open",
            ));
        }
        self.capabilities()
            .require_materialized_computed_fields(&plan.target_model)?;

        match apply_plan_inner(&self.committed, &plan, options) {
            Ok((next_state, record)) => {
                self.committed = next_state;
                Ok(record)
            }
            Err(error) => {
                self.committed
                    .migrations
                    .push(failed_migration(&plan, error.to_string()));
                Err(error)
            }
        }
    }

    async fn begin_transaction(&mut self) -> Result<(), DataError> {
        if self.transaction.is_some() {
            return Err(DataError::unsupported("nested transactions"));
        }
        self.transaction = Some(self.committed.clone());
        Ok(())
    }

    async fn commit_transaction(&mut self) -> Result<(), DataError> {
        let transaction = self
            .transaction
            .take()
            .ok_or_else(|| DataError::adapter_failure("no active transaction to commit"))?;
        self.committed = transaction;
        Ok(())
    }

    async fn rollback_transaction(&mut self) -> Result<(), DataError> {
        if self.transaction.take().is_some() {
            Ok(())
        } else {
            Err(DataError::adapter_failure(
                "no active transaction to roll back",
            ))
        }
    }

    async fn insert(&mut self, entity: &str, record: NewRecord) -> Result<Record, DataError> {
        let state = self.mutation_state()?;
        let model = active_model(state)?;
        let entity_model =
            model
                .entities
                .get(entity)
                .cloned()
                .ok_or_else(|| DataError::NotFound {
                    entity: entity.to_string(),
                    id: None,
                })?;

        reject_unknown_fields(entity, &entity_model, &record.fields)?;

        let mut fields = BTreeMap::new();
        for (name, field_model) in &entity_model.fields {
            if !field_model.has_physical_column() {
                continue;
            }
            let value = match record.fields.get(name) {
                Some(value) => value.clone(),
                None if field_model.is_materialized_computed() => DataValue::Null,
                None => {
                    default_value_for_field(entity, name, field_model)?.unwrap_or(DataValue::Null)
                }
            };
            fields.insert(name.clone(), value);
        }
        validate_record_fields(entity, &entity_model, &fields)?;
        check_unique(&state.tables, entity, &entity_model, &fields, None)?;
        check_references(&state.tables, &entity_model, &fields)?;

        let id = Uuid::new_v4();
        let stored = Record {
            id,
            version: 1,
            extra: record.extra,
            fields,
        };
        let table = state
            .tables
            .get_mut(entity)
            .ok_or_else(|| DataError::schema_conflict(format!("missing table for `{entity}`")))?;
        table.insert(id, stored);
        refresh_materialized_fields_for(
            &model,
            &mut state.tables,
            &BTreeSet::from([(entity.to_string(), id)]),
        )?;
        state
            .tables
            .get(entity)
            .and_then(|table| table.get(&id))
            .cloned()
            .ok_or_else(|| DataError::adapter_failure("inserted record disappeared"))
    }

    async fn get(&mut self, entity: &str, id: RecordId) -> Result<Option<Record>, DataError> {
        let state = self.read_state();
        let model = active_model(state)?;
        if !model.entities.contains_key(entity) {
            return Err(DataError::NotFound {
                entity: entity.to_string(),
                id: Some(id),
            });
        }
        Ok(state
            .tables
            .get(entity)
            .and_then(|table| table.get(&id))
            .cloned())
    }

    async fn update(
        &mut self,
        entity: &str,
        id: RecordId,
        expected_version: i64,
        patch: RecordPatch,
    ) -> Result<Record, DataError> {
        let state = self.mutation_state()?;
        let model = active_model(state)?;
        let entity_model =
            model
                .entities
                .get(entity)
                .cloned()
                .ok_or_else(|| DataError::NotFound {
                    entity: entity.to_string(),
                    id: Some(id),
                })?;
        reject_unknown_fields(entity, &entity_model, &patch.fields)?;

        let existing = state
            .tables
            .get(entity)
            .and_then(|table| table.get(&id))
            .cloned()
            .ok_or_else(|| DataError::NotFound {
                entity: entity.to_string(),
                id: Some(id),
            })?;
        if existing.version != expected_version {
            return Err(DataError::ConcurrencyConflict {
                entity: entity.to_string(),
                id,
                expected_version,
                actual_version: Some(existing.version),
            });
        }

        let mut fields = existing.fields.clone();
        for (name, value) in patch.fields {
            fields.insert(name, value);
        }
        for (name, field_model) in &entity_model.fields {
            if field_model.has_physical_column() {
                fields.entry(name.clone()).or_insert(DataValue::Null);
            }
        }
        validate_record_fields(entity, &entity_model, &fields)?;
        check_unique(&state.tables, entity, &entity_model, &fields, Some(id))?;
        check_references(&state.tables, &entity_model, &fields)?;

        let updated = Record {
            id,
            version: existing.version + 1,
            extra: patch.extra.unwrap_or(existing.extra),
            fields,
        };
        let table = state
            .tables
            .get_mut(entity)
            .ok_or_else(|| DataError::schema_conflict(format!("missing table for `{entity}`")))?;
        table.insert(id, updated);
        refresh_materialized_fields_for(
            &model,
            &mut state.tables,
            &BTreeSet::from([(entity.to_string(), id)]),
        )?;
        state
            .tables
            .get(entity)
            .and_then(|table| table.get(&id))
            .cloned()
            .ok_or_else(|| DataError::adapter_failure("updated record disappeared"))
    }

    async fn delete(
        &mut self,
        entity: &str,
        id: RecordId,
        expected_version: i64,
    ) -> Result<(), DataError> {
        let state = self.mutation_state()?;
        let model = active_model(state)?;
        let entity_model =
            model
                .entities
                .get(entity)
                .cloned()
                .ok_or_else(|| DataError::NotFound {
                    entity: entity.to_string(),
                    id: Some(id),
                })?;
        let _ = entity_model;
        let existing = state
            .tables
            .get(entity)
            .and_then(|table| table.get(&id))
            .cloned()
            .ok_or_else(|| DataError::NotFound {
                entity: entity.to_string(),
                id: Some(id),
            })?;
        if existing.version != expected_version {
            return Err(DataError::ConcurrencyConflict {
                entity: entity.to_string(),
                id,
                expected_version,
                actual_version: Some(existing.version),
            });
        }
        check_delete_references(&state.tables, &model, entity, id)?;
        let table = state
            .tables
            .get_mut(entity)
            .ok_or_else(|| DataError::schema_conflict(format!("missing table for `{entity}`")))?;
        table.remove(&id);
        Ok(())
    }

    async fn query(&mut self, entity: &str, query: &Query) -> Result<Page<Record>, DataError> {
        let state = self.read_state();
        let model = active_model(state)?;
        let entity_model = model
            .entities
            .get(entity)
            .ok_or_else(|| DataError::invalid_query(format!("unknown entity `{entity}`")))?;
        let capabilities = self.capabilities();
        validate_query(entity_model, query, &capabilities)?;
        let runtimes = if entity_model
            .fields
            .values()
            .any(|field| field.is_computed())
        {
            build_computed_runtimes(&model)?
        } else {
            BTreeMap::new()
        };
        let policy_compiled = query
            .policy
            .as_ref()
            .map(|policy| compile_policy_condition(&model, entity, policy))
            .transpose()?;
        let has_computed = !runtimes.is_empty();

        let mut records = Vec::new();
        for record in state
            .tables
            .get(entity)
            .into_iter()
            .flat_map(|table| table.values())
        {
            if let (Some(policy), Some(compiled)) = (&query.policy, &policy_compiled)
                && !evaluate_policy_condition(
                    &model,
                    &state.tables,
                    entity,
                    record,
                    policy,
                    compiled,
                )
            {
                continue;
            }
            let computed = if has_computed {
                computed_values_for_record(&model, &state.tables, &runtimes, entity, record)?
            } else {
                BTreeMap::new()
            };
            if query
                .filter
                .as_ref()
                .is_some_and(|filter| !evaluate_filter(record, &computed, filter))
            {
                continue;
            }
            records.push((record.clone(), computed));
        }
        sort_records(&mut records, &query.sort);
        let total = records.len();
        let start = (query.page.offset as usize).min(total);
        let end = start.saturating_add(query.page.limit as usize).min(total);
        let items = records[start..end]
            .iter()
            .map(|(record, _)| {
                let mut record = record.clone();
                if let Some(projection) = &query.projection {
                    record
                        .fields
                        .retain(|name, _| projection.iter().any(|field| field == name));
                }
                record
            })
            .collect();
        Ok(Page {
            items,
            total,
            limit: query.page.limit,
            offset: query.page.offset,
        })
    }

    async fn append_workflow_audit(
        &mut self,
        entry: NewWorkflowAuditEntry,
    ) -> Result<WorkflowAuditEntry, DataError> {
        let state = self.mutation_state()?;
        let model = active_model(state)?;
        if !model.entities.contains_key(&entry.entity) {
            return Err(DataError::NotFound {
                entity: entry.entity,
                id: None,
            });
        }
        if !state
            .tables
            .get(&entry.entity)
            .is_some_and(|table| table.contains_key(&entry.record_id))
        {
            return Err(DataError::NotFound {
                entity: entry.entity,
                id: Some(entry.record_id),
            });
        }
        let id = state
            .workflow_audit
            .last()
            .map(|entry| entry.id + 1)
            .unwrap_or(1);
        let audit = WorkflowAuditEntry {
            id,
            entity: entry.entity,
            record_id: entry.record_id,
            from_state: entry.from_state,
            to_state: entry.to_state,
            actor_id: entry.actor_id,
            actor_role: entry.actor_role,
            occurred_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        };
        state.workflow_audit.push(audit.clone());
        Ok(audit)
    }

    async fn workflow_history(
        &mut self,
        entity: &str,
        record_id: RecordId,
        page: crate::query::PageRequest,
    ) -> Result<Page<WorkflowAuditEntry>, DataError> {
        let state = self.read_state();
        let model = active_model(state)?;
        if !model.entities.contains_key(entity) {
            return Err(DataError::NotFound {
                entity: entity.to_string(),
                id: None,
            });
        }
        if !state
            .tables
            .get(entity)
            .is_some_and(|table| table.contains_key(&record_id))
        {
            return Err(DataError::NotFound {
                entity: entity.to_string(),
                id: Some(record_id),
            });
        }
        let entries: Vec<WorkflowAuditEntry> = state
            .workflow_audit
            .iter()
            .filter(|entry| entry.entity == entity && entry.record_id == record_id)
            .cloned()
            .collect();
        let total = entries.len();
        let start = (page.offset as usize).min(total);
        let end = start.saturating_add(page.limit as usize).min(total);
        Ok(Page {
            items: entries[start..end].to_vec(),
            total,
            limit: page.limit,
            offset: page.offset,
        })
    }

    async fn prune_workflow_audit(&mut self, older_than_days: u32) -> Result<usize, DataError> {
        let state = self.mutation_state()?;
        let cutoff = chrono::Utc::now() - chrono::Duration::days(i64::from(older_than_days));
        let before = state.workflow_audit.len();
        state.workflow_audit.retain(|entry| {
            chrono::DateTime::parse_from_rfc3339(&entry.occurred_at)
                .map(|timestamp| timestamp.with_timezone(&chrono::Utc) >= cutoff)
                .unwrap_or(true)
        });
        Ok(before - state.workflow_audit.len())
    }

    async fn is_token_revoked(
        &mut self,
        token_hash: &str,
        token_id: Option<&str>,
    ) -> Result<bool, DataError> {
        let state = self.read_state();
        Ok(crate::port::revocation_keys(token_hash, token_id)
            .iter()
            .any(|key| state.revoked_tokens.contains(key)))
    }

    async fn revoke_token(
        &mut self,
        token_hash: &str,
        token_id: Option<&str>,
    ) -> Result<(), DataError> {
        let state = self.mutation_state()?;
        for key in crate::port::revocation_keys(token_hash, token_id) {
            state.revoked_tokens.insert(key);
        }
        Ok(())
    }
}

fn active_model(state: &State) -> Result<ApplicationModel, DataError> {
    state
        .model
        .clone()
        .ok_or_else(|| DataError::schema_conflict("no active schema"))
}

fn refresh_materialized_fields(
    model: &ApplicationModel,
    tables: &mut BTreeMap<String, BTreeMap<Uuid, Record>>,
) -> Result<(), DataError> {
    let computed = evaluate_materialized_fields(model, tables)?;
    apply_materialized_values(model, tables, computed)
}

fn refresh_materialized_fields_for(
    model: &ApplicationModel,
    tables: &mut BTreeMap<String, BTreeMap<Uuid, Record>>,
    seeds: &BTreeSet<(String, Uuid)>,
) -> Result<(), DataError> {
    let computed = evaluate_materialized_fields_for_records(model, tables, seeds)?;
    apply_materialized_values(model, tables, computed)
}

fn apply_materialized_values(
    model: &ApplicationModel,
    tables: &mut BTreeMap<String, BTreeMap<Uuid, Record>>,
    computed: MaterializedFieldValues,
) -> Result<(), DataError> {
    for ((entity, id), values) in computed {
        let Some(entity_model) = model.entities.get(&entity) else {
            continue;
        };
        let Some(record) = tables.get_mut(&entity).and_then(|table| table.get_mut(&id)) else {
            continue;
        };
        for (name, value) in values {
            if let Some(field_model) = entity_model.fields.get(&name) {
                validate_field_value(&entity, &name, field_model, &value)?;
            }
            record.fields.insert(name, value);
        }
    }
    Ok(())
}

fn failed_migration(plan: &SchemaPlan, message: String) -> MigrationRecord {
    MigrationRecord {
        from_version: plan.from_version,
        to_version: plan.to_version,
        plan_hash: plan.plan_hash.clone(),
        status: MigrationStatus::Failed,
        message: Some(message),
    }
}

fn apply_plan_inner(
    current: &State,
    plan: &SchemaPlan,
    options: ApplyOptions,
) -> Result<(State, MigrationRecord), DataError> {
    let current_version = current.model.as_ref().map(|model| model.version);
    if plan.from_version != current_version {
        return Err(DataError::MigrationRequired {
            message: format!(
                "plan from_version {plan_from:?} does not match active version {current_version:?}",
                plan_from = plan.from_version
            ),
        });
    }
    if plan.to_version != plan.target_model.version {
        return Err(DataError::schema_conflict(
            "plan to_version must match target model version",
        ));
    }
    let has_destructive = plan
        .changes
        .iter()
        .any(|change| change.class == ChangeClass::Destructive);
    if has_destructive && !options.allow_destructive {
        return Err(DataError::MigrationRequired {
            message: "destructive schema changes require explicit opt-in".to_string(),
        });
    }

    let mut next = current.clone();
    for change in &plan.changes {
        if !class_matches_change(change) {
            return Err(DataError::schema_conflict(format!(
                "change class {:?} does not match {:?}",
                change.class, change.kind
            )));
        }
        match &change.kind {
            SchemaChangeKind::CreateEntity { entity } => {
                if !plan.target_model.entities.contains_key(entity) {
                    return Err(DataError::schema_conflict(format!(
                        "target model does not declare entity `{entity}`"
                    )));
                }
                if next.tables.contains_key(entity) {
                    return Err(DataError::schema_conflict(format!(
                        "table for entity `{entity}` already exists"
                    )));
                }
                next.tables.insert(entity.clone(), BTreeMap::new());
            }
            SchemaChangeKind::AddField { entity, field } => {
                let field_model = plan
                    .target_model
                    .entities
                    .get(entity)
                    .and_then(|entity_model| entity_model.fields.get(field))
                    .ok_or_else(|| {
                        DataError::schema_conflict(format!(
                            "target model does not declare field `{entity}.{field}`"
                        ))
                    })?;
                if !field_model.has_physical_column() {
                    return Err(DataError::schema_conflict(format!(
                        "computed field `{entity}.{field}` has no physical column"
                    )));
                }
                let default = default_value_for_field(entity, field, field_model)?;
                let fill_value = match change.class {
                    ChangeClass::Additive => {
                        if field_model.required
                            && default.is_none()
                            && next
                                .tables
                                .get(entity)
                                .is_some_and(|table| !table.is_empty())
                        {
                            return Err(DataError::schema_conflict(format!(
                                "adding required field `{entity}.{field}` without default requires backfill"
                            )));
                        }
                        default.clone()
                    }
                    ChangeClass::Backfill => match &change.transformation {
                        Some(BackfillTransformation::FillWith(value)) => Some(value.clone()),
                        Some(BackfillTransformation::FillNulls) | None => default.clone(),
                        Some(_) => {
                            return Err(DataError::schema_conflict(format!(
                                "unsupported backfill transformation for `{entity}.{field}`"
                            )));
                        }
                    },
                    ChangeClass::Destructive => {
                        return Err(DataError::schema_conflict(format!(
                            "destructive AddField for `{entity}.{field}`"
                        )));
                    }
                };
                if let Some(value) = &fill_value {
                    if field_model.required && value.is_null() {
                        return Err(DataError::constraint(
                            ConstraintKind::NotNull,
                            format!("field `{entity}.{field}` is required"),
                        ));
                    }
                    validate_field_value(entity, field, field_model, value)?;
                }
                {
                    let table = next.tables.get_mut(entity).ok_or_else(|| {
                        DataError::schema_conflict(format!("missing table for entity `{entity}`"))
                    })?;
                    for record in table.values_mut() {
                        record
                            .fields
                            .insert(field.clone(), fill_value.clone().unwrap_or(DataValue::Null));
                    }
                }
                validate_existing_field_values(&next.tables, entity, field, field_model)?;
                if field_model.unique {
                    validate_unique_values(&next.tables, entity, field)?;
                }
                if field_model.field_type == FieldType::Reference {
                    validate_reference_values(&next.tables, entity, field, field_model)?;
                }
            }
            SchemaChangeKind::DropField { entity, field } => {
                let table = next.tables.get_mut(entity).ok_or_else(|| {
                    DataError::schema_conflict(format!("missing table for entity `{entity}`"))
                })?;
                for record in table.values_mut() {
                    record.fields.remove(field);
                }
            }
            SchemaChangeKind::DropEntity { entity } => {
                if next.tables.remove(entity).is_none() {
                    return Err(DataError::schema_conflict(format!(
                        "missing table for entity `{entity}`"
                    )));
                }
            }
            SchemaChangeKind::RenameEntity { from, to } => {
                if !plan.target_model.entities.contains_key(to) {
                    return Err(DataError::schema_conflict(format!(
                        "target model does not declare entity `{to}`"
                    )));
                }
                let table = next.tables.remove(from).ok_or_else(|| {
                    DataError::schema_conflict(format!("missing table for entity `{from}`"))
                })?;
                if next.tables.contains_key(to) {
                    return Err(DataError::schema_conflict(format!(
                        "table for entity `{to}` already exists"
                    )));
                }
                next.tables.insert(to.clone(), table);
            }
            SchemaChangeKind::RenameField { entity, from, to } => {
                let target_field = plan
                    .target_model
                    .entities
                    .get(entity)
                    .and_then(|entity_model| entity_model.fields.get(to));
                match target_field {
                    None => {
                        return Err(DataError::schema_conflict(format!(
                            "target model does not declare field `{entity}.{to}`"
                        )));
                    }
                    Some(field) if !field.has_physical_column() => {
                        return Err(DataError::schema_conflict(format!(
                            "computed field `{entity}.{to}` has no physical column"
                        )));
                    }
                    Some(_) => {}
                }
                let table = next.tables.get_mut(entity).ok_or_else(|| {
                    DataError::schema_conflict(format!("missing table for entity `{entity}`"))
                })?;
                for record in table.values_mut() {
                    let value = record.fields.remove(from).ok_or_else(|| {
                        DataError::schema_conflict(format!(
                            "record is missing field `{entity}.{from}` during rename"
                        ))
                    })?;
                    record.fields.insert(to.clone(), value);
                }
            }
            SchemaChangeKind::AdoptEntityId { .. } | SchemaChangeKind::AdoptFieldId { .. } => {}
            SchemaChangeKind::AlterField {
                entity,
                field,
                change: field_change,
            } => {
                let field_model = plan
                    .target_model
                    .entities
                    .get(entity)
                    .and_then(|entity_model| entity_model.fields.get(field))
                    .ok_or_else(|| {
                        DataError::schema_conflict(format!(
                            "target model does not declare field `{entity}.{field}`"
                        ))
                    })?;
                if !field_model.has_physical_column() {
                    return Err(DataError::schema_conflict(format!(
                        "computed field `{entity}.{field}` has no physical column"
                    )));
                }
                match field_change {
                    FieldChange::Default { .. } => {}
                    FieldChange::Required {
                        from: true,
                        to: false,
                    } => {}
                    FieldChange::Type { from, to } => {
                        if field_model.is_materialized_computed() {
                            let table = next.tables.get_mut(entity).ok_or_else(|| {
                                DataError::schema_conflict(format!(
                                    "missing table for entity `{entity}`"
                                ))
                            })?;
                            for record in table.values_mut() {
                                record.fields.insert(field.clone(), DataValue::Null);
                            }
                        } else if change.class == ChangeClass::Destructive {
                            let table = next.tables.get_mut(entity).ok_or_else(|| {
                                DataError::schema_conflict(format!(
                                    "missing table for entity `{entity}`"
                                ))
                            })?;
                            let default = default_value_for_field(entity, field, field_model)?;
                            for record in table.values_mut() {
                                record.fields.insert(
                                    field.clone(),
                                    default.clone().unwrap_or(DataValue::Null),
                                );
                            }
                        } else if change.class == ChangeClass::Backfill {
                            let table = next.tables.get_mut(entity).ok_or_else(|| {
                                DataError::schema_conflict(format!(
                                    "missing table for entity `{entity}`"
                                ))
                            })?;
                            for record in table.values_mut() {
                                let current =
                                    record.fields.get(field).cloned().unwrap_or(DataValue::Null);
                                let converted = convert_backfill_value(
                                    entity,
                                    field,
                                    field_model,
                                    *from,
                                    *to,
                                    &current,
                                )?;
                                record.fields.insert(field.clone(), converted);
                            }
                        } else {
                            return Err(DataError::schema_conflict(format!(
                                "unsupported type alteration class {:?}",
                                change.class
                            )));
                        }
                    }
                    FieldChange::Required {
                        from: false,
                        to: true,
                    } => {
                        let default = default_value_for_field(entity, field, field_model)?;
                        {
                            let table = next.tables.get_mut(entity).ok_or_else(|| {
                                DataError::schema_conflict(format!(
                                    "missing table for entity `{entity}`"
                                ))
                            })?;
                            for record in table.values_mut() {
                                let needs_fill =
                                    record.fields.get(field).is_none_or(DataValue::is_null);
                                if needs_fill {
                                    record.fields.insert(
                                        field.clone(),
                                        default.clone().unwrap_or(DataValue::Null),
                                    );
                                }
                            }
                        }
                        validate_existing_field_values(&next.tables, entity, field, field_model)?;
                    }
                    FieldChange::Required { .. } => {}
                    FieldChange::Unique {
                        from: false,
                        to: true,
                    } => {
                        validate_unique_values(&next.tables, entity, field)?;
                    }
                    FieldChange::Unique { .. } => {}
                    FieldChange::Values { .. } => {
                        validate_existing_field_values(&next.tables, entity, field, field_model)?;
                    }
                    FieldChange::Target { .. } => {
                        validate_reference_values(&next.tables, entity, field, field_model)?;
                    }
                }
            }
        }
    }

    for entity in plan.target_model.entities.keys() {
        if !next.tables.contains_key(entity) {
            return Err(DataError::schema_conflict(format!(
                "plan does not create table for entity `{entity}`"
            )));
        }
    }
    for entity in next.tables.keys() {
        if !plan.target_model.entities.contains_key(entity) {
            return Err(DataError::schema_conflict(format!(
                "plan leaves table for removed entity `{entity}`"
            )));
        }
    }
    for (entity, table) in &next.tables {
        let entity_model = &plan.target_model.entities[entity];
        for record in table.values() {
            for field in record.fields.keys() {
                if !entity_model.fields.contains_key(field) {
                    return Err(DataError::schema_conflict(format!(
                        "plan leaves field `{entity}.{field}` in stored records"
                    )));
                }
            }
        }
    }

    refresh_materialized_fields(&plan.target_model, &mut next.tables)?;
    next.model = Some(plan.target_model.clone());
    let record = MigrationRecord {
        from_version: plan.from_version,
        to_version: plan.to_version,
        plan_hash: plan.plan_hash.clone(),
        status: MigrationStatus::Applied,
        message: None,
    };
    next.migrations.push(record.clone());
    Ok((next, record))
}

fn class_matches_change(change: &SchemaChange) -> bool {
    match &change.kind {
        SchemaChangeKind::CreateEntity { .. }
        | SchemaChangeKind::RenameEntity { .. }
        | SchemaChangeKind::RenameField { .. }
        | SchemaChangeKind::AdoptEntityId { .. }
        | SchemaChangeKind::AdoptFieldId { .. } => change.class == ChangeClass::Additive,
        SchemaChangeKind::AddField { .. } => {
            change.class == ChangeClass::Additive || change.class == ChangeClass::Backfill
        }
        SchemaChangeKind::DropField { .. } | SchemaChangeKind::DropEntity { .. } => {
            change.class == ChangeClass::Destructive
        }
        SchemaChangeKind::AlterField {
            change: field_change,
            ..
        } => match field_change {
            FieldChange::Default { .. } => change.class == ChangeClass::Additive,
            FieldChange::Required {
                from: true,
                to: false,
            } => change.class == ChangeClass::Additive,
            FieldChange::Required { .. } => change.class == ChangeClass::Backfill,
            FieldChange::Type { .. } => {
                change.class == ChangeClass::Backfill || change.class == ChangeClass::Destructive
            }
            FieldChange::Unique { .. }
            | FieldChange::Values { .. }
            | FieldChange::Target { .. } => change.class == ChangeClass::Backfill,
        },
    }
}

fn validate_existing_field_values(
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    entity: &str,
    field: &str,
    field_model: &FieldModel,
) -> Result<(), DataError> {
    let table = tables.get(entity).ok_or_else(|| {
        DataError::schema_conflict(format!("missing table for entity `{entity}`"))
    })?;
    for record in table.values() {
        let value = record.fields.get(field).unwrap_or(&DataValue::Null);
        if field_model.required && value.is_null() {
            return Err(DataError::constraint(
                ConstraintKind::NotNull,
                format!("field `{entity}.{field}` is required"),
            ));
        }
        validate_field_value(entity, field, field_model, value)?;
    }
    Ok(())
}

fn validate_unique_values(
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    entity: &str,
    field: &str,
) -> Result<(), DataError> {
    let table = tables.get(entity).ok_or_else(|| {
        DataError::schema_conflict(format!("missing table for entity `{entity}`"))
    })?;
    let mut seen = Vec::new();
    for record in table.values() {
        let Some(value) = record.fields.get(field) else {
            continue;
        };
        if value.is_null() {
            continue;
        }
        if seen.contains(value) {
            return Err(DataError::constraint(
                ConstraintKind::Unique,
                format!("duplicate value for unique field `{entity}.{field}`"),
            ));
        }
        seen.push(value.clone());
    }
    Ok(())
}

fn validate_reference_values(
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    entity: &str,
    field: &str,
    field_model: &FieldModel,
) -> Result<(), DataError> {
    let table = tables.get(entity).ok_or_else(|| {
        DataError::schema_conflict(format!("missing table for entity `{entity}`"))
    })?;
    let target_name = field_model.target.as_deref().ok_or_else(|| {
        DataError::schema_conflict(format!("reference field `{entity}.{field}` has no target"))
    })?;
    let target_table = tables.get(target_name);
    for record in table.values() {
        match record.fields.get(field) {
            None | Some(DataValue::Null) => {}
            Some(DataValue::Uuid(id)) => {
                if !target_table.is_some_and(|target| target.contains_key(id)) {
                    return Err(DataError::constraint(
                        ConstraintKind::ForeignKey,
                        format!(
                            "reference field `{entity}.{field}` points to missing `{target_name}` record"
                        ),
                    ));
                }
            }
            Some(_) => {
                return Err(DataError::constraint(
                    ConstraintKind::Check,
                    format!("reference field `{entity}.{field}` must contain UUID values"),
                ));
            }
        }
    }
    Ok(())
}

fn convert_backfill_value(
    entity: &str,
    field: &str,
    field_model: &FieldModel,
    from: FieldType,
    to: FieldType,
    value: &DataValue,
) -> Result<DataValue, DataError> {
    if value.is_null() {
        return Ok(DataValue::Null);
    }
    let converted = match (from, to) {
        (
            FieldType::String | FieldType::Email | FieldType::Text | FieldType::Enum,
            FieldType::String | FieldType::Email | FieldType::Text | FieldType::Enum,
        ) => match value {
            DataValue::String(value) => DataValue::String(value.clone()),
            _ => {
                return Err(DataError::constraint(
                    ConstraintKind::Check,
                    format!("field `{entity}.{field}` cannot convert non-string value"),
                ));
            }
        },
        (FieldType::Integer, FieldType::Decimal) => match value {
            DataValue::Integer(value) => DataValue::Decimal(value.to_string()),
            _ => {
                return Err(DataError::constraint(
                    ConstraintKind::Check,
                    format!("field `{entity}.{field}` cannot convert non-integer value"),
                ));
            }
        },
        (FieldType::Date, FieldType::Datetime) => match value {
            DataValue::Date(value) => DataValue::DateTime(format!("{value}T00:00:00Z")),
            _ => {
                return Err(DataError::constraint(
                    ConstraintKind::Check,
                    format!("field `{entity}.{field}` cannot convert non-date value"),
                ));
            }
        },
        _ => {
            return Err(DataError::schema_conflict(format!(
                "unsupported type conversion `{from:?}` -> `{to:?}` for `{entity}.{field}`"
            )));
        }
    };
    if field_model.required && converted.is_null() {
        return Err(DataError::constraint(
            ConstraintKind::NotNull,
            format!("field `{entity}.{field}` is required"),
        ));
    }
    validate_field_value(entity, field, field_model, &converted)?;
    Ok(converted)
}

fn reject_unknown_fields(
    entity: &str,
    entity_model: &EntityModel,
    fields: &BTreeMap<String, DataValue>,
) -> Result<(), DataError> {
    for field in fields.keys() {
        match entity_model.fields.get(field) {
            None => {
                return Err(DataError::schema_conflict(format!(
                    "unknown field `{field}` for entity `{entity}`"
                )));
            }
            Some(field_model) if field_model.is_computed() => {
                return Err(DataError::schema_conflict(format!(
                    "computed field `{field}` for entity `{entity}` cannot be written"
                )));
            }
            Some(_) => {}
        }
    }
    Ok(())
}

fn default_value_for_field(
    entity: &str,
    field: &str,
    field_model: &FieldModel,
) -> Result<Option<DataValue>, DataError> {
    let Some(default) = &field_model.default else {
        return Ok(None);
    };
    let value = match default {
        DefaultValue::Boolean(value) => DataValue::Boolean(*value),
        DefaultValue::Integer(value) => DataValue::Integer(*value),
        DefaultValue::Decimal(value) => DataValue::Decimal(value.clone()),
        DefaultValue::Date(value) => DataValue::Date(value.clone()),
        DefaultValue::DateTime(value) => DataValue::DateTime(value.clone()),
        DefaultValue::String(value) => match field_model.field_type {
            FieldType::Reference => DataValue::Uuid(Uuid::parse_str(value).map_err(|_| {
                DataError::schema_conflict(format!(
                    "reference default for `{entity}.{field}` is not a UUID"
                ))
            })?),
            _ => DataValue::String(value.clone()),
        },
    };
    Ok(Some(value))
}

fn validate_record_fields(
    entity: &str,
    entity_model: &EntityModel,
    fields: &BTreeMap<String, DataValue>,
) -> Result<(), DataError> {
    for field in fields.keys() {
        if !entity_model.fields.contains_key(field) {
            return Err(DataError::schema_conflict(format!(
                "unknown field `{field}` for entity `{entity}`"
            )));
        }
    }
    for (name, field_model) in &entity_model.fields {
        if field_model.is_computed() {
            continue;
        }
        let value = fields.get(name).unwrap_or(&DataValue::Null);
        if field_model.required && value.is_null() {
            return Err(DataError::constraint(
                ConstraintKind::NotNull,
                format!("field `{entity}.{name}` is required"),
            ));
        }
        validate_field_value(entity, name, field_model, value)?;
    }
    Ok(())
}

fn validate_field_value(
    entity: &str,
    field: &str,
    field_model: &FieldModel,
    value: &DataValue,
) -> Result<(), DataError> {
    if value.is_null() {
        return Ok(());
    }
    let type_ok = match field_model.field_type {
        FieldType::String | FieldType::Email | FieldType::Text => {
            matches!(value, DataValue::String(_))
        }
        FieldType::Enum => match value {
            DataValue::String(actual) => field_model
                .values
                .as_ref()
                .is_some_and(|values| values.contains(actual)),
            _ => false,
        },
        FieldType::Integer => matches!(value, DataValue::Integer(_)),
        FieldType::Decimal => {
            matches!(value, DataValue::Decimal(actual) if is_valid_decimal_literal(actual))
        }
        FieldType::Boolean => matches!(value, DataValue::Boolean(_)),
        FieldType::Date => matches!(value, DataValue::Date(_)),
        FieldType::Datetime => matches!(value, DataValue::DateTime(_)),
        FieldType::Reference => matches!(value, DataValue::Uuid(_)),
    };
    if !type_ok {
        let message =
            if field_model.field_type == FieldType::Enum && matches!(value, DataValue::String(_)) {
                format!("field `{entity}.{field}` has an undeclared enum value")
            } else {
                format!(
                    "field `{entity}.{field}` expected {:?}, got {}",
                    field_model.field_type,
                    value.kind_name()
                )
            };
        return Err(DataError::constraint(ConstraintKind::Check, message));
    }
    Ok(())
}

fn check_unique(
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    entity: &str,
    entity_model: &EntityModel,
    fields: &BTreeMap<String, DataValue>,
    exclude: Option<Uuid>,
) -> Result<(), DataError> {
    let Some(table) = tables.get(entity) else {
        return Ok(());
    };
    for (name, field_model) in &entity_model.fields {
        if field_model.is_computed() || !field_model.unique {
            continue;
        }
        let Some(value) = fields.get(name) else {
            continue;
        };
        if value.is_null() {
            continue;
        }
        let duplicate = table
            .iter()
            .any(|(id, record)| Some(*id) != exclude && record.fields.get(name) == Some(value));
        if duplicate {
            return Err(DataError::constraint(
                ConstraintKind::Unique,
                format!("duplicate value for unique field `{entity}.{name}`"),
            ));
        }
    }
    Ok(())
}

fn check_references(
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    entity_model: &EntityModel,
    fields: &BTreeMap<String, DataValue>,
) -> Result<(), DataError> {
    for (name, field_model) in &entity_model.fields {
        if field_model.is_computed() || field_model.field_type != FieldType::Reference {
            continue;
        }
        let Some(DataValue::Uuid(target_id)) = fields.get(name) else {
            continue;
        };
        let target = field_model.target.as_deref().ok_or_else(|| {
            DataError::schema_conflict(format!("reference field `{name}` has no target"))
        })?;
        let exists = tables
            .get(target)
            .is_some_and(|table| table.contains_key(target_id));
        if !exists {
            return Err(DataError::constraint(
                ConstraintKind::ForeignKey,
                format!("reference field `{name}` points to missing `{target}` record"),
            ));
        }
    }
    Ok(())
}

fn check_delete_references(
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    model: &ApplicationModel,
    deleted_entity: &str,
    deleted_id: Uuid,
) -> Result<(), DataError> {
    for (other_entity, entity_model) in &model.entities {
        let Some(table) = tables.get(other_entity) else {
            continue;
        };
        for (field_name, field_model) in &entity_model.fields {
            if field_model.is_computed()
                || field_model.field_type != FieldType::Reference
                || field_model.target.as_deref() != Some(deleted_entity)
            {
                continue;
            }
            let referenced = table.values().any(|record| {
                matches!(
                    record.fields.get(field_name),
                    Some(DataValue::Uuid(id)) if *id == deleted_id
                )
            });
            if referenced {
                return Err(DataError::constraint(
                    ConstraintKind::ForeignKey,
                    format!(
                        "record `{other_entity}.{field_name}` still references deleted `{deleted_entity}` record"
                    ),
                ));
            }
        }
    }
    Ok(())
}

fn validate_query(
    entity_model: &EntityModel,
    query: &Query,
    capabilities: &StorageCapabilities,
) -> Result<(), DataError> {
    if query.page.limit == 0 || query.page.limit > PageRequest::MAX_LIMIT {
        return Err(DataError::invalid_query(format!(
            "page limit must be between 1 and {}",
            PageRequest::MAX_LIMIT
        )));
    }
    if let Some(filter) = &query.filter {
        validate_filter(entity_model, filter, capabilities)?;
    }
    for sort in &query.sort {
        query_field_model(entity_model, &sort.field)?;
    }
    if let Some(projection) = &query.projection {
        for field in projection {
            let field_model = query_field_model(entity_model, field)?;
            if field_model.is_computed() {
                return Err(DataError::invalid_query(format!(
                    "projection field `{field}` is computed and has no stored column"
                )));
            }
        }
    }
    Ok(())
}

fn query_field_model<'a>(
    entity_model: &'a EntityModel,
    field: &str,
) -> Result<&'a FieldModel, DataError> {
    entity_model
        .fields
        .get(field)
        .ok_or_else(|| DataError::invalid_query(format!("unknown query field `{field}`")))
}

fn validate_filter(
    entity_model: &EntityModel,
    filter: &Filter,
    capabilities: &StorageCapabilities,
) -> Result<(), DataError> {
    match filter {
        Filter::Compare {
            field,
            operator,
            value,
        } => {
            let field_model = query_field_model(entity_model, field)?;
            let filter_operator = operator.filter_operator();
            if !capabilities.filter_operators.contains(&filter_operator) {
                return Err(DataError::invalid_query(format!(
                    "unsupported filter operator {filter_operator:?}"
                )));
            }
            if operator.is_ordering()
                && matches!(
                    field_model.field_type,
                    FieldType::Boolean | FieldType::Reference
                )
            {
                return Err(DataError::invalid_query(format!(
                    "ordering operator is not supported for field `{field}`"
                )));
            }
            validate_literal(field, field_model, value)?;
        }
        Filter::In { field, values } => {
            let field_model = query_field_model(entity_model, field)?;
            if !capabilities.filter_operators.contains(&FilterOperator::In) {
                return Err(DataError::invalid_query("unsupported filter operator In"));
            }
            for value in values {
                validate_literal(field, field_model, value)?;
            }
        }
        Filter::IsNull { field, .. } => {
            query_field_model(entity_model, field)?;
            if !capabilities
                .filter_operators
                .contains(&FilterOperator::IsNull)
            {
                return Err(DataError::invalid_query(
                    "unsupported filter operator IsNull",
                ));
            }
        }
        Filter::And(filters) | Filter::Or(filters) => {
            for filter in filters {
                validate_filter(entity_model, filter, capabilities)?;
            }
        }
        Filter::Not(filter) => validate_filter(entity_model, filter, capabilities)?,
    }
    Ok(())
}

fn validate_literal(
    field: &str,
    field_model: &FieldModel,
    value: &DataValue,
) -> Result<(), DataError> {
    if value.is_null() {
        return Err(DataError::invalid_query(format!(
            "null filter value for `{field}` must use IsNull"
        )));
    }
    validate_field_value("filter", field, field_model, value)
        .map_err(|error| DataError::invalid_query(error.to_string()))
}

fn evaluate_filter(
    record: &Record,
    computed: &BTreeMap<String, DataValue>,
    filter: &Filter,
) -> bool {
    match filter {
        Filter::Compare {
            field,
            operator,
            value,
        } => {
            let Some(actual) = query_value(record, computed, field) else {
                return false;
            };
            if actual.is_null() {
                return false;
            }
            let equal = if matches!(
                (actual, value),
                (DataValue::Decimal(_), DataValue::Decimal(_))
            ) {
                compare_values(actual, value) == Ordering::Equal
            } else {
                actual == value
            };
            match operator {
                ComparisonOperator::Eq => equal,
                ComparisonOperator::Ne => !equal,
                ComparisonOperator::Lt => compare_values(actual, value) == Ordering::Less,
                ComparisonOperator::Lte => compare_values(actual, value) != Ordering::Greater,
                ComparisonOperator::Gt => compare_values(actual, value) == Ordering::Greater,
                ComparisonOperator::Gte => compare_values(actual, value) != Ordering::Less,
            }
        }
        Filter::In { field, values } => {
            query_value(record, computed, field).is_some_and(|actual| {
                !actual.is_null()
                    && values.iter().any(|value| {
                        if matches!(
                            (actual, value),
                            (DataValue::Decimal(_), DataValue::Decimal(_))
                        ) {
                            compare_values(actual, value) == Ordering::Equal
                        } else {
                            actual == value
                        }
                    })
            })
        }
        Filter::IsNull { field, is_null } => {
            let actual_is_null =
                query_value(record, computed, field).is_none_or(DataValue::is_null);
            actual_is_null == *is_null
        }
        Filter::And(filters) => filters
            .iter()
            .all(|filter| evaluate_filter(record, computed, filter)),
        Filter::Or(filters) => filters
            .iter()
            .any(|filter| evaluate_filter(record, computed, filter)),
        Filter::Not(filter) => !evaluate_filter(record, computed, filter),
    }
}

fn query_value<'a>(
    record: &'a Record,
    computed: &'a BTreeMap<String, DataValue>,
    field: &str,
) -> Option<&'a DataValue> {
    computed.get(field).or_else(|| record.fields.get(field))
}

fn sort_records(
    records: &mut [(Record, BTreeMap<String, DataValue>)],
    sorts: &[crate::query::Sort],
) {
    records.sort_by(
        |(left_record, left_computed), (right_record, right_computed)| {
            for sort in sorts {
                let left_value = query_value(left_record, left_computed, &sort.field)
                    .unwrap_or(&DataValue::Null);
                let right_value = query_value(right_record, right_computed, &sort.field)
                    .unwrap_or(&DataValue::Null);
                let ordering = compare_values(left_value, right_value);
                let ordering = match sort.direction {
                    SortDirection::Asc => ordering,
                    SortDirection::Desc => ordering.reverse(),
                };
                if ordering != Ordering::Equal {
                    return ordering;
                }
            }
            left_record.id.cmp(&right_record.id)
        },
    );
}
