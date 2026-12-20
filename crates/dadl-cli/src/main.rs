use clap::{Parser, Subcommand, ValueEnum};
use dadl_analyzer::{CheckResult, check_document_with_registry};
use dadl_data::{
    ApplyOptions, ChangeClass, DataValue, NewRecord, PageRequest, Query, SchemaPlan, SchemaPlanner,
    StoragePort,
};
use dadl_data_postgres::{PostgresOptions, PostgresStorage};
use dadl_devtools::{
    GraphReport, InspectReport, ToolError, build_plugin_wat, dependency_graph, evaluate_expression,
    inspect_model, template_by_name, write_plugin_scaffold,
};
use dadl_kernel::{
    Lockfile, PluginDependency, PluginManifest, PluginPermissions, PluginRegistry,
    default_lockfile_path, load_external_plugin_dir,
};
use dadl_model::{ApplicationModel, Diagnostic, FieldModel, FieldType};
use dadl_parser::{DocumentFormat, parse_document};
use dadl_plugin_wasm::WasmPlugin;
use dadl_runtime::{
    DatabaseOptionsArgs, Runtime, RuntimeOptions, SecurityOptions, issue_actor_token,
    issue_refresh_token,
};
use serde::Serialize;
use serde_json::json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command as ProcessCommand, ExitCode};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Parser)]
#[command(name = "dadl", version, about = "DADL language toolchain")]
struct Cli {
    /// Directory containing external plugin manifests (*.json) and artifacts
    #[arg(long = "plugin-dir", global = true, value_name = "DIR")]
    plugin_dirs: Vec<PathBuf>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate a DADL document and report diagnostics
    Check {
        /// Path to a .yaml, .yml, or .json DADL document
        path: PathBuf,
        /// Output format
        #[arg(long, value_enum, default_value_t = OutputFormat::Human)]
        format: OutputFormat,
        /// Print the normalized Application Model as canonical JSON
        #[arg(long)]
        print_model: bool,
    },
    /// Build a static site from a model with the site plugin enabled
    Build {
        /// Path to a .yaml, .yml, or .json DADL document
        path: PathBuf,
        /// Output directory for generated pages/assets
        #[arg(long)]
        out: PathBuf,
        /// Optional public URL base path prefix (for example /dadl); overrides site.base_path
        #[arg(long = "base-path", value_name = "PATH")]
        base_path: Option<String>,
        /// Output format
        #[arg(long, value_enum, default_value_t = OutputFormat::Human)]
        format: OutputFormat,
    },
    /// Inspect a model: entities, fields, computed fields, permissions, workflows, views
    Inspect {
        /// Path to a .yaml, .yml, or .json DADL document
        path: PathBuf,
        /// Output format
        #[arg(long, value_enum, default_value_t = OutputFormat::Human)]
        format: OutputFormat,
    },
    /// Show computed-field dependency graphs
    Graph {
        /// Path to a .yaml, .yml, or .json DADL document
        path: PathBuf,
        /// Output format
        #[arg(long, value_enum, default_value_t = GraphFormat::Human)]
        format: GraphFormat,
    },
    /// Compile and evaluate an expression against an entity model
    Eval {
        /// Path to a .yaml, .yml, or .json DADL document
        path: PathBuf,
        /// Entity whose type environment is used
        #[arg(long)]
        entity: String,
        /// Expression to evaluate
        #[arg(long, short = 'e')]
        expression: String,
        /// JSON object with context field values
        #[arg(long, default_value = "{}")]
        context: String,
        /// Output format
        #[arg(long, value_enum, default_value_t = OutputFormat::Human)]
        format: OutputFormat,
    },
    /// Create a new DADL project from a template
    Init {
        /// Target directory
        directory: PathBuf,
        /// Project template
        #[arg(long, value_enum, default_value_t = TemplateName::Blank)]
        template: TemplateName,
    },
    /// List registered plugins or resolve a model's plugin lock
    Plugins {
        /// Optional model path; resolves and locks the model's declared plugins
        #[arg(long)]
        model: Option<PathBuf>,
        /// Optional lockfile path (default: dadl.lock next to the model)
        #[arg(long)]
        lockfile: Option<PathBuf>,
        /// Write/update the model plugin lockfile
        #[arg(long)]
        write_lock: bool,
        /// Verify the model plugin lockfile is current (alias: --frozen)
        #[arg(long = "check-lock", alias = "frozen")]
        check_lock: bool,
        /// Output format
        #[arg(long, value_enum, default_value_t = OutputFormat::Human)]
        format: OutputFormat,
    },
    /// Scaffold or rebuild external WebAssembly plugins
    Plugin {
        #[command(subcommand)]
        command: PluginCommands,
    },
    /// Preview or apply PostgreSQL schema migrations/backfills
    Migrate {
        /// Path to a .yaml, .yml, or .json DADL document
        path: PathBuf,
        /// PostgreSQL connection URL
        #[arg(long)]
        database_url: String,
        /// Application id (defaults to model application.id)
        #[arg(long)]
        app_id: Option<String>,
        /// Print the planned changes without applying them
        #[arg(long)]
        dry_run: bool,
        /// Allow destructive schema changes (drops)
        #[arg(long)]
        allow_destructive: bool,
        /// Required-field fill value as `entity.field=value` (repeatable)
        #[arg(long = "backfill")]
        backfill: Vec<String>,
        /// Output format
        #[arg(long, value_enum, default_value_t = OutputFormat::Human)]
        format: OutputFormat,
        #[command(flatten)]
        database_options: DatabaseOptionsArgs,
    },
    /// Issue a signed bearer token for an actor UUID
    Token {
        /// Actor user record UUID (`sub` claim)
        #[arg(long)]
        actor: String,
        /// Shared HMAC secret (default: env DADL_AUTH_SECRET)
        #[arg(long)]
        secret: Option<String>,
        /// Token lifetime in seconds (0 issues an immediately expired token)
        #[arg(long, default_value_t = 3600)]
        ttl_seconds: u64,
        /// Issue a refresh token instead of an access token
        #[arg(long)]
        refresh: bool,
    },
    /// Start a development demo: model, PostgreSQL, UI, and seeded actor
    Dev {
        /// Path to a DADL model (default: ./dadl.yaml, else examples/issue-tracker/dadl.yaml)
        #[arg(long)]
        model: Option<PathBuf>,
        /// PostgreSQL URL (default: DADL_DATABASE_URL or local demo database)
        #[arg(long)]
        database_url: Option<String>,
        /// HTTP bind address
        #[arg(long, default_value = "127.0.0.1:3000")]
        bind: String,
        /// UI to build and serve
        #[arg(long, value_enum, default_value_t = UiTarget::Web)]
        ui: UiTarget,
        /// Explicit directory with built UI assets
        #[arg(long)]
        web_dir: Option<PathBuf>,
        /// Fail instead of building missing UI assets with pnpm
        #[arg(long)]
        no_build: bool,
        /// Do not try docker compose when PostgreSQL is unreachable
        #[arg(long)]
        no_docker: bool,
        /// Demo actor role name to find or create
        #[arg(long, default_value = "admin")]
        seed_role: String,
        /// Demo actor display name
        #[arg(long, default_value = "Demo Admin")]
        seed_name: String,
        /// Demo actor email
        #[arg(long, default_value = "demo@example.com")]
        seed_email: String,
        /// Skip demo actor seeding
        #[arg(long)]
        no_seed: bool,
        /// Watch the model file and hot-reload runtime schema/computed state
        #[arg(long)]
        watch: bool,
        #[command(flatten)]
        database_options: DatabaseOptionsArgs,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum UiTarget {
    Web,
    Studio,
    Api,
}

impl UiTarget {
    fn app_dir(self) -> Option<&'static str> {
        match self {
            Self::Web => Some("apps/web-runtime"),
            Self::Studio => Some("apps/studio"),
            Self::Api => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Web => "web-runtime",
            Self::Studio => "studio",
            Self::Api => "api",
        }
    }
}

#[derive(Subcommand)]
enum PluginCommands {
    /// Create a new external WebAssembly plugin scaffold
    Init {
        /// Target directory for the plugin package
        directory: PathBuf,
        /// Plugin id recorded in manifest.json and model.yaml
        #[arg(long, default_value = "@acme/plugin-example")]
        id: String,
    },
    /// Compile plugin.wat and refresh manifest.json integrity
    Build {
        /// Plugin package directory containing plugin.wat and manifest.json
        directory: PathBuf,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum OutputFormat {
    Human,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum GraphFormat {
    Human,
    Json,
    Mermaid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum TemplateName {
    Blank,
    IssueTracker,
}

impl TemplateName {
    fn as_str(self) -> &'static str {
        match self {
            Self::Blank => "blank",
            Self::IssueTracker => "issue-tracker",
        }
    }
}

#[derive(Serialize)]
struct JsonResult<'a> {
    valid: bool,
    diagnostics: &'a [Diagnostic],
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<&'a ApplicationModel>,
}

fn build_registry(plugin_dirs: &[PathBuf]) -> Result<PluginRegistry, Vec<Diagnostic>> {
    let mut registry = dadl_standard_plugins::standard_registry();
    for directory in plugin_dirs {
        let packages = load_external_plugin_dir(directory)?;
        for package in packages {
            let plugin = WasmPlugin::new(package)?;
            registry
                .register_plugin(Arc::new(plugin))
                .map_err(|message| {
                    vec![Diagnostic::error(
                        "DADL_INVALID_PLUGIN",
                        "external.plugin_dir",
                        message,
                    )]
                })?;
        }
    }
    Ok(registry)
}

fn registry_or_report(
    plugin_dirs: &[PathBuf],
    format: OutputFormat,
) -> Result<PluginRegistry, ExitCode> {
    build_registry(plugin_dirs).map_err(|diagnostics| {
        emit_invalid(&diagnostics, format);
        ExitCode::from(1)
    })
}

fn lockfile_diagnostics_for_model(model_path: &Path, model: &ApplicationModel) -> Vec<Diagnostic> {
    let lock_path = default_lockfile_path(model_path);
    if !lock_path.is_file() {
        return Vec::new();
    }
    let label = lock_path.display().to_string();
    match Lockfile::load(&lock_path, &label) {
        Ok(lockfile) => lockfile.verify_model(model, &label),
        Err(diagnostics) => diagnostics,
    }
}

fn check_path(path: &PathBuf, registry: &PluginRegistry) -> CheckResult {
    let Some(document_format) = DocumentFormat::from_path(path) else {
        return CheckResult {
            valid: false,
            model: None,
            diagnostics: vec![Diagnostic::error(
                "DADL_UNSUPPORTED_FORMAT",
                "$",
                format!(
                    "unsupported file extension for `{}`; expected .yaml, .yml, or .json",
                    path.display()
                ),
            )],
            plugins: Vec::new(),
            plugin_lock: None,
        };
    };
    let source = match std::fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            return CheckResult {
                valid: false,
                model: None,
                diagnostics: vec![Diagnostic::error(
                    "DADL_IO_ERROR",
                    "$",
                    format!("cannot read `{}`: {error}", path.display()),
                )],
                plugins: Vec::new(),
                plugin_lock: None,
            };
        }
    };
    let mut result = check_document_with_registry(&source, document_format, registry);
    if result.valid
        && let Some(model) = result.model.as_ref()
    {
        let lock_diagnostics = lockfile_diagnostics_for_model(path, model);
        if !lock_diagnostics.is_empty() {
            result.valid = false;
            result.model = None;
            result.diagnostics.extend(lock_diagnostics);
        }
    }
    result
}

fn emit_valid(model: &ApplicationModel, format: OutputFormat, print_model: bool) {
    match format {
        OutputFormat::Human => {
            if print_model {
                println!("{}", model.to_canonical_json());
            } else {
                println!(
                    "OK: {} ({} entities)",
                    model.application.id,
                    model.entities.len()
                );
            }
        }
        OutputFormat::Json => {
            let result = JsonResult {
                valid: true,
                diagnostics: &[],
                model: print_model.then_some(model),
            };
            println!(
                "{}",
                serde_json::to_string(&result).expect("result is always serializable")
            );
        }
    }
}

fn emit_invalid(diagnostics: &[Diagnostic], format: OutputFormat) {
    match format {
        OutputFormat::Human => {
            for diagnostic in diagnostics {
                eprintln!(
                    "{}: {} ({})",
                    diagnostic.path, diagnostic.message, diagnostic.code
                );
            }
        }
        OutputFormat::Json => {
            let result = JsonResult {
                valid: false,
                diagnostics,
                model: None,
            };
            println!(
                "{}",
                serde_json::to_string(&result).expect("result is always serializable")
            );
        }
    }
}

fn emit_tool_error(error: &ToolError, format: OutputFormat) {
    match format {
        OutputFormat::Human => eprintln!("{}: {}", error.code, error.message),
        OutputFormat::Json => println!(
            "{}",
            json!({
                "valid": false,
                "error": {
                    "code": error.code,
                    "message": error.message,
                }
            })
        ),
    }
}

fn load_valid_model(
    path: &PathBuf,
    format: OutputFormat,
    plugin_dirs: &[PathBuf],
) -> Result<ApplicationModel, ExitCode> {
    let registry = registry_or_report(plugin_dirs, format)?;
    let result = check_path(path, &registry);
    if result.valid {
        Ok(result.model.expect("valid result has a model"))
    } else {
        emit_invalid(&result.diagnostics, format);
        Err(ExitCode::from(1))
    }
}

fn join_or_none(items: &[String]) -> String {
    if items.is_empty() {
        "none".to_string()
    } else {
        items.join(", ")
    }
}

fn print_inspect_human(report: &InspectReport) {
    println!("{} ({})", report.application_id, report.application_name);
    println!(
        "Entities: {} | Fields: {} | Computed fields: {}",
        report.entity_count, report.field_count, report.computed_field_count
    );
    for entity in &report.entities {
        println!("- {} ({})", entity.name, entity.id);
        for field in &entity.fields {
            let mut details = vec![field.field_type.clone()];
            if field.required {
                details.push("required".to_string());
            }
            if field.unique {
                details.push("unique".to_string());
            }
            if let Some(target) = &field.target {
                details.push(format!("target={target}"));
            }
            if let Some(values) = &field.values {
                details.push(format!("values=[{}]", values.join(", ")));
            }
            if let Some(default) = &field.default {
                details.push(format!("default={default}"));
            }
            if let Some(computed) = &field.computed {
                details.push(format!("computed=`{computed}`"));
            }
            println!("  - {}: {}", field.name, details.join(" "));
        }
    }
    if let Some(permissions) = &report.permissions {
        println!(
            "Permissions: user_entity={} role_field={} role_name_field={}",
            permissions.user_entity, permissions.role_field, permissions.role_name_field
        );
        for (entity, actions) in &permissions.policies {
            let action_summary: Vec<String> = actions
                .iter()
                .map(|(action, roles)| format!("{action}=[{}]", roles.join(", ")))
                .collect();
            println!("  - {entity}: {}", action_summary.join(" "));
        }
    }
    if !report.workflows.is_empty() {
        println!("Workflows:");
        for workflow in &report.workflows {
            println!(
                "  - {}: field={} initial={}",
                workflow.entity, workflow.field, workflow.initial
            );
            for transition in &workflow.transitions {
                let guard = transition
                    .guard
                    .as_ref()
                    .map(|guard| format!(" guard=`{guard}`"))
                    .unwrap_or_default();
                let roles = transition
                    .roles
                    .as_ref()
                    .map(|roles| format!(" roles=[{}]", roles.join(", ")))
                    .unwrap_or_default();
                let set = if transition.set.is_empty() {
                    String::new()
                } else {
                    let assignments: Vec<String> = transition
                        .set
                        .iter()
                        .map(|(field, value)| format!("{field}={value}"))
                        .collect();
                    format!(" set={{{}}}", assignments.join(", "))
                };
                println!(
                    "      {} -> {}{}{}{}",
                    transition.from, transition.to, guard, roles, set
                );
            }
        }
    }
    if let Some(views) = &report.views {
        println!(
            "Views: default={} pages={} navigation={}",
            views.default_view,
            views.pages.len(),
            views
                .navigation
                .iter()
                .map(|item| format!("{}->{}", item.label, item.view))
                .collect::<Vec<_>>()
                .join(", ")
        );
        for page in &views.pages {
            println!(
                "  - {} ({}, entity={}, title={}): fields=[{}] filters=[{}] actions=[{}]",
                page.id,
                page.kind,
                page.entity,
                page.title,
                page.fields.join(", "),
                page.filters.join(", "),
                page.actions.join(", ")
            );
        }
    }
}

fn print_graph_human(report: &GraphReport) {
    if report.entities.is_empty() {
        println!("No computed fields.");
        return;
    }
    for entity in &report.entities {
        println!("Entity {}:", entity.entity);
        println!(
            "  evaluation order: {}",
            join_or_none(&entity.evaluation_order)
        );
        for node in &entity.nodes {
            println!("  - {} = {}", node.field, node.expression);
            println!("    dependencies: {}", join_or_none(&node.dependencies));
            println!(
                "    external inputs: {}",
                join_or_none(&node.external_inputs)
            );
        }
    }
}

fn print_graph_mermaid(report: &GraphReport) {
    let mut output = String::from("flowchart LR\n");
    for entity in &report.entities {
        output.push_str(&format!(
            "  subgraph {}[\"{}\"]\n",
            entity.entity, entity.entity
        ));
        for node in &entity.nodes {
            let id = format!("{}_{}", entity.entity, node.field);
            let label = node.expression.replace('"', "'").replace('\n', " ");
            output.push_str(&format!("    {id}[\"{} = {label}\"]\n", node.field));
        }
        for node in &entity.nodes {
            let target = format!("{}_{}", entity.entity, node.field);
            for dependency in &node.dependencies {
                let source = format!("{}_{}", entity.entity, dependency);
                output.push_str(&format!("    {source} --> {target}\n"));
            }
        }
        output.push_str("  end\n");
    }
    print!("{output}");
}

fn run_inspect(path: &PathBuf, format: OutputFormat, plugin_dirs: &[PathBuf]) -> ExitCode {
    let model = match load_valid_model(path, format, plugin_dirs) {
        Ok(model) => model,
        Err(code) => return code,
    };
    let report = inspect_model(&model);
    match format {
        OutputFormat::Human => print_inspect_human(&report),
        OutputFormat::Json => println!(
            "{}",
            serde_json::to_string(&report).expect("inspect report is serializable")
        ),
    }
    ExitCode::SUCCESS
}

fn run_graph(path: &PathBuf, format: GraphFormat, plugin_dirs: &[PathBuf]) -> ExitCode {
    let diagnostic_format = match format {
        GraphFormat::Json => OutputFormat::Json,
        GraphFormat::Human | GraphFormat::Mermaid => OutputFormat::Human,
    };
    let model = match load_valid_model(path, diagnostic_format, plugin_dirs) {
        Ok(model) => model,
        Err(code) => return code,
    };
    let report = match dependency_graph(&model) {
        Ok(report) => report,
        Err(error) => {
            emit_tool_error(&error, diagnostic_format);
            return ExitCode::from(1);
        }
    };
    match format {
        GraphFormat::Human => print_graph_human(&report),
        GraphFormat::Json => println!(
            "{}",
            serde_json::to_string(&report).expect("graph report is serializable")
        ),
        GraphFormat::Mermaid => print_graph_mermaid(&report),
    }
    ExitCode::SUCCESS
}

fn run_eval(
    path: &PathBuf,
    entity: &str,
    expression: &str,
    context: &str,
    format: OutputFormat,
    plugin_dirs: &[PathBuf],
) -> ExitCode {
    let model = match load_valid_model(path, format, plugin_dirs) {
        Ok(model) => model,
        Err(code) => return code,
    };
    let context_json: serde_json::Value = match serde_json::from_str(context) {
        Ok(value) => value,
        Err(error) => {
            emit_tool_error(
                &ToolError::new(
                    "DADL_INVALID_CONTEXT",
                    format!("invalid JSON context: {error}"),
                ),
                format,
            );
            return ExitCode::from(1);
        }
    };
    match evaluate_expression(&model, entity, expression, &context_json) {
        Ok(report) => {
            match format {
                OutputFormat::Human => {
                    println!("type: {}", report.result_type);
                    println!("references: {}", join_or_none(&report.references));
                    println!(
                        "result: {}",
                        serde_json::to_string(&report.value)
                            .expect("expression value is serializable")
                    );
                }
                OutputFormat::Json => println!(
                    "{}",
                    json!({
                        "valid": true,
                        "entity": report.entity,
                        "expression": report.expression,
                        "type": report.result_type,
                        "references": report.references,
                        "value": report.value,
                    })
                ),
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            emit_tool_error(&error, format);
            ExitCode::from(1)
        }
    }
}

fn canonical_model_without_version(model: &ApplicationModel) -> String {
    let mut normalized = model.clone();
    normalized.version = 0;
    normalized.to_canonical_json()
}

fn parse_backfill_value(raw: &str) -> DataValue {
    match raw {
        "true" => DataValue::Boolean(true),
        "false" => DataValue::Boolean(false),
        "null" => DataValue::Null,
        _ => {
            if let Ok(value) = raw.parse::<i64>() {
                DataValue::Integer(value)
            } else if raw.starts_with('"') {
                serde_json::from_str::<String>(raw)
                    .map(DataValue::String)
                    .unwrap_or_else(|_| DataValue::String(raw.to_string()))
            } else {
                DataValue::String(raw.to_string())
            }
        }
    }
}

fn parse_backfills(items: &[String]) -> Result<BTreeMap<String, DataValue>, String> {
    let mut backfills = BTreeMap::new();
    for item in items {
        let Some((key, raw)) = item.split_once('=') else {
            return Err(format!(
                "invalid backfill `{item}`: expected `entity.field=value`"
            ));
        };
        if key.trim().is_empty() || !key.contains('.') {
            return Err(format!(
                "invalid backfill key `{key}`: expected `entity.field`"
            ));
        }
        backfills.insert(key.trim().to_string(), parse_backfill_value(raw));
    }
    Ok(backfills)
}

fn change_class_name(class: ChangeClass) -> &'static str {
    match class {
        ChangeClass::Additive => "additive",
        ChangeClass::Backfill => "backfill",
        ChangeClass::Destructive => "destructive",
    }
}

fn schema_plan_json(plan: &SchemaPlan) -> serde_json::Value {
    plan.to_json()
}

fn migration_error(message: String, format: OutputFormat) -> ExitCode {
    emit_tool_error(&ToolError::new("DADL_MIGRATION_ERROR", message), format);
    ExitCode::from(1)
}

#[allow(clippy::too_many_arguments)]
fn run_migrate(
    path: &PathBuf,
    database_url: &str,
    app_id: Option<String>,
    dry_run: bool,
    allow_destructive: bool,
    backfill: &[String],
    format: OutputFormat,
    database_options: &DatabaseOptionsArgs,
    plugin_dirs: &[PathBuf],
) -> ExitCode {
    let model = match load_valid_model(path, format, plugin_dirs) {
        Ok(model) => model,
        Err(code) => return code,
    };
    let options = match database_options.resolve() {
        Ok(options) => options,
        Err(message) => return migration_error(message, format),
    };
    let backfills = match parse_backfills(backfill) {
        Ok(backfills) => backfills,
        Err(message) => return migration_error(message, format),
    };
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            return migration_error(format!("cannot create tokio runtime: {error}"), format);
        }
    };
    runtime.block_on(async move {
        let app_id = app_id.unwrap_or_else(|| model.application.id.clone());
        let mut storage =
            match PostgresStorage::connect_with_options(database_url, &app_id, options).await {
                Ok(storage) => storage,
                Err(error) => {
                    return migration_error(format!("cannot connect to database: {error}"), format);
                }
            };
        let state = match storage.schema_state().await {
            Ok(state) => state,
            Err(error) => {
                return migration_error(format!("cannot read schema state: {error}"), format);
            }
        };
        let active = state.active_model;
        if active.as_ref().is_some_and(|active_model| {
            canonical_model_without_version(active_model) == canonical_model_without_version(&model)
        }) {
            let active_version = active.as_ref().map(|active_model| active_model.version);
            match format {
                OutputFormat::Human => println!(
                    "Schema is up to date (app: {app_id}, version: {})",
                    active_version.map_or_else(|| "none".to_string(), |v| v.to_string())
                ),
                OutputFormat::Json => println!(
                    "{}",
                    json!({
                        "valid": true,
                        "up_to_date": true,
                        "dry_run": dry_run,
                        "applied": false,
                        "app_id": app_id,
                        "active_version": active_version,
                        "migrations": state.migrations.len(),
                    })
                ),
            }
            return ExitCode::SUCCESS;
        }
        let mut target = model.clone();
        if let Some(active_model) = &active {
            target.version = match active_model.version.checked_add(1) {
                Some(version) => version,
                None => {
                    return migration_error("model version overflow".to_string(), format);
                }
            };
        }
        let plan = SchemaPlanner::plan_with_backfills(active.as_ref(), &target, &backfills);
        let plan_value = schema_plan_json(&plan);
        if dry_run {
            match format {
                OutputFormat::Human => {
                    println!(
                        "Plan: {app_id}: {:?} -> {} ({})",
                        plan.from_version, plan.to_version, plan.plan_hash
                    );
                    for change in &plan.changes {
                        println!("- [{}] {:?}", change_class_name(change.class), change.kind);
                    }
                    println!("Dry run: no changes applied");
                }
                OutputFormat::Json => println!(
                    "{}",
                    json!({
                        "valid": true,
                        "up_to_date": false,
                        "dry_run": true,
                        "applied": false,
                        "app_id": app_id,
                        "plan": plan_value,
                    })
                ),
            }
            return ExitCode::SUCCESS;
        }
        match storage
            .apply_schema_plan(plan, ApplyOptions { allow_destructive })
            .await
        {
            Ok(record) => {
                match format {
                    OutputFormat::Human => {
                        println!(
                            "Applied migration for {app_id}: {:?} -> {} ({})",
                            record.from_version, record.to_version, record.plan_hash
                        );
                    }
                    OutputFormat::Json => println!(
                        "{}",
                        json!({
                            "valid": true,
                            "up_to_date": false,
                            "dry_run": false,
                            "applied": true,
                            "app_id": app_id,
                            "plan": plan_value,
                            "migration": {
                                "from_version": record.from_version,
                                "to_version": record.to_version,
                                "plan_hash": record.plan_hash,
                                "status": format!("{:?}", record.status).to_ascii_lowercase(),
                                "message": record.message,
                            },
                        })
                    ),
                }
                ExitCode::SUCCESS
            }
            Err(error) => migration_error(format!("migration apply failed: {error}"), format),
        }
    })
}

