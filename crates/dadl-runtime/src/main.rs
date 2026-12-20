use clap::Parser;
use dadl_data_postgres::PostgresStorage;
use dadl_runtime::{
    DatabaseOptionsArgs, Runtime, RuntimeError, RuntimeOptions, SecurityOptions, load_model,
};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "dadl-runtime", version, about = "DADL HTTP Runtime API server")]
struct Args {
    /// Path to a .yaml, .yml, or .json DADL model
    #[arg(long)]
    model: PathBuf,
    /// PostgreSQL connection URL
    #[arg(long)]
    database_url: String,
    /// Application id (defaults to model application.id)
    #[arg(long)]
    app_id: Option<String>,
    /// Bind address for HTTP server
    #[arg(long, default_value = "127.0.0.1:3000")]
    bind: String,
    /// Allow destructive schema changes on startup
    #[arg(long)]
    allow_destructive: bool,
    /// Directory containing built web runtime assets (served with SPA fallback)
    #[arg(long)]
    web_dir: Option<PathBuf>,
    /// HMAC secret enabling signed bearer-token authentication (env DADL_AUTH_SECRET)
    #[arg(long)]
    token_secret: Option<String>,
    /// Watch the model file and hot-reload schema/computed state on changes
    #[arg(long, env = "DADL_WATCH_MODEL")]
    watch_model: bool,
    /// Model watcher polling interval in seconds
    #[arg(long, env = "DADL_WATCH_MODEL_INTERVAL_SECONDS", default_value_t = 1)]
    watch_model_interval_seconds: u64,
    /// Enable local `/api/dev/*` endpoints (disabled by default)
    #[arg(long)]
    dev_endpoints: bool,
    /// Optional bearer token required on `/api/dev/*` (env DADL_DEV_TOKEN)
    #[arg(long, env = "DADL_DEV_TOKEN")]
    dev_token: Option<String>,
    /// Allowed CORS origin (repeatable, or env DADL_CORS_ORIGINS comma list)
    #[arg(long = "cors-origin")]
    cors_origins: Vec<String>,
    /// Rate limit in requests per second (0 or unset disables)
    #[arg(long)]
    rate_limit_rps: Option<u32>,
    /// Apply rate-limit buckets per client IP instead of globally
    #[arg(long)]
    rate_limit_per_ip: bool,
    /// Use PostgreSQL-backed shared rate-limit buckets (requires --rate-limit-rps)
    #[arg(long, env = "DADL_RATE_LIMIT_SHARED")]
    rate_limit_shared: bool,
    /// PEM certificate chain enabling HTTPS termination
    #[arg(long, env = "DADL_TLS_CERT")]
    tls_cert: Option<PathBuf>,
    /// PEM PKCS#8 private key for --tls-cert
    #[arg(long, env = "DADL_TLS_KEY")]
    tls_key: Option<PathBuf>,
    /// Delete workflow audit entries older than this many days on startup and periodically
    #[arg(long, env = "DADL_AUDIT_RETENTION_DAYS")]
    audit_retention_days: Option<u32>,
    /// Periodic workflow audit pruning interval in seconds (0 disables periodic runs)
    #[arg(
        long,
        env = "DADL_AUDIT_RETENTION_INTERVAL_SECONDS",
        default_value_t = 3600
    )]
    audit_retention_interval_seconds: u64,
    /// Access token lifetime in seconds for refresh responses
    #[arg(long, env = "DADL_TOKEN_TTL_SECONDS", default_value_t = 3600)]
    token_ttl_seconds: u64,
    /// Refresh token lifetime in seconds
    #[arg(long, env = "DADL_REFRESH_TTL_SECONDS", default_value_t = 86400)]
    refresh_ttl_seconds: u64,
    /// Statically revoked bearer token or jti (repeatable, env comma list)
    #[arg(
        long = "revoked-token",
        env = "DADL_AUTH_REVOKED_TOKENS",
        value_delimiter = ','
    )]
    revoked_tokens: Vec<String>,
    /// JWKS JSON file enabling OIDC RS256 bearer token verification
    #[arg(long, env = "DADL_OIDC_JWKS_FILE")]
    oidc_jwks_file: Option<PathBuf>,
    /// JWKS URL enabling remote OIDC RS256 bearer token verification
    #[arg(long, env = "DADL_OIDC_JWKS_URL")]
    oidc_jwks_url: Option<String>,
    /// OIDC discovery document URL used to resolve `jwks_uri`
    #[arg(long, env = "DADL_OIDC_DISCOVERY_URL")]
    oidc_discovery_url: Option<String>,
    /// Remote JWKS cache TTL in seconds (0 disables caching)
    #[arg(long, env = "DADL_OIDC_JWKS_CACHE_SECONDS", default_value_t = 300)]
    oidc_jwks_cache_seconds: u64,
    /// Expected OIDC issuer claim
    #[arg(long, env = "DADL_OIDC_ISSUER")]
    oidc_issuer: Option<String>,
    /// Expected OIDC audience claim
    #[arg(long, env = "DADL_OIDC_AUDIENCE")]
    oidc_audience: Option<String>,
    /// Public OIDC client id enabling hosted authorization-code login
    #[arg(long, env = "DADL_OIDC_CLIENT_ID")]
    oidc_client_id: Option<String>,
    /// Optional confidential OIDC client secret used only server-side for code exchange
    #[arg(long, env = "DADL_OIDC_CLIENT_SECRET")]
    oidc_client_secret: Option<String>,
    /// OIDC redirect URI returning to the web runtime callback
    #[arg(long, env = "DADL_OIDC_REDIRECT_URI")]
    oidc_redirect_uri: Option<String>,
    /// Space-separated OIDC scopes for authorization redirect
    #[arg(long, env = "DADL_OIDC_SCOPES")]
    oidc_scopes: Option<String>,
    /// Explicit OIDC authorization endpoint (otherwise resolved via discovery)
    #[arg(long, env = "DADL_OIDC_AUTHORIZATION_ENDPOINT")]
    oidc_authorization_endpoint: Option<String>,
    /// Explicit OIDC token endpoint (otherwise resolved via discovery)
    #[arg(long, env = "DADL_OIDC_TOKEN_ENDPOINT")]
    oidc_token_endpoint: Option<String>,
    #[command(flatten)]
    database_options: DatabaseOptionsArgs,
}

