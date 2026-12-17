use axum::Router;
use std::path::Path;
use tower_http::services::{ServeDir, ServeFile};

/// Attach static web runtime hosting with SPA fallback to an existing API router.
pub(crate) fn attach_web_dir(router: Router, web_dir: &Path) -> Router {
    let index_file = web_dir.join("index.html");
    let service = ServeDir::new(web_dir).fallback(ServeFile::new(index_file));
    router.fallback_service(service)
}