fn run_plugin_command(command: PluginCommands) -> ExitCode {
    match command {
        PluginCommands::Init { directory, id } => match write_plugin_scaffold(&directory, &id) {
            Ok(written) => {
                println!(
                    "Created {} files in {} (plugin: {})",
                    written.len(),
                    directory.display(),
                    id
                );
                for path in written {
                    println!("- {path}");
                }
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::from(1)
            }
        },
        PluginCommands::Build { directory } => match build_plugin_wat(&directory) {
            Ok(report) => {
                println!(
                    "Built {} ({} bytes)",
                    report.wasm_path.display(),
                    report.wasm_bytes
                );
                println!(
                    "Updated {} (integrity: {})",
                    report.manifest_path.display(),
                    report.integrity
                );
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::from(1)
            }
        },
    }
}

fn run_init(directory: &Path, template_name: TemplateName) -> ExitCode {
    let template = template_by_name(template_name.as_str()).expect("declared template exists");
    if directory.exists() && !directory.is_dir() {
        eprintln!(
            "error: `{}` exists and is not a directory",
            directory.display()
        );
        return ExitCode::from(1);
    }
    let target = directory.join("dadl.yaml");
    if target.exists() {
        eprintln!(
            "error: `{}` already exists; refusing to overwrite",
            target.display()
        );
        return ExitCode::from(1);
    }
    if let Err(error) = std::fs::create_dir_all(directory) {
        eprintln!("error: cannot create `{}`: {error}", directory.display());
        return ExitCode::from(1);
    }
    if let Err(error) = std::fs::write(&target, template.source) {
        eprintln!("error: cannot write `{}`: {error}", target.display());
        return ExitCode::from(1);
    }
    println!("Created {} (template: {})", target.display(), template.name);
    ExitCode::SUCCESS
}