fn resolve_token_secret(argument: Option<String>) -> Option<String> {
    argument
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            std::env::var("DADL_AUTH_SECRET")
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
}

fn resolve_cors_origins(arguments: Vec<String>) -> Vec<String> {
    if !arguments.is_empty() {
        return arguments;
    }
    std::env::var("DADL_CORS_ORIGINS")
        .ok()
        .map(|value| {
            value
                .split(',')
                .map(str::trim)
                .filter(|origin| !origin.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("dadl-runtime: {error}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), RuntimeError> {
    let args = Args::parse();
    let database_options = args
        .database_options
        .resolve()
        .map_err(RuntimeError::Config)?;
    let model = load_model(&args.model)?;
    let tls_enabled = args.tls_cert.is_some() || args.tls_key.is_some();
    let app_id = args.app_id.unwrap_or_else(|| model.application.id.clone());
    let storage =
        PostgresStorage::connect_with_options(&args.database_url, &app_id, database_options)
            .await
            .map_err(RuntimeError::Storage)?;
    let runtime = Runtime::new(
        Box::new(storage),
        model,
        RuntimeOptions {
            allow_destructive: args.allow_destructive,
            backfills: BTreeMap::new(),
            model_watch_path: args.watch_model.then(|| args.model.clone()),
            model_watch_interval_seconds: args.watch_model_interval_seconds,
            security: SecurityOptions {
                token_secret: resolve_token_secret(args.token_secret),
                dev_endpoints: args.dev_endpoints,
                dev_token: args.dev_token.filter(|token| !token.trim().is_empty()),
                cors_origins: resolve_cors_origins(args.cors_origins),
                rate_limit_rps: args.rate_limit_rps,
                rate_limit_per_ip: args.rate_limit_per_ip,
                rate_limit_shared: args.rate_limit_shared,
                tls_cert_pem: args.tls_cert,
                tls_key_pem: args.tls_key,
                audit_retention_days: args.audit_retention_days,
                audit_retention_interval_seconds: args.audit_retention_interval_seconds,
                token_ttl_seconds: args.token_ttl_seconds,
                refresh_ttl_seconds: args.refresh_ttl_seconds,
                revoked_tokens: args
                    .revoked_tokens
                    .into_iter()
                    .map(|token| token.trim().to_string())
                    .filter(|token| !token.is_empty())
                    .collect(),
                oidc_jwks_file: args.oidc_jwks_file,
                oidc_jwks_url: args.oidc_jwks_url.filter(|value| !value.trim().is_empty()),
                oidc_discovery_url: args
                    .oidc_discovery_url
                    .filter(|value| !value.trim().is_empty()),
                oidc_jwks_cache_seconds: args.oidc_jwks_cache_seconds,
                oidc_issuer: args.oidc_issuer.filter(|value| !value.trim().is_empty()),
                oidc_audience: args.oidc_audience.filter(|value| !value.trim().is_empty()),
                oidc_client_id: args.oidc_client_id.filter(|value| !value.trim().is_empty()),
                oidc_client_secret: args
                    .oidc_client_secret
                    .filter(|value| !value.trim().is_empty()),
                oidc_redirect_uri: args
                    .oidc_redirect_uri
                    .filter(|value| !value.trim().is_empty()),
                oidc_scopes: args.oidc_scopes.filter(|value| !value.trim().is_empty()),
                oidc_authorization_endpoint: args
                    .oidc_authorization_endpoint
                    .filter(|value| !value.trim().is_empty()),
                oidc_token_endpoint: args
                    .oidc_token_endpoint
                    .filter(|value| !value.trim().is_empty()),
            },
        },
    )
    .await?;
    let scheme = if tls_enabled { "https" } else { "http" };
    eprintln!(
        "dadl-runtime listening on {scheme}://{} (app: {})",
        args.bind, app_id
    );
    dadl_runtime::serve(runtime, &args.bind, args.web_dir.as_deref()).await
}
