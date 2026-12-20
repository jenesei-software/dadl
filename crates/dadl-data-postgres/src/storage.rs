use crate::ddl::{
    add_column_sql, add_enum_check_sql, add_foreign_key_sql, add_unique_constraint_sql,
    create_reference_index_sql, create_table_sql, default_literal, drop_column_sql,
    drop_constraint_sql, drop_table_sql, pg_type, quote_ident, reference_index_name,
    schema_name_for_app,
};
use crate::options::{PostgresOptions, PostgresTlsMode};
use crate::sql::{build_query, decode_value, encode_parameter, select_columns};
use dadl_data::{
    ApplyOptions, BackfillTransformation, ChangeClass, ComparisonOperator, ConstraintKind,
    DataError, DataValue, FieldChange, Filter, FilterOperator, IsolationLevel, MigrationRecord,
    MigrationStatus, NewRecord, NewWorkflowAuditEntry, Page, PageRequest, Query, Record, RecordId,
    RecordPatch, SchemaChange, SchemaChangeKind, SchemaPlan, SchemaState, StorageCapabilities,
    StoragePort, WorkflowAuditEntry,
};
use dadl_model::{ApplicationModel, DefaultValue, EntityModel, FieldModel, FieldType};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::Duration;
use tokio_postgres::Row;
use tokio_postgres::config::SslMode;
use tokio_postgres::types::ToSql;
use uuid::Uuid;

const CONNECT_RETRY_BASE_DELAY: Duration = Duration::from_millis(200);
const CONNECT_RETRY_MAX_DELAY: Duration = Duration::from_secs(2);

