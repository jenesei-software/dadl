use crate::computed::{EntityComputed, build_computed_runtimes};
use crate::error::RuntimeError;
use crate::metrics::Metrics;
use crate::security::{RateLimiter, SecurityOptions, validate_cors_origins};
use dadl_analyzer::check_document;
use dadl_data::{ApplyOptions, DataValue, SchemaPlanner, SchemaState, StoragePort};
use dadl_kernel::{Lockfile, default_lockfile_path};
use dadl_model::ApplicationModel;
use dadl_parser::DocumentFormat;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex as StdMutex, RwLock};
use tokio::sync::{Mutex, MutexGuard};

/// Options controlling runtime schema synchronization and HTTP security.
#[derive(Debug, Clone, Default)]
pub struct RuntimeOptions {
    pub allow_destructive: bool,
    pub backfills: BTreeMap<String, DataValue>,
    pub security: SecurityOptions,
    /// Optional model file path watched for hot reloads.
    pub model_watch_path: Option<PathBuf>,
    /// Polling interval in seconds for model hot reload (0 disables watcher).
    pub model_watch_interval_seconds: u64,
}

/// HTTP Runtime state shared by API handlers.
#[derive(Clone)]
pub struct Runtime {
    pub(crate) inner: Arc<RuntimeInner>,
}

pub(crate) struct RuntimeInner {
    pub(crate) storage: Mutex<Box<dyn StoragePort>>,
    pub(crate) model: RwLock<Arc<ApplicationModel>>,
    pub(crate) computed: RwLock<Arc<BTreeMap<String, EntityComputed>>>,
    pub(crate) allow_destructive: bool,
    pub(crate) backfills: BTreeMap<String, DataValue>,
    pub(crate) security: SecurityOptions,
    pub(crate) oidc: crate::oidc::OidcState,
    pub(crate) revoked_tokens: StdMutex<BTreeSet<String>>,
    pub(crate) rate_limiter: Option<RateLimiter>,
    pub(crate) metrics: Metrics,
}

/// Lease of storage for one request: either an independent adapter session or the
/// exclusive locked base storage for adapters without session support.
pub(crate) enum StorageLease<'a> {
    Session(Box<dyn StoragePort>),
    Exclusive(MutexGuard<'a, Box<dyn StoragePort>>),
}

impl StorageLease<'_> {
    pub(crate) fn as_port(&mut self) -> &mut dyn StoragePort {
        match self {
            Self::Session(session) => session.as_mut(),
            Self::Exclusive(guard) => &mut ***guard,
        }
    }
}

