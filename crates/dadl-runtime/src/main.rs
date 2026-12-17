use clap::Parser;
use dadl_data_postgres::PostgresStorage;
use dadl_runtime::{Runtime, RuntimeError, RuntimeOptions, load_model};
use std::collections::BTreeMap;
use std::path::PathBuf;
use tokio::net::TcpListener;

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
    let model = load_model(&args.model)?;
    let app_id = args.app_id.unwrap_or_else(|| model.application.id.clone());
    let storage = PostgresStorage::connect(&args.database_url, &app_id)
        .await
        .map_err(RuntimeError::Storage)?;
    let runtime = Runtime::new(
        Box::new(storage),
        model,
        RuntimeOptions {
            allow_destructive: args.allow_destructive,
            backfills: BTreeMap::new(),
        },
    )
    .await?;
    let app = match &args.web_dir {
        Some(web_dir) => runtime.router_with_web_dir(web_dir)?,
        None => runtime.router(),
    };
    let listener = TcpListener::bind(&args.bind)
        .await
        .map_err(|error| RuntimeError::Bind(format!("cannot bind `{}`: {error}", args.bind)))?;
    eprintln!(
        "dadl-runtime listening on http://{} (app: {})",
        args.bind, app_id
    );
    axum::serve(listener, app)
        .await
        .map_err(|error| RuntimeError::Bind(error.to_string()))
}