struct SeedOptions {
    enabled: bool,
    role_name: String,
    actor_name: String,
    actor_email: String,
}

struct SeedOutcome {
    actor_id: String,
    role_name: String,
}

fn default_model_path() -> PathBuf {
    let local = PathBuf::from("dadl.yaml");
    if local.is_file() {
        local
    } else {
        PathBuf::from("examples/issue-tracker/dadl.yaml")
    }
}

fn resolve_database_url(argument: Option<String>) -> String {
    argument
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            std::env::var("DADL_DATABASE_URL")
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
        .unwrap_or_else(|| "postgres://postgres:postgres@localhost:55432/dadl_test".to_string())
}

fn run_pnpm_build(app_dir: &str) -> Result<(), String> {
    let status = if cfg!(windows) {
        ProcessCommand::new("cmd")
            .args(["/C", "pnpm", "--dir", app_dir, "build"])
            .status()
    } else {
        ProcessCommand::new("pnpm")
            .args(["--dir", app_dir, "build"])
            .status()
    }
    .map_err(|error| format!("failed to run pnpm build for `{app_dir}`: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "`pnpm --dir {app_dir} build` failed with status {status}"
        ))
    }
}

fn require_web_index(directory: &Path, hint: &str) -> Result<(), String> {
    if directory.join("index.html").is_file() {
        Ok(())
    } else {
        Err(format!(
            "UI assets not found at `{}`; {hint}",
            directory.display()
        ))
    }
}