const BOOTSTRAP_SQL: &str = r#"
CREATE SCHEMA IF NOT EXISTS _dadl;
CREATE TABLE IF NOT EXISTS _dadl.applications (
    app_id text PRIMARY KEY,
    schema_name text NOT NULL UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS _dadl.model_versions (
    app_id text NOT NULL REFERENCES _dadl.applications(app_id) ON DELETE CASCADE,
    version integer NOT NULL,
    model_hash text NOT NULL,
    model_json jsonb NOT NULL,
    status text NOT NULL,
    is_active boolean NOT NULL DEFAULT FALSE,
    created_at timestamptz NOT NULL DEFAULT now(),
    activated_at timestamptz,
    PRIMARY KEY (app_id, version)
);
CREATE UNIQUE INDEX IF NOT EXISTS model_versions_one_active
    ON _dadl.model_versions (app_id) WHERE is_active;
CREATE TABLE IF NOT EXISTS _dadl.schema_objects (
    app_id text NOT NULL REFERENCES _dadl.applications(app_id) ON DELETE CASCADE,
    logical_id text NOT NULL,
    kind text NOT NULL,
    physical_name text NOT NULL,
    physical_type text NOT NULL,
    created_version integer NOT NULL,
    dropped_version integer,
    PRIMARY KEY (app_id, logical_id)
);
CREATE TABLE IF NOT EXISTS _dadl.schema_migrations (
    id bigserial PRIMARY KEY,
    app_id text NOT NULL REFERENCES _dadl.applications(app_id) ON DELETE CASCADE,
    from_version integer,
    to_version integer NOT NULL,
    plan_hash text NOT NULL,
    status text NOT NULL,
    applied_at timestamptz NOT NULL DEFAULT now(),
    details text
);
CREATE TABLE IF NOT EXISTS _dadl.workflow_audit (
    id bigserial PRIMARY KEY,
    app_id text NOT NULL REFERENCES _dadl.applications(app_id) ON DELETE CASCADE,
    entity text NOT NULL,
    record_id uuid NOT NULL,
    from_state text NOT NULL,
    to_state text NOT NULL,
    actor_id uuid,
    actor_role text,
    occurred_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS workflow_audit_record_idx
    ON _dadl.workflow_audit (app_id, entity, record_id, id);
CREATE TABLE IF NOT EXISTS _dadl.revoked_tokens (
    app_id text NOT NULL REFERENCES _dadl.applications(app_id) ON DELETE CASCADE,
    token_value text NOT NULL,
    revoked_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (app_id, token_value)
);
CREATE TABLE IF NOT EXISTS _dadl.rate_limits (
    app_id text NOT NULL REFERENCES _dadl.applications(app_id) ON DELETE CASCADE,
    bucket_key text NOT NULL,
    tokens double precision NOT NULL,
    updated_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (app_id, bucket_key)
);
"#;

/// PostgreSQL implementation of the logical DADL storage port.
pub struct PostgresStorage {
    pool: deadpool_postgres::Pool,
    options: PostgresOptions,
    transaction: Option<deadpool_postgres::Object>,
    app_id: String,
    schema_name: String,
    active_model: Option<ApplicationModel>,
}

impl PostgresStorage {
    /// Connect to PostgreSQL with default local-friendly options, bootstrap `_dadl`,
    /// register the app schema, and load the active Application Model if one exists.
    pub async fn connect(database_url: &str, app_id: impl Into<String>) -> Result<Self, DataError> {
        Self::connect_with_options(database_url, app_id, PostgresOptions::default()).await
    }

    /// Connect to PostgreSQL with explicit pool, timeout, retry, and TLS options.
    pub async fn connect_with_options(
        database_url: &str,
        app_id: impl Into<String>,
        options: PostgresOptions,
    ) -> Result<Self, DataError> {
        options.validate()?;
        let pool = build_pool(database_url, &options)?;
        let mut storage = Self {
            pool,
            options,
            transaction: None,
            app_id: app_id.into(),
            schema_name: String::new(),
            active_model: None,
        };
        let attempts = storage.options.connect_retries as usize + 1;
        let mut last_error = None;
        for attempt in 0..attempts {
            match storage.initialize_once().await {
                Ok(()) => return Ok(storage),
                Err(error) => {
                    last_error = Some(error);
                    if attempt + 1 < attempts {
                        let delay = CONNECT_RETRY_BASE_DELAY
                            .saturating_mul(1u32 << attempt.min(4))
                            .min(CONNECT_RETRY_MAX_DELAY);
                        tokio::time::sleep(delay).await;
                    }
                }
            }
        }
        Err(DataError::AdapterFailure {
            message: format!(
                "failed to connect to PostgreSQL after {attempts} attempt(s): {}",
                last_error
                    .map(|error| error.to_string())
                    .unwrap_or_else(|| "unknown error".to_string())
            ),
        })
    }

    pub fn app_id(&self) -> &str {
        &self.app_id
    }

    pub fn schema_name(&self) -> &str {
        &self.schema_name
    }

    async fn initialize_once(&mut self) -> Result<(), DataError> {
        let client = self.checkout().await?;
        self.bootstrap_dadl(&client).await?;
        self.schema_name = self.ensure_application(&client).await?;
        self.active_model = self.load_active_model(&client).await?;
        Ok(())
    }

    async fn checkout(&self) -> Result<deadpool_postgres::Object, DataError> {
        self.pool
            .get()
            .await
            .map_err(|error| DataError::AdapterFailure {
                message: format!("cannot acquire PostgreSQL connection: {error}"),
            })
    }

    fn transaction_client(&self) -> Result<&tokio_postgres::Client, DataError> {
        self.transaction
            .as_ref()
            .map(|client| {
                let client: &tokio_postgres::Client = client.as_ref();
                client
            })
            .ok_or_else(|| DataError::AdapterFailure {
                message: "mutations require an active transaction".to_string(),
            })
    }

    async fn bootstrap_dadl(&self, client: &tokio_postgres::Client) -> Result<(), DataError> {
        client
            .batch_execute(BOOTSTRAP_SQL)
            .await
            .map_err(map_pg_error)
    }

    async fn ensure_application(
        &self,
        client: &tokio_postgres::Client,
    ) -> Result<String, DataError> {
        let schema_name = schema_name_for_app(&self.app_id);
        let row = client
            .query_one(
                "INSERT INTO _dadl.applications (app_id, schema_name) VALUES ($1, $2) \
                 ON CONFLICT (app_id) DO UPDATE SET app_id = EXCLUDED.app_id RETURNING schema_name",
                &[&self.app_id, &schema_name],
            )
            .await
            .map_err(map_pg_error)?;
        row.try_get::<_, String>(0).map_err(map_pg_error)
    }

    async fn load_active_model(
        &self,
        client: &tokio_postgres::Client,
    ) -> Result<Option<ApplicationModel>, DataError> {
        let rows = client
            .query(
                "SELECT model_json::text FROM _dadl.model_versions WHERE app_id = $1 AND is_active",
                &[&self.app_id],
            )
            .await
            .map_err(map_pg_error)?;
        let Some(row) = rows.first() else {
            return Ok(None);
        };
        let json = row.try_get::<_, String>(0).map_err(map_pg_error)?;
        serde_json::from_str(&json)
            .map(Some)
            .map_err(|error| DataError::AdapterFailure {
                message: format!("stored model_json is invalid: {error}"),
            })
    }

    async fn record_failed_migration(
        &self,
        client: &tokio_postgres::Client,
        plan: &SchemaPlan,
        message: &str,
    ) {
        let from_version = plan.from_version.map(|version| version as i32);
        let to_version = plan.to_version as i32;
        let _ = client
            .execute(
                "INSERT INTO _dadl.schema_migrations \
                 (app_id, from_version, to_version, plan_hash, status, details) \
                 VALUES ($1, $2, $3, $4, 'failed', $5)",
                &[
                    &self.app_id,
                    &from_version,
                    &to_version,
                    &plan.plan_hash,
                    &message,
                ],
            )
            .await;
    }

    async fn apply_plan_inner(
        &mut self,
        client: &tokio_postgres::Client,
        plan: &SchemaPlan,
        options: ApplyOptions,
    ) -> Result<MigrationRecord, DataError> {
        let current_version = self
            .load_active_model(client)
            .await?
            .map(|model| model.version);
        if plan.from_version != current_version {
            return Err(DataError::MigrationRequired {
                message: format!(
                    "plan from_version {:?} does not match active version {:?}",
                    plan.from_version, current_version
                ),
            });
        }
        if plan.to_version != plan.target_model.version {
            return Err(DataError::SchemaConflict {
                message: "plan to_version must match target model version".to_string(),
            });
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
        for change in &plan.changes {
            if !class_matches_change(change) {
                return Err(DataError::SchemaConflict {
                    message: format!(
                        "change class {:?} does not match {:?}",
                        change.class, change.kind
                    ),
                });
            }
        }

        client.batch_execute("BEGIN").await.map_err(map_pg_error)?;
        match self.apply_plan_ddl_and_metadata(client, plan).await {
            Ok(()) => {
                if let Err(error) = client.batch_execute("COMMIT").await {
                    let _ = client.batch_execute("ROLLBACK").await;
                    return Err(map_pg_error(error));
                }
            }
            Err(error) => {
                let _ = client.batch_execute("ROLLBACK").await;
                return Err(error);
            }
        }

        self.active_model = Some(plan.target_model.clone());
        Ok(MigrationRecord {
            from_version: plan.from_version,
            to_version: plan.to_version,
            plan_hash: plan.plan_hash.clone(),
            status: MigrationStatus::Applied,
            message: None,
        })
    }

    async fn apply_plan_ddl_and_metadata(
        &self,
        client: &tokio_postgres::Client,
        plan: &SchemaPlan,
    ) -> Result<(), DataError> {
        let schema = &self.schema_name;
        client
            .batch_execute(&format!(
                "CREATE SCHEMA IF NOT EXISTS {}",
                quote_ident(schema)
            ))
            .await
            .map_err(map_pg_error)?;

        let mut deferred_foreign_keys: Vec<(String, String, FieldModel)> = Vec::new();
        let mut renamed_entities: BTreeMap<String, String> = BTreeMap::new();
        for change in &plan.changes {
            match &change.kind {
                SchemaChangeKind::CreateEntity { entity } => {
                    let entity_model = plan.target_model.entities.get(entity).ok_or_else(|| {
                        DataError::SchemaConflict {
                            message: format!("target model does not declare entity `{entity}`"),
                        }
                    })?;
                    let sql = create_table_sql(schema, entity, entity_model);
                    client.batch_execute(&sql).await.map_err(map_pg_error)?;
                    for (field_name, field) in &entity_model.fields {
                        if field.field_type == FieldType::Reference && field.target.is_some() {
                            deferred_foreign_keys.push((
                                entity.clone(),
                                field_name.clone(),
                                field.clone(),
                            ));
                        }
                    }
                }
                SchemaChangeKind::AddField { entity, field } => {
                    let field_model = plan
                        .target_model
                        .entities
                        .get(entity)
                        .and_then(|entity_model| entity_model.fields.get(field))
                        .ok_or_else(|| DataError::SchemaConflict {
                            message: format!(
                                "target model does not declare field `{entity}.{field}`"
                            ),
                        })?;
                    if !field_model.has_physical_column() {
                        return Err(DataError::SchemaConflict {
                            message: format!(
                                "computed field `{entity}.{field}` has no physical column"
                            ),
                        });
                    }
                    let is_backfill = change.class == ChangeClass::Backfill;
                    let sql = if is_backfill {
                        let mut nullable_field = field_model.clone();
                        nullable_field.required = false;
                        add_column_sql(schema, entity, field, &nullable_field)
                    } else {
                        add_column_sql(schema, entity, field, field_model)
                    };
                    client.batch_execute(&sql).await.map_err(map_pg_error)?;
                    if is_backfill {
                        match &change.transformation {
                            Some(BackfillTransformation::FillWith(value)) => {
                                self.fill_column_with_value(
                                    client,
                                    schema,
                                    entity,
                                    field,
                                    field_model.field_type,
                                    value,
                                )
                                .await?;
                            }
                            Some(BackfillTransformation::FillNulls) | None => {
                                self.fill_column_with_default(
                                    client,
                                    schema,
                                    entity,
                                    field,
                                    field_model,
                                )
                                .await?;
                            }
                            Some(_) => {
                                return Err(DataError::SchemaConflict {
                                    message: format!(
                                        "unsupported backfill transformation for `{entity}.{field}`"
                                    ),
                                });
                            }
                        }
                        if field_model.required {
                            let sql = format!(
                                "ALTER TABLE {}.{} ALTER COLUMN {} SET NOT NULL",
                                quote_ident(schema),
                                quote_ident(entity),
                                quote_ident(field)
                            );
                            client.batch_execute(&sql).await.map_err(map_pg_error)?;
                        }
                    }
                    if field_model.field_type == FieldType::Reference
                        && field_model.target.is_some()
                    {
                        deferred_foreign_keys.push((
                            entity.clone(),
                            field.clone(),
                            field_model.clone(),
                        ));
                    }
                }
                SchemaChangeKind::DropField { entity, field } => {
                    let sql = drop_column_sql(schema, entity, field);
                    client.batch_execute(&sql).await.map_err(map_pg_error)?;
                }
                SchemaChangeKind::DropEntity { entity } => {
                    let sql = drop_table_sql(schema, entity);
                    client.batch_execute(&sql).await.map_err(map_pg_error)?;
                }
                SchemaChangeKind::RenameEntity { from, to } => {
                    let sql = format!(
                        "ALTER TABLE {}.{} RENAME TO {}",
                        quote_ident(schema),
                        quote_ident(from),
                        quote_ident(to)
                    );
                    client.batch_execute(&sql).await.map_err(map_pg_error)?;
                    renamed_entities.insert(to.clone(), from.clone());
                    if let Some(entity_model) = plan.target_model.entities.get(to) {
                        for (field_name, field) in &entity_model.fields {
                            if field.field_type != FieldType::Reference || field.target.is_none() {
                                continue;
                            }
                            let old_index = reference_index_name(from, field_name);
                            let new_index = reference_index_name(to, field_name);
                            if old_index != new_index {
                                self.rename_index_if_exists(client, schema, &old_index, &new_index)
                                    .await?;
                            }
                        }
                    }
                }
                SchemaChangeKind::RenameField { entity, from, to } => {
                    let target_field = plan
                        .target_model
                        .entities
                        .get(entity)
                        .and_then(|entity_model| entity_model.fields.get(to));
                    if target_field.is_some_and(|field| !field.has_physical_column()) {
                        return Err(DataError::SchemaConflict {
                            message: format!(
                                "computed field `{entity}.{to}` has no physical column"
                            ),
                        });
                    }
                    let sql = format!(
                        "ALTER TABLE {}.{} RENAME COLUMN {} TO {}",
                        quote_ident(schema),
                        quote_ident(entity),
                        quote_ident(from),
                        quote_ident(to)
                    );
                    client.batch_execute(&sql).await.map_err(map_pg_error)?;
                    if target_field.is_some_and(|field| {
                        field.field_type == FieldType::Reference && field.target.is_some()
                    }) {
                        let old_entity = renamed_entities
                            .get(entity)
                            .map(String::as_str)
                            .unwrap_or(entity);
                        let old_index = reference_index_name(old_entity, from);
                        let new_index = reference_index_name(entity, to);
                        if old_index != new_index {
                            self.rename_index_if_exists(client, schema, &old_index, &new_index)
                                .await?;
                        }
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
                        .ok_or_else(|| DataError::SchemaConflict {
                            message: format!(
                                "target model does not declare field `{entity}.{field}`"
                            ),
                        })?;
                    if !field_model.has_physical_column() {
                        return Err(DataError::SchemaConflict {
                            message: format!(
                                "computed field `{entity}.{field}` has no physical column"
                            ),
                        });
                    }
                    let table = format!("{}.{}", quote_ident(schema), quote_ident(entity));
                    match field_change {
                        FieldChange::Default { .. } => {
                            let action = match &field_model.default {
                                Some(default) => format!(
                                    "SET DEFAULT {}",
                                    default_literal(field_model.field_type, default)
                                ),
                                None => "DROP DEFAULT".to_string(),
                            };
                            let sql = format!(
                                "ALTER TABLE {table} ALTER COLUMN {} {action}",
                                quote_ident(field)
                            );
                            client.batch_execute(&sql).await.map_err(map_pg_error)?;
                        }
                        FieldChange::Required {
                            from: true,
                            to: false,
                        } => {
                            let sql = format!(
                                "ALTER TABLE {table} ALTER COLUMN {} DROP NOT NULL",
                                quote_ident(field)
                            );
                            client.batch_execute(&sql).await.map_err(map_pg_error)?;
                        }
                        FieldChange::Type { from, to: _ } => {
                            if change.class == ChangeClass::Destructive {
                                let drop_sql = drop_column_sql(schema, entity, field);
                                client
                                    .batch_execute(&drop_sql)
                                    .await
                                    .map_err(map_pg_error)?;
                                let add_sql = add_column_sql(schema, entity, field, field_model);
                                client.batch_execute(&add_sql).await.map_err(map_pg_error)?;
                                if field_model.field_type == FieldType::Reference
                                    && field_model.target.is_some()
                                {
                                    deferred_foreign_keys.push((
                                        entity.clone(),
                                        field.clone(),
                                        field_model.clone(),
                                    ));
                                }
                            } else if change.class == ChangeClass::Backfill {
                                let transformation_ok = match &change.transformation {
                                    Some(BackfillTransformation::Convert { from: a, to: b }) => {
                                        a == from && b == &field_model.field_type
                                    }
                                    None => true,
                                    Some(_) => false,
                                };
                                if !transformation_ok {
                                    return Err(DataError::SchemaConflict {
                                        message: format!(
                                            "unsupported conversion transformation for `{entity}.{field}`"
                                        ),
                                    });
                                }
                                self.drop_column_constraints(client, schema, entity, field, "c")
                                    .await?;
                                let drop_default = format!(
                                    "ALTER TABLE {table} ALTER COLUMN {} DROP DEFAULT",
                                    quote_ident(field)
                                );
                                client
                                    .batch_execute(&drop_default)
                                    .await
                                    .map_err(map_pg_error)?;
                                let from_pg = pg_type(*from);
                                let to_pg = pg_type(field_model.field_type);
                                if from_pg != to_pg {
                                    let sql = format!(
                                        "ALTER TABLE {table} ALTER COLUMN {} TYPE {to_pg} USING {}::text::{to_pg}",
                                        quote_ident(field),
                                        quote_ident(field)
                                    );
                                    client.batch_execute(&sql).await.map_err(map_pg_error)?;
                                }
                                if let Some(default) = &field_model.default {
                                    let sql = format!(
                                        "ALTER TABLE {table} ALTER COLUMN {} SET DEFAULT {}",
                                        quote_ident(field),
                                        default_literal(field_model.field_type, default)
                                    );
                                    client.batch_execute(&sql).await.map_err(map_pg_error)?;
                                }
                                if field_model.field_type == FieldType::Enum
                                    && let Some(sql) =
                                        add_enum_check_sql(schema, entity, field, field_model)
                                {
                                    client.batch_execute(&sql).await.map_err(map_pg_error)?;
                                }
                            } else {
                                return Err(DataError::SchemaConflict {
                                    message: format!(
                                        "unsupported type alteration class {:?}",
                                        change.class
                                    ),
                                });
                            }
                        }
                        FieldChange::Required {
                            from: false,
                            to: true,
                        } => {
                            self.fill_column_with_default(
                                client,
                                schema,
                                entity,
                                field,
                                field_model,
                            )
                            .await?;
                            let sql = format!(
                                "ALTER TABLE {table} ALTER COLUMN {} SET NOT NULL",
                                quote_ident(field)
                            );
                            client.batch_execute(&sql).await.map_err(map_pg_error)?;
                        }
                        FieldChange::Unique {
                            from: false,
                            to: true,
                        } => {
                            let sql = add_unique_constraint_sql(schema, entity, field);
                            client.batch_execute(&sql).await.map_err(map_pg_error)?;
                        }
                        FieldChange::Unique { .. } => {
                            self.drop_column_constraints(client, schema, entity, field, "u")
                                .await?;
                        }
                        FieldChange::Values { .. } => {
                            self.drop_column_constraints(client, schema, entity, field, "c")
                                .await?;
                            if field_model.field_type == FieldType::Enum
                                && let Some(sql) =
                                    add_enum_check_sql(schema, entity, field, field_model)
                            {
                                client.batch_execute(&sql).await.map_err(map_pg_error)?;
                            }
                        }
                        FieldChange::Target { .. } => {
                            self.drop_column_constraints(client, schema, entity, field, "f")
                                .await?;
                            if field_model.target.is_some() {
                                deferred_foreign_keys.push((
                                    entity.clone(),
                                    field.clone(),
                                    field_model.clone(),
                                ));
                            }
                        }
                        other => {
                            return Err(DataError::SchemaConflict {
                                message: format!(
                                    "unsupported alteration {other:?} for `{entity}.{field}`"
                                ),
                            });
                        }
                    }
                    if field_model.field_type == FieldType::Reference
                        && field_model.target.is_some()
                    {
                        client
                            .batch_execute(&create_reference_index_sql(schema, entity, field))
                            .await
                            .map_err(map_pg_error)?;
                    }
                }
            }
        }
        for (entity, field_name, field_model) in deferred_foreign_keys {
            if let Some(sql) = add_foreign_key_sql(schema, &entity, &field_name, &field_model) {
                client.batch_execute(&sql).await.map_err(map_pg_error)?;
            }
        }
        self.refresh_materialized_fields(client, &plan.target_model)
            .await?;

        let model_json = plan.target_model.to_canonical_json();
        let model_hash = hex_sha256(model_json.as_bytes());
        let version = plan.to_version as i32;
        client
            .execute(
                "INSERT INTO _dadl.model_versions \
                 (app_id, version, model_hash, model_json, status, is_active) \
                 VALUES ($1, $2, $3, $4::text::jsonb, 'applied', FALSE)",
                &[&self.app_id, &version, &model_hash, &model_json],
            )
            .await
            .map_err(map_pg_error)?;

        for change in &plan.changes {
            let (from_id, to_id) = match &change.kind {
                SchemaChangeKind::AdoptEntityId { from_id, to_id, .. }
                | SchemaChangeKind::AdoptFieldId { from_id, to_id, .. } => (from_id, to_id),
                _ => continue,
            };
            client
                .execute(
                    "UPDATE _dadl.schema_objects SET logical_id = $3, dropped_version = NULL \
                     WHERE app_id = $1 AND logical_id = $2",
                    &[&self.app_id, from_id, to_id],
                )
                .await
                .map_err(map_pg_error)?;
        }

        let existing_ids: BTreeSet<String> = client
            .query(
                "SELECT logical_id FROM _dadl.schema_objects \
                 WHERE app_id = $1 AND dropped_version IS NULL",
                &[&self.app_id],
            )
            .await
            .map_err(map_pg_error)?
            .into_iter()
            .map(|row| row.try_get::<_, String>(0))
            .collect::<Result<_, _>>()
            .map_err(map_pg_error)?;

        let mut target_ids = BTreeSet::new();
        for (entity_name, entity_model) in &plan.target_model.entities {
            target_ids.insert(entity_model.id.clone());
            self.upsert_schema_object(
                client,
                &entity_model.id,
                "entity",
                entity_name,
                "table",
                version,
            )
            .await?;
            for (field_name, field_model) in &entity_model.fields {
                if !field_model.has_physical_column() {
                    continue;
                }
                target_ids.insert(field_model.id.clone());
                self.upsert_schema_object(
                    client,
                    &field_model.id,
                    "field",
                    field_name,
                    pg_type(field_model.field_type),
                    version,
                )
                .await?;
            }
        }
        for logical_id in existing_ids.difference(&target_ids) {
            client
                .execute(
                    "UPDATE _dadl.schema_objects SET dropped_version = $1 \
                     WHERE app_id = $2 AND logical_id = $3",
                    &[&version, &self.app_id, logical_id],
                )
                .await
                .map_err(map_pg_error)?;
        }

        client
            .execute(
                "UPDATE _dadl.model_versions SET is_active = FALSE \
                 WHERE app_id = $1 AND is_active = TRUE",
                &[&self.app_id],
            )
            .await
            .map_err(map_pg_error)?;
        client
            .execute(
                "UPDATE _dadl.model_versions SET is_active = TRUE, status = 'applied', \
                 activated_at = now() WHERE app_id = $1 AND version = $2",
                &[&self.app_id, &version],
            )
            .await
            .map_err(map_pg_error)?;

        let from_version = plan.from_version.map(|version| version as i32);
        let to_version = plan.to_version as i32;
        client
            .execute(
                "INSERT INTO _dadl.schema_migrations \
                 (app_id, from_version, to_version, plan_hash, status) \
                 VALUES ($1, $2, $3, $4, 'applied')",
                &[&self.app_id, &from_version, &to_version, &plan.plan_hash],
            )
            .await
            .map_err(map_pg_error)?;
        Ok(())
    }

    async fn rename_index_if_exists(
        &self,
        client: &tokio_postgres::Client,
        schema: &str,
        from: &str,
        to: &str,
    ) -> Result<(), DataError> {
        let exists = client
            .query_opt(
                "SELECT 1 FROM pg_class c \
                 JOIN pg_namespace n ON n.oid = c.relnamespace \
                 WHERE n.nspname = $1::text AND c.relname = $2::text AND c.relkind = 'i'",
                &[&schema, &from],
            )
            .await
            .map_err(map_pg_error)?;
        if exists.is_some() {
            let sql = format!(
                "ALTER INDEX {}.{} RENAME TO {}",
                quote_ident(schema),
                quote_ident(from),
                quote_ident(to)
            );
            client.batch_execute(&sql).await.map_err(map_pg_error)?;
        }
        Ok(())
    }

    async fn upsert_schema_object(
        &self,
        client: &tokio_postgres::Client,
        logical_id: &str,
        kind: &str,
        physical_name: &str,
        physical_type: &str,
        version: i32,
    ) -> Result<(), DataError> {
        client
            .execute(
                "INSERT INTO _dadl.schema_objects \
                 (app_id, logical_id, kind, physical_name, physical_type, created_version, dropped_version) \
                 VALUES ($1, $2, $3, $4, $5, $6, NULL) \
                 ON CONFLICT (app_id, logical_id) DO UPDATE \
                 SET kind = EXCLUDED.kind, physical_name = EXCLUDED.physical_name, \
                     physical_type = EXCLUDED.physical_type, dropped_version = NULL",
                &[
                    &self.app_id,
                    &logical_id,
                    &kind,
                    &physical_name,
                    &physical_type,
                    &version,
                ],
            )
            .await
            .map_err(map_pg_error)?;
        Ok(())
    }

    async fn drop_column_constraints(
        &self,
        client: &tokio_postgres::Client,
        schema: &str,
        entity: &str,
        field: &str,
        constraint_type: &str,
    ) -> Result<(), DataError> {
        let rows = client
            .query(
                "SELECT con.conname::text FROM pg_constraint con \
                 JOIN pg_class rel ON rel.oid = con.conrelid \
                 JOIN pg_namespace ns ON ns.oid = rel.relnamespace \
                 JOIN pg_attribute att ON att.attrelid = rel.oid AND att.attnum = ANY(con.conkey) \
                 WHERE ns.nspname = $1::text AND rel.relname = $2::text \
                   AND att.attname = $3::text AND con.contype::text = $4::text \
                 ORDER BY con.conname",
                &[&schema, &entity, &field, &constraint_type],
            )
            .await
            .map_err(map_pg_error)?;
        for row in rows {
            let constraint: String = row.try_get(0).map_err(map_pg_error)?;
            let sql = drop_constraint_sql(schema, entity, &constraint);
            client.batch_execute(&sql).await.map_err(map_pg_error)?;
        }
        Ok(())
    }

    async fn fill_column_with_value(
        &self,
        client: &tokio_postgres::Client,
        schema: &str,
        entity: &str,
        field: &str,
        field_type: FieldType,
        value: &DataValue,
    ) -> Result<(), DataError> {
        let sql = format!(
            "UPDATE {}.{} SET {} = $1::text::{}",
            quote_ident(schema),
            quote_ident(entity),
            quote_ident(field),
            crate::sql::pg_cast(field_type)
        );
        let encoded = encode_parameter(value);
        let param: &(dyn ToSql + Sync) = &encoded;
        client.execute(&sql, &[param]).await.map_err(map_pg_error)?;
        Ok(())
    }

    async fn fill_column_with_default(
        &self,
        client: &tokio_postgres::Client,
        schema: &str,
        entity: &str,
        field: &str,
        field_model: &FieldModel,
    ) -> Result<(), DataError> {
        let Some(default) = &field_model.default else {
            return Ok(());
        };
        let sql = format!(
            "UPDATE {}.{} SET {} = {} WHERE {} IS NULL",
            quote_ident(schema),
            quote_ident(entity),
            quote_ident(field),
            default_literal(field_model.field_type, default),
            quote_ident(field)
        );
        client.batch_execute(&sql).await.map_err(map_pg_error)?;
        Ok(())
    }

    fn require_transaction(&self) -> Result<(), DataError> {
        if self.transaction.is_some() {
            Ok(())
        } else {
            Err(DataError::AdapterFailure {
                message: "mutations require an active transaction".to_string(),
            })
        }
    }

    fn active_entity_model(
        &self,
        entity: &str,
        id: Option<Uuid>,
    ) -> Result<EntityModel, DataError> {
        let model = self
            .active_model
            .as_ref()
            .ok_or_else(|| DataError::SchemaConflict {
                message: "no active schema".to_string(),
            })?;
        model
            .entities
            .get(entity)
            .cloned()
            .ok_or_else(|| DataError::NotFound {
                entity: entity.to_string(),
                id,
            })
    }

    async fn load_all_tables(
        &self,
        client: &tokio_postgres::Client,
        model: &ApplicationModel,
    ) -> Result<BTreeMap<String, BTreeMap<Uuid, Record>>, DataError> {
        let mut tables = BTreeMap::new();
        for (entity_name, entity_model) in &model.entities {
            let sql = format!(
                "SELECT {} FROM {}.{}",
                select_columns(entity_model),
                quote_ident(&self.schema_name),
                quote_ident(entity_name)
            );
            let rows = client.query(&sql, &[]).await.map_err(map_pg_error)?;
            let mut table = BTreeMap::new();
            for row in &rows {
                let record = row_to_record(row, entity_model)?;
                table.insert(record.id, record);
            }
            tables.insert(entity_name.clone(), table);
        }
        Ok(tables)
    }

    async fn load_materialized_inputs_for(
        &self,
        client: &tokio_postgres::Client,
        model: &ApplicationModel,
        seeds: &BTreeSet<(String, Uuid)>,
    ) -> Result<BTreeMap<String, BTreeMap<Uuid, Record>>, DataError> {
        let mut reverse_edges: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for (entity_name, entity_model) in &model.entities {
            for (field_name, field) in &entity_model.fields {
                if field.is_computed() || field.field_type != FieldType::Reference {
                    continue;
                }
                if let Some(target) = &field.target {
                    reverse_edges
                        .entry(target.clone())
                        .or_default()
                        .push((entity_name.clone(), field_name.clone()));
                }
            }
        }

        let mut affected = BTreeSet::new();
        let mut queue: VecDeque<(String, Uuid)> = VecDeque::new();
        for seed in seeds {
            if model.entities.contains_key(&seed.0) && affected.insert(seed.clone()) {
                queue.push_back(seed.clone());
            }
        }
        while let Some((entity_name, record_id)) = queue.pop_front() {
            let Some(edges) = reverse_edges.get(&entity_name) else {
                continue;
            };
            for (child_entity, field_name) in edges {
                let Some(child_model) = model.entities.get(child_entity) else {
                    continue;
                };
                if !child_model.fields.contains_key(field_name) {
                    continue;
                }
                let sql = format!(
                    "SELECT {}::text FROM {}.{} WHERE {} = $1::text::uuid",
                    quote_ident("_id"),
                    quote_ident(&self.schema_name),
                    quote_ident(child_entity),
                    quote_ident(field_name)
                );
                let id_text = record_id.to_string();
                let rows = client
                    .query(&sql, &[&id_text])
                    .await
                    .map_err(map_pg_error)?;
                for row in rows {
                    let child_id_text: String = row.try_get(0).map_err(map_pg_error)?;
                    let child_id = Uuid::parse_str(&child_id_text).map_err(|error| {
                        DataError::AdapterFailure {
                            message: format!("invalid uuid `{child_id_text}`: {error}"),
                        }
                    })?;
                    let key = (child_entity.clone(), child_id);
                    if affected.insert(key.clone()) {
                        queue.push_back(key);
                    }
                }
            }
        }

        let mut needed = affected;
        let mut pending: VecDeque<(String, Uuid)> = needed.iter().cloned().collect();
        let mut tables: BTreeMap<String, BTreeMap<Uuid, Record>> = BTreeMap::new();
        while !pending.is_empty() {
            let mut groups: BTreeMap<String, Vec<Uuid>> = BTreeMap::new();
            for (entity_name, record_id) in pending.drain(..) {
                groups.entry(entity_name).or_default().push(record_id);
            }
            for (entity_name, ids) in groups {
                let Some(entity_model) = model.entities.get(&entity_name) else {
                    continue;
                };
                let sql = format!(
                    "SELECT {} FROM {}.{} WHERE {} = ANY($1::text[]::uuid[])",
                    select_columns(entity_model),
                    quote_ident(&self.schema_name),
                    quote_ident(&entity_name),
                    quote_ident("_id")
                );
                let id_texts: Vec<String> = ids.iter().map(Uuid::to_string).collect();
                let rows = client
                    .query(&sql, &[&id_texts])
                    .await
                    .map_err(map_pg_error)?;
                for row in &rows {
                    let record = row_to_record(row, entity_model)?;
                    for (field_name, field_model) in &entity_model.fields {
                        if field_model.is_computed()
                            || field_model.field_type != FieldType::Reference
                        {
                            continue;
                        }
                        let Some(target) = field_model.target.as_ref() else {
                            continue;
                        };
                        if let Some(DataValue::Uuid(target_id)) = record.fields.get(field_name) {
                            let key = (target.clone(), *target_id);
                            if model.entities.contains_key(target) && needed.insert(key.clone()) {
                                pending.push_back(key);
                            }
                        }
                    }
                    tables
                        .entry(entity_name.clone())
                        .or_default()
                        .insert(record.id, record);
                }
            }
        }
        Ok(tables)
    }

    async fn apply_materialized_values(
        &self,
        client: &tokio_postgres::Client,
        model: &ApplicationModel,
        computed: dadl_data::MaterializedFieldValues,
    ) -> Result<(), DataError> {
        for ((entity, record_id), values) in computed {
            let Some(entity_model) = model.entities.get(&entity) else {
                continue;
            };
            for (field_name, value) in values {
                let Some(field_model) = entity_model.fields.get(&field_name) else {
                    continue;
                };
                validate_field_value(&entity, &field_name, field_model, &value)?;
                let sql = format!(
                    "UPDATE {}.{} SET {} = $1::text::{} WHERE {} = $2::text::uuid",
                    quote_ident(&self.schema_name),
                    quote_ident(&entity),
                    quote_ident(&field_name),
                    crate::sql::pg_cast(field_model.field_type),
                    quote_ident("_id")
                );
                let encoded = encode_parameter(&value);
                let id_text = record_id.to_string();
                let params: [&(dyn ToSql + Sync); 2] = [&encoded, &id_text];
                client.execute(&sql, &params).await.map_err(map_pg_error)?;
            }
        }
        Ok(())
    }

    async fn refresh_materialized_fields(
        &self,
        client: &tokio_postgres::Client,
        model: &ApplicationModel,
    ) -> Result<(), DataError> {
        let has_materialized = model.entities.values().any(|entity| {
            entity
                .fields
                .values()
                .any(FieldModel::is_materialized_computed)
        });
        if !has_materialized {
            return Ok(());
        }
        let tables = self.load_all_tables(client, model).await?;
        let computed = dadl_data::evaluate_materialized_fields(model, &tables)?;
        self.apply_materialized_values(client, model, computed)
            .await
    }

    async fn refresh_materialized_fields_for(
        &self,
        client: &tokio_postgres::Client,
        model: &ApplicationModel,
        seeds: &BTreeSet<(String, Uuid)>,
    ) -> Result<(), DataError> {
        let has_materialized = model.entities.values().any(|entity| {
            entity
                .fields
                .values()
                .any(FieldModel::is_materialized_computed)
        });
        if !has_materialized || seeds.is_empty() {
            return Ok(());
        }
        let tables = self
            .load_materialized_inputs_for(client, model, seeds)
            .await?;
        let computed = dadl_data::evaluate_materialized_fields_for_records(model, &tables, seeds)?;
        self.apply_materialized_values(client, model, computed)
            .await
    }

    async fn take_rate_limit_with_client(
        &self,
        client: &tokio_postgres::Client,
        bucket: &str,
        capacity: f64,
        refill_per_second: f64,
    ) -> Result<Option<bool>, DataError> {
        let inserted = client
            .query_opt(
                "INSERT INTO _dadl.rate_limits (app_id, bucket_key, tokens, updated_at) \
                 VALUES ($1, $2, $3::double precision - 1.0, clock_timestamp()) \
                 ON CONFLICT (app_id, bucket_key) DO NOTHING \
                 RETURNING TRUE",
                &[&self.app_id, &bucket, &capacity],
            )
            .await
            .map_err(map_pg_error)?;
        if inserted.is_some() {
            return Ok(Some(true));
        }
        let row = client
            .query_one(
                "WITH prev AS ( \
                   SELECT tokens + EXTRACT(EPOCH FROM (clock_timestamp() - updated_at)) \
                     * $4::double precision AS available \
                   FROM _dadl.rate_limits WHERE app_id = $1 AND bucket_key = $2 \
                 ), updated AS ( \
                   UPDATE _dadl.rate_limits r \
                   SET tokens = LEAST($3::double precision, prev.available) \
                       - CASE WHEN LEAST($3::double precision, prev.available) >= 1.0 THEN 1.0 ELSE 0.0 END, \
                       updated_at = clock_timestamp() \
                   FROM prev \
                   WHERE r.app_id = $1 AND r.bucket_key = $2 \
                   RETURNING CASE WHEN LEAST($3::double precision, prev.available) >= 1.0 THEN TRUE ELSE FALSE END AS allowed \
                 ) \
                 SELECT allowed FROM updated",
                &[&self.app_id, &bucket, &capacity, &refill_per_second],
            )
            .await
            .map_err(map_pg_error)?;
        let allowed: bool = row.try_get(0).map_err(map_pg_error)?;
        Ok(Some(allowed))
    }

    async fn is_token_revoked_with_client(
        &self,
        client: &tokio_postgres::Client,
        keys: &[String],
    ) -> Result<bool, DataError> {
        for key in keys {
            let row = client
                .query_opt(
                    "SELECT 1 FROM _dadl.revoked_tokens \
                     WHERE app_id = $1 AND token_value = $2",
                    &[&self.app_id, key],
                )
                .await
                .map_err(map_pg_error)?;
            if row.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    async fn get_existing(
        &self,
        client: &tokio_postgres::Client,
        entity: &str,
        entity_model: &EntityModel,
        id: Uuid,
    ) -> Result<Option<Record>, DataError> {
        let sql = format!(
            "SELECT {} FROM {}.{} WHERE {} = $1::text::uuid",
            select_columns(entity_model),
            quote_ident(&self.schema_name),
            quote_ident(entity),
            quote_ident("_id")
        );
        let id_text = id.to_string();
        let row = client
            .query_opt(&sql, &[&id_text])
            .await
            .map_err(map_pg_error)?;
        row.as_ref()
            .map(|row| row_to_record(row, entity_model))
            .transpose()
    }

    async fn schema_state_with_client(
        &self,
        client: &tokio_postgres::Client,
    ) -> Result<SchemaState, DataError> {
        let active_model = self.load_active_model(client).await?;
        let rows = client
            .query(
                "SELECT from_version, to_version, plan_hash, status, details \
                 FROM _dadl.schema_migrations WHERE app_id = $1 ORDER BY id ASC",
                &[&self.app_id],
            )
            .await
            .map_err(map_pg_error)?;
        let mut migrations = Vec::new();
        for row in rows {
            let from_version: Option<i32> = row.try_get(0).map_err(map_pg_error)?;
            let to_version: i32 = row.try_get(1).map_err(map_pg_error)?;
            let plan_hash: String = row.try_get(2).map_err(map_pg_error)?;
            let status: String = row.try_get(3).map_err(map_pg_error)?;
            let details: Option<String> = row.try_get(4).map_err(map_pg_error)?;
            let from_version = from_version
                .map(|value| {
                    u32::try_from(value).map_err(|_| DataError::AdapterFailure {
                        message: format!("negative from_version {value}"),
                    })
                })
                .transpose()?;
            let to_version = u32::try_from(to_version).map_err(|_| DataError::AdapterFailure {
                message: format!("negative to_version {to_version}"),
            })?;
            let status = match status.as_str() {
                "applied" => MigrationStatus::Applied,
                "failed" => MigrationStatus::Failed,
                other => {
                    return Err(DataError::AdapterFailure {
                        message: format!("unknown migration status `{other}`"),
                    });
                }
            };
            migrations.push(MigrationRecord {
                from_version,
                to_version,
                plan_hash,
                status,
                message: details,
            });
        }
        Ok(SchemaState {
            active_model,
            migrations,
        })
    }
}

#[async_trait::async_trait]
impl StoragePort for PostgresStorage {
    fn open_session(&self) -> Option<Box<dyn StoragePort>> {
        Some(Box::new(PostgresStorage {
            pool: self.pool.clone(),
            options: self.options.clone(),
            transaction: None,
            app_id: self.app_id.clone(),
            schema_name: self.schema_name.clone(),
            active_model: self.active_model.clone(),
        }))
    }

    fn provider_ids(&self) -> &'static [&'static str] {
        &["storage:postgres"]
    }

    fn pool_stats(&self) -> Option<dadl_data::PoolStats> {
        let status = self.pool.status();
        Some(dadl_data::PoolStats {
            size: status.size,
            available: status.available,
            max_size: status.max_size,
            waiting: status.waiting,
        })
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
        let isolation_levels = BTreeSet::from([
            IsolationLevel::ReadCommitted,
            IsolationLevel::RepeatableRead,
            IsolationLevel::Serializable,
        ]);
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
        if let Some(client) = self.transaction.as_ref() {
            let client: &tokio_postgres::Client = client;
            self.schema_state_with_client(client).await
        } else {
            let client = self.checkout().await?;
            let client: &tokio_postgres::Client = &client;
            self.schema_state_with_client(client).await
        }
    }

    async fn apply_schema_plan(
        &mut self,
        plan: SchemaPlan,
        options: ApplyOptions,
    ) -> Result<MigrationRecord, DataError> {
        if self.transaction.is_some() {
            return Err(DataError::SchemaConflict {
                message: "schema cannot change while a transaction is open".to_string(),
            });
        }
        let client = self.checkout().await?;
        let client: &tokio_postgres::Client = &client;
        self.capabilities()
            .require_materialized_computed_fields(&plan.target_model)?;
        if plan.target_model.application.id != self.app_id {
            let error = DataError::SchemaConflict {
                message: format!(
                    "plan application id `{}` does not match adapter app id `{}`",
                    plan.target_model.application.id, self.app_id
                ),
            };
            self.record_failed_migration(client, &plan, &error.to_string())
                .await;
            return Err(error);
        }
        match self.apply_plan_inner(client, &plan, options).await {
            Ok(record) => Ok(record),
            Err(error) => {
                self.record_failed_migration(client, &plan, &error.to_string())
                    .await;
                Err(error)
            }
        }
    }

    async fn begin_transaction(&mut self) -> Result<(), DataError> {
        if self.transaction.is_some() {
            return Err(DataError::UnsupportedCapability {
                capability: "nested transactions".to_string(),
            });
        }
        let client = self.checkout().await?;
        if let Err(error) = client.batch_execute("BEGIN").await {
            return Err(map_pg_error(error));
        }
        self.transaction = Some(client);
        Ok(())
    }

    async fn commit_transaction(&mut self) -> Result<(), DataError> {
        let client = self
            .transaction
            .take()
            .ok_or_else(|| DataError::AdapterFailure {
                message: "no active transaction to commit".to_string(),
            })?;
        if let Err(error) = client.batch_execute("COMMIT").await {
            let _ = client.batch_execute("ROLLBACK").await;
            return Err(map_pg_error(error));
        }
        Ok(())
    }

    async fn rollback_transaction(&mut self) -> Result<(), DataError> {
        let client = self
            .transaction
            .take()
            .ok_or_else(|| DataError::AdapterFailure {
                message: "no active transaction to roll back".to_string(),
            })?;
        client
            .batch_execute("ROLLBACK")
            .await
            .map_err(map_pg_error)?;
        Ok(())
    }

    async fn insert(&mut self, entity: &str, record: NewRecord) -> Result<Record, DataError> {
        self.require_transaction()?;
        let client = self.transaction_client()?;
        let entity_model = self.active_entity_model(entity, None)?;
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

        let id = Uuid::new_v4();
        let version = 1i64;
        let extra = record.extra;

        let mut columns = vec![
            quote_ident("_id"),
            quote_ident("_version"),
            quote_ident("_extra"),
        ];
        let mut placeholders = vec![
            "$1::text::uuid".to_string(),
            "$2::text::bigint".to_string(),
            "$3::text::jsonb".to_string(),
        ];
        let mut params: Vec<Option<String>> = vec![
            Some(id.to_string()),
            Some(version.to_string()),
            Some(extra.to_string()),
        ];
        for (name, field_model) in &entity_model.fields {
            if !field_model.has_physical_column() {
                continue;
            }
            let index = params.len() + 1;
            columns.push(quote_ident(name));
            placeholders.push(format!(
                "${index}::text::{}",
                crate::sql::pg_cast(field_model.field_type)
            ));
            params.push(encode_parameter(
                fields.get(name).unwrap_or(&DataValue::Null),
            ));
        }
        let sql = format!(
            "INSERT INTO {}.{} ({}) VALUES ({})",
            quote_ident(&self.schema_name),
            quote_ident(entity),
            columns.join(", "),
            placeholders.join(", ")
        );
        let param_refs: Vec<&(dyn ToSql + Sync)> = params
            .iter()
            .map(|value| value as &(dyn ToSql + Sync))
            .collect();
        client
            .execute(&sql, &param_refs)
            .await
            .map_err(map_pg_error)?;
        if let Some(model) = self.active_model.as_ref() {
            self.refresh_materialized_fields_for(
                client,
                model,
                &BTreeSet::from([(entity.to_string(), id)]),
            )
            .await?;
        }
        let stored = self
            .get_existing(client, entity, &entity_model, id)
            .await?
            .ok_or_else(|| DataError::AdapterFailure {
                message: "inserted record disappeared".to_string(),
            })?;
        Ok(stored)
    }

    async fn get(&mut self, entity: &str, id: RecordId) -> Result<Option<Record>, DataError> {
        let entity_model = self.active_entity_model(entity, Some(id))?;
        if let Some(client) = self.transaction.as_ref() {
            let client: &tokio_postgres::Client = client;
            return self.get_existing(client, entity, &entity_model, id).await;
        }
        let client = self.checkout().await?;
        let client: &tokio_postgres::Client = &client;
        self.get_existing(client, entity, &entity_model, id).await
    }

    async fn update(
        &mut self,
        entity: &str,
        id: RecordId,
        expected_version: i64,
        patch: RecordPatch,
    ) -> Result<Record, DataError> {
        self.require_transaction()?;
        let client = self.transaction_client()?;
        let entity_model = self.active_entity_model(entity, Some(id))?;
        reject_unknown_fields(entity, &entity_model, &patch.fields)?;
        let existing = self
            .get_existing(client, entity, &entity_model, id)
            .await?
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
        let extra = patch.extra.unwrap_or(existing.extra);

        let mut set_clauses = Vec::new();
        let mut params: Vec<Option<String>> = Vec::new();
        for (name, field_model) in &entity_model.fields {
            if !field_model.has_physical_column() {
                continue;
            }
            params.push(encode_parameter(
                fields.get(name).unwrap_or(&DataValue::Null),
            ));
            let index = params.len();
            set_clauses.push(format!(
                "{} = ${index}::text::{}",
                quote_ident(name),
                crate::sql::pg_cast(field_model.field_type)
            ));
        }
        params.push(Some(extra.to_string()));
        let extra_index = params.len();
        set_clauses.push(format!(
            "{} = ${extra_index}::text::jsonb",
            quote_ident("_extra")
        ));
        set_clauses.push(format!(
            "{} = {} + 1",
            quote_ident("_version"),
            quote_ident("_version")
        ));

        params.push(Some(id.to_string()));
        let id_index = params.len();
        params.push(Some(expected_version.to_string()));
        let version_index = params.len();
        let sql = format!(
            "UPDATE {}.{} SET {} WHERE {} = ${id_index}::text::uuid AND {} = ${version_index}::text::bigint",
            quote_ident(&self.schema_name),
            quote_ident(entity),
            set_clauses.join(", "),
            quote_ident("_id"),
            quote_ident("_version")
        );
        let param_refs: Vec<&(dyn ToSql + Sync)> = params
            .iter()
            .map(|value| value as &(dyn ToSql + Sync))
            .collect();
        let affected = client
            .execute(&sql, &param_refs)
            .await
            .map_err(map_pg_error)?;
        if affected == 0 {
            return Err(DataError::ConcurrencyConflict {
                entity: entity.to_string(),
                id,
                expected_version,
                actual_version: None,
            });
        }
        if let Some(model) = self.active_model.as_ref() {
            self.refresh_materialized_fields_for(
                client,
                model,
                &BTreeSet::from([(entity.to_string(), id)]),
            )
            .await?;
        }
        let stored = self
            .get_existing(client, entity, &entity_model, id)
            .await?
            .ok_or_else(|| DataError::AdapterFailure {
                message: "updated record disappeared".to_string(),
            })?;
        Ok(stored)
    }

    async fn delete(
        &mut self,
        entity: &str,
        id: RecordId,
        expected_version: i64,
    ) -> Result<(), DataError> {
        self.require_transaction()?;
        let client = self.transaction_client()?;
        let entity_model = self.active_entity_model(entity, Some(id))?;
        let existing = self
            .get_existing(client, entity, &entity_model, id)
            .await?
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
        let sql = format!(
            "DELETE FROM {}.{} WHERE {} = $1::text::uuid AND {} = $2::text::bigint",
            quote_ident(&self.schema_name),
            quote_ident(entity),
            quote_ident("_id"),
            quote_ident("_version")
        );
        let id_text = id.to_string();
        let version_text = expected_version.to_string();
        let affected = client
            .execute(&sql, &[&id_text, &version_text])
            .await
            .map_err(map_pg_error)?;
        if affected == 0 {
            return Err(DataError::ConcurrencyConflict {
                entity: entity.to_string(),
                id,
                expected_version,
                actual_version: None,
            });
        }
        Ok(())
    }

    async fn query(&mut self, entity: &str, query: &Query) -> Result<Page<Record>, DataError> {
        if let Some(client) = self.transaction.as_ref() {
            let client: &tokio_postgres::Client = client;
            return self.query_with_client(client, entity, query).await;
        }
        let client = self.checkout().await?;
        let client: &tokio_postgres::Client = &client;
        self.query_with_client(client, entity, query).await
    }

    async fn append_workflow_audit(
        &mut self,
        entry: NewWorkflowAuditEntry,
    ) -> Result<WorkflowAuditEntry, DataError> {
        self.require_transaction()?;
        let _ = self.active_entity_model(&entry.entity, Some(entry.record_id))?;
        let client = self.transaction_client()?;
        let record_id = entry.record_id.to_string();
        let actor_id = entry.actor_id.map(|id| id.to_string());
        let row = client
            .query_one(
                "INSERT INTO _dadl.workflow_audit \
                 (app_id, entity, record_id, from_state, to_state, actor_id, actor_role) \
                 VALUES ($1, $2, $3::text::uuid, $4, $5, $6::text::uuid, $7) \
                 RETURNING id::text, occurred_at::text",
                &[
                    &self.app_id,
                    &entry.entity,
                    &record_id,
                    &entry.from_state,
                    &entry.to_state,
                    &actor_id,
                    &entry.actor_role,
                ],
            )
            .await
            .map_err(map_pg_error)?;
        let id_text: String = row.try_get(0).map_err(map_pg_error)?;
        let id = id_text
            .parse::<i64>()
            .map_err(|error| DataError::AdapterFailure {
                message: format!("invalid workflow audit id `{id_text}`: {error}"),
            })?;
        let occurred_at: String = row.try_get(1).map_err(map_pg_error)?;
        Ok(WorkflowAuditEntry {
            id,
            entity: entry.entity,
            record_id: entry.record_id,
            from_state: entry.from_state,
            to_state: entry.to_state,
            actor_id: entry.actor_id,
            actor_role: entry.actor_role,
            occurred_at,
        })
    }

    async fn workflow_history(
        &mut self,
        entity: &str,
        record_id: RecordId,
        page: PageRequest,
    ) -> Result<Page<WorkflowAuditEntry>, DataError> {
        let _ = self.active_entity_model(entity, Some(record_id))?;
        if let Some(client) = self.transaction.as_ref() {
            let client: &tokio_postgres::Client = client;
            return self
                .workflow_history_with_client(client, entity, record_id, page)
                .await;
        }
        let client = self.checkout().await?;
        let client: &tokio_postgres::Client = &client;
        self.workflow_history_with_client(client, entity, record_id, page)
            .await
    }

    async fn try_acquire_maintenance_lock(&mut self, lock_name: &str) -> Result<bool, DataError> {
        self.require_transaction()?;
        let client = self.transaction_client()?;
        let row = client
            .query_one(
                "SELECT pg_try_advisory_xact_lock(hashtext($1), hashtext($2))",
                &[&self.app_id, &lock_name],
            )
            .await
            .map_err(map_pg_error)?;
        row.try_get(0).map_err(map_pg_error)
    }

    async fn prune_workflow_audit(&mut self, older_than_days: u32) -> Result<usize, DataError> {
        self.require_transaction()?;
        let client = self.transaction_client()?;
        let days = older_than_days.to_string();
        let affected = client
            .execute(
                "DELETE FROM _dadl.workflow_audit \
                 WHERE app_id = $1 \
                   AND occurred_at < clock_timestamp() - ($2::text || ' days')::interval",
                &[&self.app_id, &days],
            )
            .await
            .map_err(map_pg_error)?;
        Ok(affected as usize)
    }

    async fn is_token_revoked(
        &mut self,
        token_hash: &str,
        token_id: Option<&str>,
    ) -> Result<bool, DataError> {
        let keys = dadl_data::revocation_keys(token_hash, token_id);
        if let Some(client) = self.transaction.as_ref() {
            let client: &tokio_postgres::Client = client;
            return self.is_token_revoked_with_client(client, &keys).await;
        }
        let client = self.checkout().await?;
        let client: &tokio_postgres::Client = &client;
        self.is_token_revoked_with_client(client, &keys).await
    }

    async fn revoke_token(
        &mut self,
        token_hash: &str,
        token_id: Option<&str>,
    ) -> Result<(), DataError> {
        self.require_transaction()?;
        let client = self.transaction_client()?;
        for key in dadl_data::revocation_keys(token_hash, token_id) {
            client
                .execute(
                    "INSERT INTO _dadl.revoked_tokens (app_id, token_value) \
                     VALUES ($1, $2) ON CONFLICT (app_id, token_value) DO NOTHING",
                    &[&self.app_id, &key],
                )
                .await
                .map_err(map_pg_error)?;
        }
        Ok(())
    }

    async fn take_rate_limit(
        &mut self,
        bucket: &str,
        capacity: f64,
        refill_per_second: f64,
    ) -> Result<Option<bool>, DataError> {
        if !capacity.is_finite()
            || !refill_per_second.is_finite()
            || capacity <= 0.0
            || refill_per_second <= 0.0
        {
            return Err(DataError::AdapterFailure {
                message: "rate limit capacity and refill must be positive finite numbers"
                    .to_string(),
            });
        }
        if let Some(client) = self.transaction.as_ref() {
            let client: &tokio_postgres::Client = client;
            return self
                .take_rate_limit_with_client(client, bucket, capacity, refill_per_second)
                .await;
        }
        let client = self.checkout().await?;
        let client: &tokio_postgres::Client = &client;
        self.take_rate_limit_with_client(client, bucket, capacity, refill_per_second)
            .await
    }
}

impl PostgresStorage {
    async fn workflow_history_with_client(
        &self,
        client: &tokio_postgres::Client,
        entity: &str,
        record_id: Uuid,
        page: PageRequest,
    ) -> Result<Page<WorkflowAuditEntry>, DataError> {
        let id_text = record_id.to_string();
        let record_sql = format!(
            "SELECT 1 FROM {}.{} WHERE {} = $1::text::uuid",
            quote_ident(&self.schema_name),
            quote_ident(entity),
            quote_ident("_id")
        );
        let record_row = client
            .query_opt(&record_sql, &[&id_text])
            .await
            .map_err(map_pg_error)?;
        if record_row.is_none() {
            return Err(DataError::NotFound {
                entity: entity.to_string(),
                id: Some(record_id),
            });
        }
        let count_row = client
            .query_one(
                "SELECT COUNT(*)::text FROM _dadl.workflow_audit \
                 WHERE app_id = $1 AND entity = $2 AND record_id = $3::text::uuid",
                &[&self.app_id, &entity, &id_text],
            )
            .await
            .map_err(map_pg_error)?;
        let total_text: String = count_row.try_get(0).map_err(map_pg_error)?;
        let total = total_text
            .parse::<usize>()
            .map_err(|error| DataError::AdapterFailure {
                message: format!("invalid workflow audit count `{total_text}`: {error}"),
            })?;
        let page_sql = format!(
            "SELECT id::text, entity, record_id::text, from_state, to_state, \
                    actor_id::text, actor_role, occurred_at::text \
             FROM _dadl.workflow_audit \
             WHERE app_id = $1 AND entity = $2 AND record_id = $3::text::uuid \
             ORDER BY id ASC LIMIT {} OFFSET {}",
            page.limit, page.offset
        );
        let rows = client
            .query(&page_sql, &[&self.app_id, &entity, &id_text])
            .await
            .map_err(map_pg_error)?;
        let mut items = Vec::with_capacity(rows.len());
        for row in rows {
            let id_text: String = row.try_get(0).map_err(map_pg_error)?;
            let id = id_text
                .parse::<i64>()
                .map_err(|error| DataError::AdapterFailure {
                    message: format!("invalid workflow audit id `{id_text}`: {error}"),
                })?;
            let item_entity: String = row.try_get(1).map_err(map_pg_error)?;
            let record_id_text: String = row.try_get(2).map_err(map_pg_error)?;
            let item_record_id =
                record_id_text
                    .parse::<Uuid>()
                    .map_err(|error| DataError::AdapterFailure {
                        message: format!(
                            "invalid workflow audit record id `{record_id_text}`: {error}"
                        ),
                    })?;
            let from_state: String = row.try_get(3).map_err(map_pg_error)?;
            let to_state: String = row.try_get(4).map_err(map_pg_error)?;
            let actor_id_text: Option<String> = row.try_get(5).map_err(map_pg_error)?;
            let actor_id = actor_id_text
                .map(|text| {
                    text.parse::<Uuid>()
                        .map_err(|error| DataError::AdapterFailure {
                            message: format!("invalid workflow audit actor id `{text}`: {error}"),
                        })
                })
                .transpose()?;
            let actor_role: Option<String> = row.try_get(6).map_err(map_pg_error)?;
            let occurred_at: String = row.try_get(7).map_err(map_pg_error)?;
            items.push(WorkflowAuditEntry {
                id,
                entity: item_entity,
                record_id: item_record_id,
                from_state,
                to_state,
                actor_id,
                actor_role,
                occurred_at,
            });
        }
        Ok(Page {
            items,
            total,
            limit: page.limit,
            offset: page.offset,
        })
    }

    async fn query_with_client(
        &self,
        client: &tokio_postgres::Client,
        entity: &str,
        query: &Query,
    ) -> Result<Page<Record>, DataError> {
        let model = self
            .active_model
            .as_ref()
            .ok_or_else(|| DataError::SchemaConflict {
                message: "no active schema".to_string(),
            })?;
        let entity_model = model
            .entities
            .get(entity)
            .ok_or_else(|| DataError::InvalidQuery {
                message: format!("unknown entity `{entity}`"),
            })?;
        let capabilities = self.capabilities();
        validate_query(entity_model, query, &capabilities)?;
        let built = build_query(&self.schema_name, entity, model, query)?;
        let count_param_refs: Vec<&(dyn ToSql + Sync)> = built
            .count_params
            .iter()
            .map(|value| value as &(dyn ToSql + Sync))
            .collect();
        let param_refs: Vec<&(dyn ToSql + Sync)> = built
            .params
            .iter()
            .map(|value| value as &(dyn ToSql + Sync))
            .collect();
        let count_row = client
            .query_one(&built.count_sql, &count_param_refs)
            .await
            .map_err(map_pg_error)?;
        let total_text: String = count_row.try_get(0).map_err(map_pg_error)?;
        let total = total_text
            .parse::<usize>()
            .map_err(|error| DataError::AdapterFailure {
                message: format!("invalid count `{total_text}`: {error}"),
            })?;
        let rows = client
            .query(&built.page_sql, &param_refs)
            .await
            .map_err(map_pg_error)?;
        let items = rows
            .iter()
            .map(|row| row_to_record_projected(row, entity_model, query.projection.as_deref()))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Page {
            items,
            total,
            limit: query.page.limit,
            offset: query.page.offset,
        })
    }
}

fn build_pool(
    database_url: &str,
    options: &PostgresOptions,
) -> Result<deadpool_postgres::Pool, DataError> {
    let mut pg_config = database_url
        .parse::<tokio_postgres::Config>()
        .map_err(|error| DataError::AdapterFailure {
            message: format!("invalid PostgreSQL database URL: {error}"),
        })?;
    let timeout = Duration::from_secs(options.connect_timeout_seconds);
    pg_config.connect_timeout(timeout);
    let manager = match options.tls {
        PostgresTlsMode::Disable => {
            pg_config.ssl_mode(SslMode::Disable);
            deadpool_postgres::Manager::new(pg_config, tokio_postgres::NoTls)
        }
        PostgresTlsMode::Require => {
            pg_config.ssl_mode(SslMode::Require);
            let connector = native_tls::TlsConnector::builder()
                .danger_accept_invalid_certs(true)
                .danger_accept_invalid_hostnames(true)
                .build()
                .map_err(|error| DataError::AdapterFailure {
                    message: format!("failed to build PostgreSQL TLS connector: {error}"),
                })?;
            deadpool_postgres::Manager::new(
                pg_config,
                postgres_native_tls::MakeTlsConnector::new(connector),
            )
        }
        PostgresTlsMode::VerifyFull => {
            pg_config.ssl_mode(SslMode::Require);
            let mut builder = native_tls::TlsConnector::builder();
            if let Some(certificate) = options.load_ca_certificate()? {
                builder.add_root_certificate(certificate);
            }
            let connector = builder.build().map_err(|error| DataError::AdapterFailure {
                message: format!("failed to build PostgreSQL TLS connector: {error}"),
            })?;
            deadpool_postgres::Manager::new(
                pg_config,
                postgres_native_tls::MakeTlsConnector::new(connector),
            )
        }
    };
    deadpool_postgres::Pool::builder(manager)
        .max_size(options.pool_size)
        .wait_timeout(Some(timeout))
        .create_timeout(Some(timeout))
        .runtime(deadpool_postgres::Runtime::Tokio1)
        .build()
        .map_err(|error| DataError::AdapterFailure {
            message: format!("failed to build PostgreSQL connection pool: {error}"),
        })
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

fn hex_sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn map_pg_error(error: tokio_postgres::Error) -> DataError {
    if let Some(db_error) = error.as_db_error() {
        let code = db_error.code().code();
        let message = db_error.message().to_string();
        return match code {
            "23505" => DataError::ConstraintViolation {
                kind: ConstraintKind::Unique,
                message,
            },
            "23503" => DataError::ConstraintViolation {
                kind: ConstraintKind::ForeignKey,
                message,
            },
            "23502" => DataError::ConstraintViolation {
                kind: ConstraintKind::NotNull,
                message,
            },
            "23514" | "22P02" | "22007" | "22008" => DataError::ConstraintViolation {
                kind: ConstraintKind::Check,
                message,
            },
            "42P01" | "42703" | "42P07" | "42701" | "42601" | "42883" => {
                DataError::SchemaConflict { message }
            }
            other => DataError::AdapterFailure {
                message: format!("{other}: {message}"),
            },
        };
    }
    DataError::AdapterFailure {
        message: error.to_string(),
    }
}

fn row_to_record(row: &Row, entity_model: &EntityModel) -> Result<Record, DataError> {
    row_to_record_projected(row, entity_model, None)
}

fn row_to_record_projected(
    row: &Row,
    entity_model: &EntityModel,
    projection: Option<&[String]>,
) -> Result<Record, DataError> {
    let id_text: String = row.try_get(0).map_err(map_pg_error)?;
    let version_text: String = row.try_get(1).map_err(map_pg_error)?;
    let extra_text: String = row.try_get(2).map_err(map_pg_error)?;
    let id = Uuid::parse_str(&id_text).map_err(|error| DataError::AdapterFailure {
        message: format!("invalid uuid `{id_text}`: {error}"),
    })?;
    let version = version_text
        .parse::<i64>()
        .map_err(|error| DataError::AdapterFailure {
            message: format!("invalid version `{version_text}`: {error}"),
        })?;
    let extra: Value =
        serde_json::from_str(&extra_text).map_err(|error| DataError::AdapterFailure {
            message: format!("invalid extra json: {error}"),
        })?;
    let mut fields = BTreeMap::new();
    let mut index = 3;
    let projected: Option<BTreeSet<&str>> =
        projection.map(|fields| fields.iter().map(String::as_str).collect());
    for (name, field_model) in entity_model.fields.iter() {
        if !field_model.has_physical_column() {
            continue;
        }
        if let Some(projected) = &projected
            && !projected.contains(name.as_str())
        {
            continue;
        }
        let text: Option<String> = row.try_get(index).map_err(map_pg_error)?;
        index += 1;
        fields.insert(name.clone(), decode_value(field_model.field_type, text)?);
    }
    Ok(Record {
        id,
        version,
        extra,
        fields,
    })
}

fn reject_unknown_fields(
    entity: &str,
    entity_model: &EntityModel,
    fields: &BTreeMap<String, DataValue>,
) -> Result<(), DataError> {
    for field in fields.keys() {
        match entity_model.fields.get(field) {
            None => {
                return Err(DataError::SchemaConflict {
                    message: format!("unknown field `{field}` for entity `{entity}`"),
                });
            }
            Some(field_model) if field_model.is_computed() => {
                return Err(DataError::SchemaConflict {
                    message: format!(
                        "computed field `{field}` for entity `{entity}` cannot be written"
                    ),
                });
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
    let value =
        match default {
            DefaultValue::Boolean(value) => DataValue::Boolean(*value),
            DefaultValue::Integer(value) => DataValue::Integer(*value),
            DefaultValue::String(value)
            | DefaultValue::Decimal(value)
            | DefaultValue::Date(value)
            | DefaultValue::DateTime(value) => match field_model.field_type {
                FieldType::Decimal => DataValue::Decimal(value.clone()),
                FieldType::Date => DataValue::Date(value.clone()),
                FieldType::Datetime => DataValue::DateTime(value.clone()),
                FieldType::Reference => DataValue::Uuid(Uuid::parse_str(value).map_err(|_| {
                    DataError::SchemaConflict {
                        message: format!("reference default for `{entity}.{field}` is not a UUID"),
                    }
                })?),
                FieldType::Integer => {
                    DataValue::Integer(value.parse().map_err(|_| DataError::SchemaConflict {
                        message: format!("integer default for `{entity}.{field}` is invalid"),
                    })?)
                }
                FieldType::Boolean => DataValue::Boolean(matches!(value.as_str(), "true" | "TRUE")),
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
            return Err(DataError::SchemaConflict {
                message: format!("unknown field `{field}` for entity `{entity}`"),
            });
        }
    }
    for (name, field_model) in &entity_model.fields {
        if field_model.is_computed() {
            continue;
        }
        let value = fields.get(name).unwrap_or(&DataValue::Null);
        if field_model.required && value.is_null() {
            return Err(DataError::ConstraintViolation {
                kind: ConstraintKind::NotNull,
                message: format!("field `{entity}.{name}` is required"),
            });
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
        return Err(DataError::ConstraintViolation {
            kind: ConstraintKind::Check,
            message,
        });
    }
    Ok(())
}

fn is_valid_decimal_literal(value: &str) -> bool {
    let rest = value.strip_prefix(['+', '-']).unwrap_or(value);
    if rest.is_empty() {
        return false;
    }
    let mut parts = rest.split('.');
    let integer = parts.next().unwrap_or("");
    let fraction = parts.next();
    if parts.next().is_some() {
        return false;
    }
    if integer.is_empty() && fraction.is_none() {
        return false;
    }
    if !integer.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    match fraction {
        Some(fraction) => {
            !fraction.is_empty() && fraction.bytes().all(|byte| byte.is_ascii_digit())
        }
        None => !integer.is_empty(),
    }
}

fn validate_query(
    entity_model: &EntityModel,
    query: &Query,
    capabilities: &StorageCapabilities,
) -> Result<(), DataError> {
    if query.page.limit == 0 || query.page.limit > PageRequest::MAX_LIMIT {
        return Err(DataError::InvalidQuery {
            message: format!(
                "page limit must be between 1 and {}",
                PageRequest::MAX_LIMIT
            ),
        });
    }
    if let Some(filter) = &query.filter {
        validate_filter(entity_model, filter, capabilities)?;
    }
    for sort in &query.sort {
        query_field_model(entity_model, &sort.field)?;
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
        .ok_or_else(|| DataError::InvalidQuery {
            message: format!("unknown query field `{field}`"),
        })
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
            let filter_operator = filter_operator_for(*operator);
            if !capabilities.filter_operators.contains(&filter_operator) {
                return Err(DataError::InvalidQuery {
                    message: format!("unsupported filter operator {filter_operator:?}"),
                });
            }
            if is_ordering_operator(*operator)
                && matches!(
                    field_model.field_type,
                    FieldType::Boolean | FieldType::Reference
                )
            {
                return Err(DataError::InvalidQuery {
                    message: format!("ordering operator is not supported for field `{field}`"),
                });
            }
            validate_literal(field, field_model, value)?;
        }
        Filter::In { field, values } => {
            let field_model = query_field_model(entity_model, field)?;
            if !capabilities.filter_operators.contains(&FilterOperator::In) {
                return Err(DataError::InvalidQuery {
                    message: "unsupported filter operator In".to_string(),
                });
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
                return Err(DataError::InvalidQuery {
                    message: "unsupported filter operator IsNull".to_string(),
                });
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

fn filter_operator_for(operator: ComparisonOperator) -> FilterOperator {
    match operator {
        ComparisonOperator::Eq => FilterOperator::Eq,
        ComparisonOperator::Ne => FilterOperator::Ne,
        ComparisonOperator::Lt => FilterOperator::Lt,
        ComparisonOperator::Lte => FilterOperator::Lte,
        ComparisonOperator::Gt => FilterOperator::Gt,
        ComparisonOperator::Gte => FilterOperator::Gte,
    }
}

fn is_ordering_operator(operator: ComparisonOperator) -> bool {
    !matches!(operator, ComparisonOperator::Eq | ComparisonOperator::Ne)
}

fn validate_literal(
    field: &str,
    field_model: &FieldModel,
    value: &DataValue,
) -> Result<(), DataError> {
    if value.is_null() {
        return Err(DataError::InvalidQuery {
            message: format!("null filter value for `{field}` must use IsNull"),
        });
    }
    validate_field_value("filter", field, field_model, value).map_err(|error| {
        DataError::InvalidQuery {
            message: error.to_string(),
        }
    })
}

trait DataValueExt {
    fn is_null(&self) -> bool;
    fn kind_name(&self) -> &'static str;
}

impl DataValueExt for DataValue {
    fn is_null(&self) -> bool {
        matches!(self, DataValue::Null)
    }

    fn kind_name(&self) -> &'static str {
        match self {
            DataValue::Null => "null",
            DataValue::Boolean(_) => "boolean",
            DataValue::Integer(_) => "integer",
            DataValue::Decimal(_) => "decimal",
            DataValue::String(_) => "string",
            DataValue::Date(_) => "date",
            DataValue::DateTime(_) => "datetime",
            DataValue::Uuid(_) => "uuid",
        }
    }
}