impl Runtime {
    /// Create a runtime, synchronize the schema to storage, and prepare computed fields.
    pub async fn new(
        mut storage: Box<dyn StoragePort>,
        model: ApplicationModel,
        options: RuntimeOptions,
    ) -> Result<Self, RuntimeError> {
        if options
            .security
            .token_secret
            .as_deref()
            .is_some_and(|secret| secret.is_empty())
        {
            return Err(RuntimeError::Config(
                "token secret must not be empty".to_string(),
            ));
        }
        if options
            .security
            .dev_token
            .as_deref()
            .is_some_and(|token| token.trim().is_empty())
        {
            return Err(RuntimeError::Config(
                "dev token must not be empty".to_string(),
            ));
        }
        validate_cors_origins(&options.security.cors_origins)?;
        crate::oidc::validate_oidc_config(&options.security).map_err(RuntimeError::Config)?;
        if let Some((cert, key)) = load_tls_material(&options.security)? {
            native_tls::Identity::from_pkcs8(&cert, &key).map_err(|error| {
                RuntimeError::Config(format!("invalid TLS certificate/key PEM: {error}"))
            })?;
        }
        if options.security.rate_limit_shared {
            if options
                .security
                .rate_limit_rps
                .filter(|rps| *rps > 0)
                .is_none()
            {
                return Err(RuntimeError::Config(
                    "shared rate limiting requires a positive `--rate-limit-rps`".to_string(),
                ));
            }
            if !storage.provider_ids().contains(&"storage:postgres") {
                return Err(RuntimeError::Config(
                    "shared rate limiting requires the PostgreSQL storage adapter".to_string(),
                ));
            }
        }
        let required_plugins =
            required_model_plugins(&model, storage.provider_ids()).map_err(RuntimeError::Config)?;
        for plugin_id in required_plugins {
            if !model.plugins.iter().any(|enabled| enabled == plugin_id) {
                return Err(RuntimeError::Config(format!(
                    "model requires enabled plugin `{plugin_id}`"
                )));
            }
        }
        let rate_limit_per_ip = options.security.rate_limit_per_ip;
        let rate_limiter = options
            .security
            .rate_limit_rps
            .filter(|rps| *rps > 0)
            .map(|rps| RateLimiter::new(rps, rate_limit_per_ip));
        let state = storage
            .schema_state()
            .await
            .map_err(RuntimeError::Storage)?;
        let active = state.active_model;
        let effective_model = match &active {
            Some(active_model)
                if canonical_without_version(active_model) == canonical_without_version(&model) =>
            {
                active_model.clone()
            }
            _ => {
                let mut target = model.clone();
                if let Some(active_model) = &active {
                    target.version = active_model.version.checked_add(1).ok_or_else(|| {
                        RuntimeError::Computed("model version overflow".to_string())
                    })?;
                }
                let plan = SchemaPlanner::plan_with_backfills(
                    active.as_ref(),
                    &target,
                    &options.backfills,
                );
                storage
                    .apply_schema_plan(
                        plan,
                        ApplyOptions {
                            allow_destructive: options.allow_destructive,
                        },
                    )
                    .await
                    .map_err(RuntimeError::Storage)?;
                target
            }
        };
        if let Some(retention_days) = options.security.audit_retention_days {
            prune_audit_with_storage(storage.as_mut(), retention_days).await?;
        }
        let retention_days = options.security.audit_retention_days;
        let retention_interval_seconds = options.security.audit_retention_interval_seconds;
        let model_watch_path = options.model_watch_path.clone();
        let model_watch_interval_seconds = options.model_watch_interval_seconds;
        let allow_destructive = options.allow_destructive;
        let backfills = options.backfills.clone();
        let computed = build_computed_runtimes(&effective_model).map_err(RuntimeError::Computed)?;
        let runtime = Self {
            inner: Arc::new(RuntimeInner {
                storage: Mutex::new(storage),
                model: RwLock::new(Arc::new(effective_model)),
                computed: RwLock::new(Arc::new(computed)),
                allow_destructive,
                backfills,
                security: options.security,
                oidc: crate::oidc::OidcState::default(),
                revoked_tokens: StdMutex::new(BTreeSet::new()),
                rate_limiter,
                metrics: Metrics::default(),
            }),
        };
        if let Some(days) = retention_days
            && retention_interval_seconds > 0
            && let Ok(handle) = tokio::runtime::Handle::try_current()
        {
            let weak = Arc::downgrade(&runtime.inner);
            let interval = std::time::Duration::from_secs(retention_interval_seconds);
            handle.spawn(async move {
                let mut ticker = tokio::time::interval(interval);
                ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                // Consume the immediate interval tick: startup pruning already ran.
                ticker.tick().await;
                loop {
                    ticker.tick().await;
                    let Some(inner) = weak.upgrade() else {
                        break;
                    };
                    let runtime = Runtime { inner };
                    let _ = prune_audit_once(&runtime, days).await;
                }
            });
        }
        if let Some(path) = model_watch_path
            && model_watch_interval_seconds > 0
            && let Ok(handle) = tokio::runtime::Handle::try_current()
        {
            let weak = Arc::downgrade(&runtime.inner);
            let interval = std::time::Duration::from_secs(model_watch_interval_seconds);
            let mut last_source = std::fs::read_to_string(&path).ok();
            handle.spawn(async move {
                let mut ticker = tokio::time::interval(interval);
                ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                ticker.tick().await;
                loop {
                    ticker.tick().await;
                    let Some(inner) = weak.upgrade() else {
                        break;
                    };
                    let Ok(source) = std::fs::read_to_string(&path) else {
                        continue;
                    };
                    if last_source.as_deref() == Some(source.as_str()) {
                        continue;
                    }
                    last_source = Some(source.clone());
                    let Some(format) = DocumentFormat::from_path(&path) else {
                        continue;
                    };
                    let Ok(model) = load_model_str(&source, format) else {
                        continue;
                    };
                    if verify_model_lockfile(&path, &model).is_err() {
                        continue;
                    }
                    let runtime = Runtime { inner };
                    let _ = runtime.reload_model(model).await;
                }
            });
        }
        Ok(runtime)
    }