fn resolve_web_dir(
    ui: UiTarget,
    web_dir: Option<PathBuf>,
    no_build: bool,
) -> Result<Option<PathBuf>, String> {
    if let Some(directory) = web_dir {
        require_web_index(&directory, "build the UI or pass a valid --web-dir")?;
        return Ok(Some(directory));
    }
    let Some(app_dir) = ui.app_dir() else {
        return Ok(None);
    };
    let directory = PathBuf::from(app_dir).join("dist");
    if directory.join("index.html").is_file() {
        return Ok(Some(directory));
    }
    if no_build {
        return Err(format!(
            "UI assets not found at `{}`; run `pnpm --dir {app_dir} build` or omit --no-build",
            directory.display()
        ));
    }
    eprintln!(
        "Building {} UI (pnpm --dir {} build)...",
        ui.label(),
        app_dir
    );
    run_pnpm_build(app_dir)?;
    require_web_index(
        &directory,
        &format!("`pnpm --dir {app_dir} build` did not produce index.html"),
    )?;
    Ok(Some(directory))
}

fn normalize_ui_url(bind: &str) -> String {
    let trimmed = bind.trim();
    let host_port = if let Some(rest) = trimmed.strip_prefix("0.0.0.0") {
        format!("127.0.0.1{rest}")
    } else {
        trimmed.to_string()
    };
    format!("http://{host_port}/")
}

