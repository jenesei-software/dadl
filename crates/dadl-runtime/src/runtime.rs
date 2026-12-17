use crate::computed::{EntityComputed, build_computed_runtimes};
use crate::error::RuntimeError;
use crate::security::{RateLimiter, SecurityOptions, validate_cors_origins};
use dadl_analyzer::check_document;
use dadl_data::{ApplyOptions, DataValue, SchemaPlanner, SchemaState, StoragePort};
use dadl_model::ApplicationModel;
use dadl_parser::DocumentFormat;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Options controlling runtime schema synchronization and HTTP security.
#[derive(Debug, Clone, Default)]
pub struct RuntimeOptions {
    pub allow_destructive: bool,
    pub backfills: BTreeMap<String, DataValue>,
    pub security: SecurityOptions,
}

/// HTTP Runtime state shared by API handlers.
#[derive(Clone)]
pub struct Runtime {
    pub(crate) inner: Arc<RuntimeInner>,
}

pub(crate) struct RuntimeInner {
    pub(crate) storage: Mutex<Box<dyn StoragePort>>,
    pub(crate) model: ApplicationModel,
    pub(crate) computed: BTreeMap<String, EntityComputed>,
    pub(crate) security: SecurityOptions,
    pub(crate) rate_limiter: Option<RateLimiter>,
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
        validate_cors_origins(&options.security.cors_origins)?;
        let rate_limiter = options
            .security
            .rate_limit_rps
            .filter(|rps| *rps > 0)
            .map(RateLimiter::new);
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
        let computed = build_computed_runtimes(&effective_model).map_err(RuntimeError::Computed)?;
        Ok(Self {
            inner: Arc::new(RuntimeInner {
                storage: Mutex::new(storage),
                model: effective_model,
                computed,
                security: options.security,
                rate_limiter,
            }),
        })
    }

    pub fn model(&self) -> &ApplicationModel {
        &self.inner.model
    }

    /// Read the active schema state and migration history from storage.
    pub async fn schema_state(&self) -> Result<SchemaState, RuntimeError> {
        let guard = self.inner.storage.lock().await;
        guard.schema_state().await.map_err(RuntimeError::Storage)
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
pub async fn serve(
    runtime: Runtime,
    bind: &str,
    web_dir: Option<&Path>,
) -> Result<(), RuntimeError> {
    let app = match web_dir {
        Some(web_dir) => runtime.router_with_web_dir(web_dir)?,
        None => runtime.router(),
    };
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .map_err(|error| RuntimeError::Bind(format!("cannot bind `{bind}`: {error}")))?;
    axum::serve(listener, app)
        .await
        .map_err(|error| RuntimeError::Bind(error.to_string()))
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
    load_model_str(&source, format)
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