    pub fn model(&self) -> Arc<ApplicationModel> {
        self.inner
            .model
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub(crate) fn computed_runtimes(&self) -> Arc<BTreeMap<String, EntityComputed>> {
        self.inner
            .computed
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Hot-reload the active model: apply schema changes and swap model/computed state.
    /// Returns `false` when canonical content is unchanged; errors leave prior state.
    pub async fn reload_model(&self, model: ApplicationModel) -> Result<bool, RuntimeError> {
        let current = self.model();
        if canonical_without_version(&current) == canonical_without_version(&model) {
            return Ok(false);
        }
        let mut storage = self.inner.storage.lock().await;
        let state = storage
            .schema_state()
            .await
            .map_err(RuntimeError::Storage)?;
        let active = state.active_model;
        let mut target = model;
        if let Some(active_model) = &active {
            target.version = active_model
                .version
                .checked_add(1)
                .ok_or_else(|| RuntimeError::Computed("model version overflow".to_string()))?;
        }
        let plan =
            SchemaPlanner::plan_with_backfills(active.as_ref(), &target, &self.inner.backfills);
        storage
            .apply_schema_plan(
                plan,
                ApplyOptions {
                    allow_destructive: self.inner.allow_destructive,
                },
            )
            .await
            .map_err(RuntimeError::Storage)?;
        let computed = build_computed_runtimes(&target).map_err(RuntimeError::Computed)?;
        *self
            .inner
            .model
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Arc::new(target);
        *self
            .inner
            .computed
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Arc::new(computed);
        Ok(true)
    }

    pub(crate) async fn storage_lease(&self) -> StorageLease<'_> {
        let guard = self.inner.storage.lock().await;
        if let Some(session) = guard.open_session() {
            drop(guard);
            StorageLease::Session(session)
        } else {
            StorageLease::Exclusive(guard)
        }
    }

    /// Read the active schema state and migration history from storage.
    pub async fn schema_state(&self) -> Result<SchemaState, RuntimeError> {
        let mut lease = self.storage_lease().await;
        lease
            .as_port()
            .schema_state()
            .await
            .map_err(RuntimeError::Storage)
    }

    pub fn router(&self) -> axum::Router {
        crate::api::router(self.clone())
    }

    /// Build a router that also serves built web runtime assets from `web_dir`
    /// with SPA fallback to `index.html`.
    pub fn router_with_web_dir(&self, web_dir: &Path) -> Result<axum::Router, RuntimeError> {
        if !web_dir.is_dir() {
            return Err(RuntimeError::Io(format!(
                "web directory `{}` does not exist or is not a directory",
                web_dir.display()
            )));
        }
        Ok(crate::web::attach_web_dir(self.router(), web_dir))
    }
}

/// Serve a runtime router on `bind`, optionally hosting built web assets from `web_dir`.
type TlsMaterial = (Vec<u8>, Vec<u8>);

pub(crate) fn load_tls_material(
    security: &SecurityOptions,
) -> Result<Option<TlsMaterial>, RuntimeError> {
    match (&security.tls_cert_pem, &security.tls_key_pem) {
        (None, None) => Ok(None),
        (Some(cert_path), Some(key_path)) => {
            let cert = std::fs::read(cert_path).map_err(|error| {
                RuntimeError::Config(format!(
                    "cannot read TLS certificate `{}`: {error}",
                    cert_path.display()
                ))
            })?;
            let key = std::fs::read(key_path).map_err(|error| {
                RuntimeError::Config(format!(
                    "cannot read TLS private key `{}`: {error}",
                    key_path.display()
                ))
            })?;
            Ok(Some((cert, key)))
        }
        _ => Err(RuntimeError::Config(
            "TLS requires both `--tls-cert` and `--tls-key`".to_string(),
        )),
    }
}

struct TlsListener {
    listener: tokio::net::TcpListener,
    acceptor: tokio_native_tls::TlsAcceptor,
}

impl axum::serve::Listener for TlsListener {
    type Io = tokio_native_tls::TlsStream<tokio::net::TcpStream>;
    type Addr = std::net::SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        loop {
            match self.listener.accept().await {
                Ok((stream, address)) => match self.acceptor.accept(stream).await {
                    Ok(tls_stream) => return (tls_stream, address),
                    Err(_) => continue,
                },
                Err(_) => {
                    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                }
            }
        }
    }