async fn connect_with_compose_retry(
    database_url: &str,
    app_id: &str,
    no_docker: bool,
    options: &PostgresOptions,
) -> Result<PostgresStorage, String> {
    let probe_options = PostgresOptions {
        connect_retries: 0,
        ..options.clone()
    };
    match PostgresStorage::connect_with_options(database_url, app_id, probe_options).await {
        Ok(storage) => Ok(storage),
        Err(first_error) => {
            if no_docker {
                return Err(format!("cannot connect to database: {first_error}"));
            }
            if !Path::new("compose.yaml").is_file() {
                return Err(format!(
                    "cannot connect to database: {first_error}; start PostgreSQL or add compose.yaml"
                ));
            }
            eprintln!("Database unavailable ({first_error}); starting docker compose...");
            let status = ProcessCommand::new("docker")
                .args(["compose", "up", "-d", "--wait"])
                .status()
                .map_err(|error| format!("failed to run `docker compose up -d --wait`: {error}"))?;
            if !status.success() {
                return Err(format!(
                    "`docker compose up -d --wait` failed with status {status}; start PostgreSQL manually"
                ));
            }
            PostgresStorage::connect_with_options(database_url, app_id, options.clone())
                .await
                .map_err(|error| {
                    format!("database still unavailable after docker compose: {error}")
                })
        }
    }
}

fn seed_required_value(
    name: &str,
    field: &FieldModel,
    options: &SeedOptions,
) -> Result<DataValue, String> {
    match field.field_type {
        FieldType::String | FieldType::Email | FieldType::Text => {
            let lower = name.to_ascii_lowercase();
            if field.field_type == FieldType::Email || lower.contains("email") {
                Ok(DataValue::String(options.actor_email.clone()))
            } else {
                Ok(DataValue::String(options.actor_name.clone()))
            }
        }
        FieldType::Enum => field
            .values
            .as_ref()
            .and_then(|values| values.first())
            .map(|value| DataValue::String(value.clone()))
            .ok_or_else(|| format!("required enum field `{name}` has no values for seeding")),
        other => Err(format!(
            "cannot seed required field `{name}` of type {other:?}; add a default or use --no-seed"
        )),
    }
}

async fn insert_seed_record(
    storage: &mut PostgresStorage,
    entity: &str,
    fields: BTreeMap<String, DataValue>,
    label: &str,
) -> Result<Uuid, String> {
    storage
        .begin_transaction()
        .await
        .map_err(|error| format!("cannot begin seed transaction: {error}"))?;
    match storage.insert(entity, NewRecord::new(fields)).await {
        Ok(record) => {
            storage
                .commit_transaction()
                .await
                .map_err(|error| format!("cannot commit seed transaction: {error}"))?;
            Ok(record.id)
        }
        Err(error) => {
            let _ = storage.rollback_transaction().await;
            Err(format!("failed to seed {label} `{entity}`: {error}"))
        }
    }
}

async fn seed_demo_actor(
    database_url: &str,
    app_id: &str,
    model: &ApplicationModel,
    options: &SeedOptions,
    database_options: &PostgresOptions,
) -> Result<Option<SeedOutcome>, String> {
    if !options.enabled {
        return Ok(None);
    }
    let Some(permissions) = &model.permissions else {
        return Ok(None);
    };
    let user_entity_name = permissions.user_entity.clone();
    let role_field = permissions.role_field.clone();
    let role_name_field = permissions.role_name_field.clone();
    let user_entity = model
        .entities
        .get(&user_entity_name)
        .ok_or_else(|| format!("permissions user_entity `{user_entity_name}` is not declared"))?;
    let role_entity_name = user_entity
        .fields
        .get(&role_field)
        .and_then(|field| field.target.clone())
        .ok_or_else(|| format!("permissions role_field `{role_field}` has no target entity"))?;
    let role_entity = model
        .entities
        .get(&role_entity_name)
        .ok_or_else(|| format!("permissions role entity `{role_entity_name}` is not declared"))?;

    let mut storage =
        PostgresStorage::connect_with_options(database_url, app_id, database_options.clone())
            .await
            .map_err(|error| format!("cannot connect for actor seeding: {error}"))?;
    let query = Query::new(PageRequest::new(1000, 0));
    let roles = storage
        .query(&role_entity_name, &query)
        .await
        .map_err(|error| format!("cannot query roles for seeding: {error}"))?;
    let existing_role = roles.items.into_iter().find(|record| {
        matches!(
            record.fields.get(&role_name_field),
            Some(DataValue::String(value)) if value == &options.role_name
        )
    });
    let role_id = if let Some(record) = existing_role {
        record.id
    } else {
        let mut fields = BTreeMap::new();
        fields.insert(
            role_name_field.clone(),
            DataValue::String(options.role_name.clone()),
        );
        for (field_name, field_model) in &role_entity.fields {
            if field_name == &role_name_field
                || field_model.is_computed()
                || fields.contains_key(field_name)
                || !field_model.required
                || field_model.default.is_some()
            {
                continue;
            }
            let value = seed_required_value(field_name, field_model, options)?;
            fields.insert(field_name.clone(), value);
        }
        insert_seed_record(&mut storage, &role_entity_name, fields, "role").await?
    };

    let users = storage
        .query(&user_entity_name, &query)
        .await
        .map_err(|error| format!("cannot query users for seeding: {error}"))?;
    let existing_actor = users.items.into_iter().find(|record| {
        matches!(
            record.fields.get(&role_field),
            Some(DataValue::Uuid(id)) if *id == role_id
        )
    });
    let actor_id = if let Some(record) = existing_actor {
        record.id
    } else {
        let mut fields = BTreeMap::new();
        fields.insert(role_field.clone(), DataValue::Uuid(role_id));
        for (field_name, field_model) in &user_entity.fields {
            if field_name == &role_field
                || field_model.is_computed()
                || fields.contains_key(field_name)
                || !field_model.required
                || field_model.default.is_some()
            {
                continue;
            }
            let value = seed_required_value(field_name, field_model, options)?;
            fields.insert(field_name.clone(), value);
        }
        insert_seed_record(&mut storage, &user_entity_name, fields, "actor").await?
    };
    Ok(Some(SeedOutcome {
        actor_id: actor_id.to_string(),
        role_name: options.role_name.clone(),
    }))
}