    fn local_addr(&self) -> std::io::Result<Self::Addr> {
        self.listener.local_addr()
    }
}

pub async fn serve(
    runtime: Runtime,
    bind: &str,
    web_dir: Option<&Path>,
) -> Result<(), RuntimeError> {
    let tls_material = load_tls_material(&runtime.inner.security)?;
    let app = match web_dir {
        Some(web_dir) => runtime.router_with_web_dir(web_dir)?,
        None => runtime.router(),
    };
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .map_err(|error| RuntimeError::Bind(format!("cannot bind `{bind}`: {error}")))?;
    if let Some((cert, key)) = tls_material {
        let identity = native_tls::Identity::from_pkcs8(&cert, &key).map_err(|error| {
            RuntimeError::Config(format!("invalid TLS certificate/key PEM: {error}"))
        })?;
        let acceptor = native_tls::TlsAcceptor::new(identity)
            .map_err(|error| RuntimeError::Config(format!("cannot initialize TLS: {error}")))?;
        let listener = TlsListener {
            listener,
            acceptor: tokio_native_tls::TlsAcceptor::from(acceptor),
        };
        use axum::serve::ListenerExt;
        let listener = listener.tap_io(|_| {});
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .map_err(|error| RuntimeError::Bind(error.to_string()))
    } else {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .map_err(|error| RuntimeError::Bind(error.to_string()))
    }
}

pub(crate) fn required_model_plugins(
    model: &ApplicationModel,
    provider_ids: &[&'static str],
) -> Result<BTreeSet<&'static str>, String> {
    let mut required = BTreeSet::new();
    if !model.entities.is_empty() {
        required.insert("@dadl/plugin-data-core");
    }
    if model.permissions.is_some() {
        required.insert("@dadl/plugin-permissions");
    }
    if !model.workflows.is_empty() {
        required.insert("@dadl/plugin-workflows");
    }
    if model.views.is_some() {
        required.insert("@dadl/plugin-views");
        required.insert("@dadl/plugin-web-runtime");
    }
    let has_feature = !model.entities.is_empty()
        || model.permissions.is_some()
        || !model.workflows.is_empty()
        || model.views.is_some();
    if has_feature {
        required.insert("@dadl/plugin-runtime-http");
        for provider in provider_ids {
            let plugin_id = match *provider {
                "storage:memory" => "@dadl/plugin-storage-memory",
                "storage:postgres" => "@dadl/plugin-storage-postgres",
                other => return Err(format!("unknown storage provider `{other}`")),
            };
            required.insert(plugin_id);
        }
    }
    Ok(required)
}