#[allow(clippy::too_many_arguments)]
async fn run_dev_server(
    model: ApplicationModel,
    model_path: PathBuf,
    database_url: String,
    bind: String,
    web_dir: Option<PathBuf>,
    no_docker: bool,
    seed_options: SeedOptions,
    database_options: PostgresOptions,
    watch_model: bool,
) -> Result<(), String> {
    let app_id = model.application.id.clone();
    let storage =
        connect_with_compose_retry(&database_url, &app_id, no_docker, &database_options).await?;
    let runtime = Runtime::new(
        Box::new(storage),
        model.clone(),
        RuntimeOptions {
            model_watch_path: watch_model.then(|| model_path.clone()),
            model_watch_interval_seconds: 1,
            security: SecurityOptions {
                dev_endpoints: true,
                dev_token: std::env::var("DADL_DEV_TOKEN")
                    .ok()
                    .filter(|token| !token.trim().is_empty()),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await
    .map_err(|error| format!("failed to start runtime: {error}"))?;
    let seeded = seed_demo_actor(
        &database_url,
        &app_id,
        &model,
        &seed_options,
        &database_options,
    )
    .await?;
    let url = normalize_ui_url(&bind);
    println!("DADL dev server ready");
    println!("Model: {}", model_path.display());
    println!("Database: {database_url}");
    println!("URL: {url}");
    if let Some(outcome) = &seeded {
        println!("Actor role: {}", outcome.role_name);
        println!("Actor UUID: {}", outcome.actor_id);
        println!("Actor URL: {}?actor={}", url, outcome.actor_id);
    } else if model.permissions.is_some() {
        println!("Actor seeding skipped (model declares permissions)");
    } else {
        println!("Model has no permissions section; X-DADL-Actor is not required");
    }
    dadl_runtime::serve(runtime, &bind, web_dir.as_deref())
        .await
        .map_err(|error| error.to_string())
}

#[allow(clippy::too_many_arguments)]
fn run_dev(
    model: Option<PathBuf>,
    database_url: Option<String>,
    bind: String,
    ui: UiTarget,
    web_dir: Option<PathBuf>,
    no_build: bool,
    no_docker: bool,
    seed_role: String,
    seed_name: String,
    seed_email: String,
    no_seed: bool,
    watch: bool,
    database_options: DatabaseOptionsArgs,
    plugin_dirs: &[PathBuf],
) -> ExitCode {
    let database_options = match database_options.resolve() {
        Ok(options) => options,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::from(1);
        }
    };
    let model_path = model.unwrap_or_else(default_model_path);
    let registry = match registry_or_report(plugin_dirs, OutputFormat::Human) {
        Ok(registry) => registry,
        Err(code) => return code,
    };
    let result = check_path(&model_path, &registry);
    if !result.valid {
        emit_invalid(&result.diagnostics, OutputFormat::Human);
        return ExitCode::from(1);
    }
    let model = result.model.expect("valid model has a model");
    let database_url = resolve_database_url(database_url);
    let web_dir = match resolve_web_dir(ui, web_dir, no_build) {
        Ok(directory) => directory,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::from(1);
        }
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("error: cannot create tokio runtime: {error}");
            return ExitCode::from(1);
        }
    };
    let seed_options = SeedOptions {
        enabled: !no_seed,
        role_name: seed_role,
        actor_name: seed_name,
        actor_email: seed_email,
    };
    match runtime.block_on(run_dev_server(
        model,
        model_path,
        database_url,
        bind,
        web_dir,
        no_docker,
        seed_options,
        database_options,
        watch,
    )) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn print_plugin_summary_human(
    id: &str,
    version: &str,
    description: &str,
    sections: &[String],
    components: &[String],
    commands: &[String],
    providers: &[String],
    includes: &[PluginDependency],
    requires: &[PluginDependency],
    permissions: &PluginPermissions,
    integrity: Option<&str>,
) {
    println!("{id}@{version} — {description}");
    let mut details = Vec::new();
    if !sections.is_empty() {
        details.push(format!("sections={}", sections.join(",")));
    }
    if !components.is_empty() {
        details.push(format!("components={}", components.join(",")));
    }
    if !commands.is_empty() {
        details.push(format!("commands={}", commands.join(",")));
    }
    if !providers.is_empty() {
        details.push(format!("providers={}", providers.join(",")));
    }
    if !includes.is_empty() {
        details.push(format!(
            "includes={}",
            includes
                .iter()
                .map(PluginDependency::label)
                .collect::<Vec<_>>()
                .join(",")
        ));
    }
    if !requires.is_empty() {
        details.push(format!(
            "requires={}",
            requires
                .iter()
                .map(PluginDependency::label)
                .collect::<Vec<_>>()
                .join(",")
        ));
    }
    if !permissions.is_empty() {
        details.push(format!("permissions={}", permissions.lock_value()));
    }
    if let Some(integrity) = integrity {
        details.push(format!("integrity={integrity}"));
    }
    if !details.is_empty() {
        println!("  {}", details.join(" | "));
    }
}

fn print_plugin_manifest_human(manifest: &PluginManifest) {
    print_plugin_summary_human(
        &manifest.id,
        &manifest.version,
        &manifest.description,
        &manifest.capabilities.sections,
        &manifest.capabilities.components,
        &manifest.capabilities.commands,
        &manifest.capabilities.providers,
        &manifest.includes,
        &manifest.requires,
        &manifest.permissions,
        manifest.integrity.as_deref(),
    );
}

fn run_build(
    path: &PathBuf,
    out: &Path,
    base_path: Option<&str>,
    format: OutputFormat,
    plugin_dirs: &[PathBuf],
) -> ExitCode {
    let registry = match registry_or_report(plugin_dirs, format) {
        Ok(registry) => registry,
        Err(code) => return code,
    };
    let Some(document_format) = DocumentFormat::from_path(path) else {
        emit_invalid(
            &[Diagnostic::error(
                "DADL_UNSUPPORTED_FORMAT",
                "$",
                format!(
                    "unsupported file extension for `{}`; expected .yaml, .yml, or .json",
                    path.display()
                ),
            )],
            format,
        );
        return ExitCode::from(1);
    };
    let source = match std::fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            emit_invalid(
                &[Diagnostic::error(
                    "DADL_IO_ERROR",
                    "$",
                    format!("cannot read `{}`: {error}", path.display()),
                )],
                format,
            );
            return ExitCode::from(1);
        }
    };
    let result = check_document_with_registry(&source, document_format, &registry);
    if !result.valid {
        emit_invalid(&result.diagnostics, format);
        return ExitCode::from(1);
    }
    if let Some(model) = result.model.as_ref() {
        let lock_diagnostics = lockfile_diagnostics_for_model(path, model);
        if !lock_diagnostics.is_empty() {
            emit_invalid(&lock_diagnostics, format);
            return ExitCode::from(1);
        }
    }
    let model_dir = path.parent();
    let site_report = match dadl_plugin_site::build_site_with_registry_and_base_path(
        &source,
        document_format,
        model_dir,
        out,
        &registry,
        base_path,
    ) {
        Ok(report) => report,
        Err(diagnostics) => {
            emit_invalid(&diagnostics, format);
            return ExitCode::from(1);
        }
    };
    let docs_report = match dadl_plugin_docs::build_docs_with_base_path(
        &source,
        document_format,
        model_dir,
        out,
        base_path,
    ) {
        Ok(report) => report,
        Err(diagnostics) => {
            emit_invalid(&diagnostics, format);
            return ExitCode::from(1);
        }
    };
    let mut pages = site_report.pages;
    pages.extend(docs_report.pages);
    pages.sort();
    pages.dedup();
    let mut assets = site_report.assets;
    assets.extend(docs_report.assets);
    assets.sort();
    assets.dedup();
    match format {
        OutputFormat::Human => println!(
            "Built site to {} ({} pages, {} assets)",
            out.display(),
            pages.len(),
            assets.len()
        ),
        OutputFormat::Json => println!(
            "{}",
            serde_json::to_string(&json!({
                "valid": true,
                "output": out.display().to_string(),
                "pages": pages,
                "assets": assets,
            }))
            .expect("build report is serializable")
        ),
    }
    ExitCode::SUCCESS
}