async fn prune_audit_with_storage(
    storage: &mut dyn StoragePort,
    days: u32,
) -> Result<usize, RuntimeError> {
    storage
        .begin_transaction()
        .await
        .map_err(RuntimeError::Storage)?;
    match storage
        .try_acquire_maintenance_lock("workflow-audit-prune")
        .await
    {
        Ok(false) => {
            let _ = storage.rollback_transaction().await;
            return Ok(0);
        }
        Ok(true) => {}
        Err(error) => {
            let _ = storage.rollback_transaction().await;
            return Err(RuntimeError::Storage(error));
        }
    }
    match storage.prune_workflow_audit(days).await {
        Ok(removed) => {
            storage
                .commit_transaction()
                .await
                .map_err(RuntimeError::Storage)?;
            Ok(removed)
        }
        Err(error) => {
            let _ = storage.rollback_transaction().await;
            Err(RuntimeError::Storage(error))
        }
    }
}

async fn prune_audit_once(runtime: &Runtime, days: u32) -> Result<usize, RuntimeError> {
    let mut lease = runtime.storage_lease().await;
    prune_audit_with_storage(lease.as_port(), days).await
}

pub fn canonical_without_version(model: &ApplicationModel) -> String {
    let mut normalized = model.clone();
    normalized.version = 0;
    normalized.to_canonical_json()
}

/// Load and analyze a DADL model from a YAML/JSON file.
pub fn load_model(path: &Path) -> Result<ApplicationModel, RuntimeError> {
    let format = DocumentFormat::from_path(path).ok_or_else(|| {
        RuntimeError::Io(format!(
            "unsupported model extension for `{}`; expected .yaml, .yml, or .json",
            path.display()
        ))
    })?;
    let source = std::fs::read_to_string(path)
        .map_err(|error| RuntimeError::Io(format!("cannot read `{}`: {error}", path.display())))?;
    let model = load_model_str(&source, format)?;
    verify_model_lockfile(path, &model)?;
    Ok(model)
}

fn verify_model_lockfile(path: &Path, model: &ApplicationModel) -> Result<(), RuntimeError> {
    let lock_path = default_lockfile_path(path);
    if !lock_path.is_file() {
        return Ok(());
    }
    let label = lock_path.display().to_string();
    let lockfile = Lockfile::load(&lock_path, &label).map_err(RuntimeError::InvalidModel)?;
    let diagnostics = lockfile.verify_model(model, &label);
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(RuntimeError::InvalidModel(diagnostics))
    }
}

/// Load and analyze a DADL model from source text.
pub fn load_model_str(
    source: &str,
    format: DocumentFormat,
) -> Result<ApplicationModel, RuntimeError> {
    let result = check_document(source, format);
    if result.valid {
        result
            .model
            .ok_or_else(|| RuntimeError::Computed("valid document had no model".to_string()))
    } else {
        Err(RuntimeError::InvalidModel(result.diagnostics))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use dadl_data::{
        DataError, InMemoryStorage, NewRecord, NewWorkflowAuditEntry, Page, PageRequest, Query,
        Record, RecordId, RecordPatch, SchemaPlan, StorageCapabilities, WorkflowAuditEntry,
    };
    use std::time::Duration;

    struct SessionStorage;

    #[async_trait]
    impl StoragePort for SessionStorage {
        fn open_session(&self) -> Option<Box<dyn StoragePort>> {
            Some(Box::new(SessionStorage))
        }

        fn capabilities(&self) -> StorageCapabilities {
            StorageCapabilities {
                transactions: false,
                isolation_levels: Default::default(),
                transactional_ddl: false,
                json_extension: false,
                filter_operators: Default::default(),
                sort: false,
                pagination: false,
                optimistic_concurrency: false,
                schema_change_classes: Default::default(),
                materialized_computed_fields: false,
            }
        }

        async fn schema_state(&self) -> Result<SchemaState, DataError> {
            Ok(SchemaState {
                active_model: None,
                migrations: Vec::new(),
            })
        }

        async fn apply_schema_plan(
            &mut self,
            _plan: SchemaPlan,
            _options: ApplyOptions,
        ) -> Result<dadl_data::MigrationRecord, DataError> {
            Err(DataError::UnsupportedCapability {
                capability: "schema".to_string(),
            })
        }

        async fn begin_transaction(&mut self) -> Result<(), DataError> {
            Err(DataError::UnsupportedCapability {
                capability: "transactions".to_string(),
            })
        }

        async fn commit_transaction(&mut self) -> Result<(), DataError> {
            Err(DataError::UnsupportedCapability {
                capability: "transactions".to_string(),
            })
        }

        async fn rollback_transaction(&mut self) -> Result<(), DataError> {
            Err(DataError::UnsupportedCapability {
                capability: "transactions".to_string(),
            })
        }

        async fn insert(&mut self, _entity: &str, _record: NewRecord) -> Result<Record, DataError> {
            Err(DataError::UnsupportedCapability {
                capability: "writes".to_string(),
            })
        }

        async fn get(&mut self, _entity: &str, _id: RecordId) -> Result<Option<Record>, DataError> {
            Err(DataError::UnsupportedCapability {
                capability: "reads".to_string(),
            })
        }

        async fn update(
            &mut self,
            _entity: &str,
            _id: RecordId,
            _expected_version: i64,
            _patch: RecordPatch,
        ) -> Result<Record, DataError> {
            Err(DataError::UnsupportedCapability {
                capability: "writes".to_string(),
            })
        }

        async fn delete(
            &mut self,
            _entity: &str,
            _id: RecordId,
            _expected_version: i64,
        ) -> Result<(), DataError> {
            Err(DataError::UnsupportedCapability {
                capability: "writes".to_string(),
            })
        }

        async fn query(
            &mut self,
            _entity: &str,
            _query: &Query,
        ) -> Result<Page<Record>, DataError> {
            Err(DataError::UnsupportedCapability {
                capability: "queries".to_string(),
            })
        }

        async fn append_workflow_audit(
            &mut self,
            _entry: NewWorkflowAuditEntry,
        ) -> Result<WorkflowAuditEntry, DataError> {
            Err(DataError::UnsupportedCapability {
                capability: "workflow_audit".to_string(),
            })
        }

        async fn workflow_history(
            &mut self,
            _entity: &str,
            _record_id: RecordId,
            _page: PageRequest,
        ) -> Result<Page<WorkflowAuditEntry>, DataError> {
            Err(DataError::UnsupportedCapability {
                capability: "workflow_history".to_string(),
            })
        }
    }

    fn test_runtime(storage: Box<dyn StoragePort>) -> Runtime {
        let model = load_model_str(
            "version: 1\napplication:\n  id: concurrent\n  name: Concurrent\n",
            DocumentFormat::Yaml,
        )
        .expect("minimal model");
        Runtime {
            inner: Arc::new(RuntimeInner {
                storage: Mutex::new(storage),
                model: RwLock::new(Arc::new(model)),
                computed: RwLock::new(Arc::new(BTreeMap::new())),
                allow_destructive: false,
                backfills: BTreeMap::new(),
                security: SecurityOptions::default(),
                oidc: crate::oidc::OidcState::default(),
                revoked_tokens: StdMutex::new(BTreeSet::new()),
                rate_limiter: None,
                metrics: Metrics::default(),
            }),
        }
    }

    #[tokio::test]
    async fn session_adapter_leases_are_independent() {
        let runtime = test_runtime(Box::new(SessionStorage));
        let (mut first, mut second) = tokio::time::timeout(Duration::from_secs(1), async {
            let first = runtime.storage_lease().await;
            let second = runtime.storage_lease().await;
            (first, second)
        })
        .await
        .expect("second lease must not block on a global storage lock");
        assert!(matches!(first, StorageLease::Session(_)));
        assert!(matches!(second, StorageLease::Session(_)));
        assert!(first.as_port().schema_state().await.is_ok());
        assert!(second.as_port().schema_state().await.is_ok());
    }

    #[tokio::test]
    async fn non_session_adapter_uses_exclusive_lease() {
        let runtime = test_runtime(Box::new(InMemoryStorage::new()));
        let mut lease = runtime.storage_lease().await;
        assert!(matches!(lease, StorageLease::Exclusive(_)));
        assert!(lease.as_port().schema_state().await.is_ok());
    }
}