fn run_plugins(
    model: Option<PathBuf>,
    format: OutputFormat,
    lockfile_path: Option<&Path>,
    write_lock: bool,
    check_lock: bool,
    plugin_dirs: &[PathBuf],
) -> ExitCode {
    let registry = match registry_or_report(plugin_dirs, format) {
        Ok(registry) => registry,
        Err(code) => return code,
    };
    if model.is_none() && (write_lock || check_lock || lockfile_path.is_some()) {
        emit_invalid(
            &[Diagnostic::error(
                "DADL_INVALID_PLUGIN",
                "plugins",
                "`--lockfile`, `--write-lock`, and `--check-lock`/`--frozen` require `--model <path>`",
            )],
            format,
        );
        return ExitCode::from(1);
    }
    let Some(path) = model else {
        let manifests: Vec<&PluginManifest> = registry.manifests();
        match format {
            OutputFormat::Human => {
                println!("Available plugins:");
                for manifest in manifests {
                    print_plugin_manifest_human(manifest);
                }
            }
            OutputFormat::Json => println!(
                "{}",
                serde_json::to_string(&json!({"plugins": manifests}))
                    .expect("plugin manifests are serializable")
            ),
        }
        return ExitCode::SUCCESS;
    };
    let Some(document_format) = DocumentFormat::from_path(&path) else {
        emit_invalid(
            &[Diagnostic::error(
                "DADL_UNSUPPORTED_FORMAT",
                "$",
                format!(
                    "unsupported file extension for `{}`; expected .yaml, .yml, or .json",
                    path.display()
                ),
            )],
            format,
        );
        return ExitCode::from(1);
    };
    let source = match std::fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            emit_invalid(
                &[Diagnostic::error(
                    "DADL_IO_ERROR",
                    "$",
                    format!("cannot read `{}`: {error}", path.display()),
                )],
                format,
            );
            return ExitCode::from(1);
        }
    };
    let root = match parse_document(&source, document_format) {
        Ok(root) => root,
        Err(diagnostics) => {
            emit_invalid(&diagnostics, format);
            return ExitCode::from(1);
        }
    };
    let resolution = registry.resolve_raw(&root);
    if !resolution.valid() {
        emit_invalid(&resolution.diagnostics, format);
        return ExitCode::from(1);
    }
    let resolved = resolution.resolved;
    let lock_path = lockfile_path
        .map(Path::to_path_buf)
        .unwrap_or_else(|| default_lockfile_path(&path));
    let lock_label = lock_path.display().to_string();
    let mut lock_written = false;
    if write_lock {
        let lockfile = Lockfile::from_resolved(&resolved);
        let rendered = lockfile.render_json();
        if let Some(parent) = lock_path.parent()
            && let Err(error) = std::fs::create_dir_all(parent)
        {
            emit_invalid(
                &[Diagnostic::error(
                    "DADL_IO_ERROR",
                    &lock_label,
                    format!(
                        "cannot create lockfile directory `{}`: {error}",
                        parent.display()
                    ),
                )],
                format,
            );
            return ExitCode::from(1);
        }
        if let Err(error) = std::fs::write(&lock_path, rendered) {
            emit_invalid(
                &[Diagnostic::error(
                    "DADL_IO_ERROR",
                    &lock_label,
                    format!("cannot write lockfile `{}`: {error}", lock_path.display()),
                )],
                format,
            );
            return ExitCode::from(1);
        }
        lock_written = true;
    }
    if check_lock || (!write_lock && lock_path.is_file()) {
        if !lock_path.is_file() {
            emit_invalid(
                &[Diagnostic::error(
                    "DADL_LOCKFILE_MISMATCH",
                    &lock_label,
                    format!(
                        "lockfile `{}` does not exist; run `dadl plugins --model ... --write-lock`",
                        lock_path.display()
                    ),
                )],
                format,
            );
            return ExitCode::from(1);
        }
        let lockfile = match Lockfile::load(&lock_path, &lock_label) {
            Ok(lockfile) => lockfile,
            Err(diagnostics) => {
                emit_invalid(&diagnostics, format);
                return ExitCode::from(1);
            }
        };
        let diagnostics = lockfile.verify_resolved(&resolved, &lock_label);
        if !diagnostics.is_empty() {
            emit_invalid(&diagnostics, format);
            return ExitCode::from(1);
        }
    }
    match format {
        OutputFormat::Human => {
            println!("Resolved plugins:");
            for plugin in &resolved.plugins {
                print_plugin_summary_human(
                    &plugin.id,
                    &plugin.version,
                    &plugin.description,
                    &plugin.capabilities.sections,
                    &plugin.capabilities.components,
                    &plugin.capabilities.commands,
                    &plugin.capabilities.providers,
                    &plugin.includes,
                    &plugin.requires,
                    &plugin.permissions,
                    plugin.integrity.as_deref(),
                );
            }
            println!("Lock hash: {}", resolved.lock_hash);
            if lock_written {
                println!("Lockfile written: {}", lock_path.display());
            }
        }
        OutputFormat::Json => {
            let mut report = json!({
                "valid": true,
                "plugins": resolved.plugins,
                "lock_hash": resolved.lock_hash,
            });
            if lock_written {
                report["lockfile"] = json!(lock_path.display().to_string());
            }
            println!(
                "{}",
                serde_json::to_string(&report).expect("resolved plugins are serializable")
            );
        }
    }
    ExitCode::SUCCESS
}

fn run_token(actor: &str, secret: Option<String>, ttl_seconds: u64, refresh: bool) -> ExitCode {
    let actor_id = match Uuid::parse_str(actor.trim()) {
        Ok(uuid) => uuid,
        Err(error) => {
            eprintln!("error: invalid actor UUID `{actor}`: {error}");
            return ExitCode::from(1);
        }
    };
    let secret = secret.filter(|value| !value.trim().is_empty()).or_else(|| {
        std::env::var("DADL_AUTH_SECRET")
            .ok()
            .filter(|value| !value.trim().is_empty())
    });
    let Some(secret) = secret else {
        eprintln!("error: missing token secret; pass --secret or set DADL_AUTH_SECRET");
        return ExitCode::from(1);
    };
    let issued = if refresh {
        issue_refresh_token(&secret, actor_id, Some(ttl_seconds))
    } else {
        issue_actor_token(&secret, actor_id, Some(ttl_seconds))
    };
    match issued {
        Ok(token) => {
            println!("{token}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn main() -> ExitCode {
    let Cli {
        plugin_dirs,
        command,
    } = Cli::parse();
    match command {
        Commands::Check {
            path,
            format,
            print_model,
        } => {
            let registry = match registry_or_report(&plugin_dirs, format) {
                Ok(registry) => registry,
                Err(code) => return code,
            };
            let result = check_path(&path, &registry);
            if result.valid {
                emit_valid(
                    result.model.as_ref().expect("valid result has a model"),
                    format,
                    print_model,
                );
                ExitCode::SUCCESS
            } else {
                emit_invalid(&result.diagnostics, format);
                ExitCode::from(1)
            }
        }
        Commands::Build {
            path,
            out,
            base_path,
            format,
        } => run_build(&path, &out, base_path.as_deref(), format, &plugin_dirs),
        Commands::Inspect { path, format } => run_inspect(&path, format, &plugin_dirs),
        Commands::Graph { path, format } => run_graph(&path, format, &plugin_dirs),
        Commands::Eval {
            path,
            entity,
            expression,
            context,
            format,
        } => run_eval(&path, &entity, &expression, &context, format, &plugin_dirs),
        Commands::Init {
            directory,
            template,
        } => run_init(&directory, template),
        Commands::Plugins {
            model,
            lockfile,
            write_lock,
            check_lock,
            format,
        } => run_plugins(
            model,
            format,
            lockfile.as_deref(),
            write_lock,
            check_lock,
            &plugin_dirs,
        ),
        Commands::Plugin { command } => run_plugin_command(command),
        Commands::Migrate {
            path,
            database_url,
            app_id,
            dry_run,
            allow_destructive,
            backfill,
            format,
            database_options,
        } => run_migrate(
            &path,
            &database_url,
            app_id,
            dry_run,
            allow_destructive,
            &backfill,
            format,
            &database_options,
            &plugin_dirs,
        ),
        Commands::Token {
            actor,
            secret,
            ttl_seconds,
            refresh,
        } => run_token(&actor, secret, ttl_seconds, refresh),
        Commands::Dev {
            model,
            database_url,
            bind,
            ui,
            web_dir,
            no_build,
            no_docker,
            seed_role,
            seed_name,
            seed_email,
            no_seed,
            watch,
            database_options,
        } => run_dev(
            model,
            database_url,
            bind,
            ui,
            web_dir,
            no_build,
            no_docker,
            seed_role,
            seed_name,
            seed_email,
            no_seed,
            watch,
            database_options,
            &plugin_dirs,
        ),
    }
}
