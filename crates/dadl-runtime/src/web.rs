use axum::Router;
use std::path::Path;
use tower_http::services::{ServeDir, ServeFile};

/// Attach static web runtime hosting to an existing API router. Static sites with a
/// `404.html` get a real 404 not-found response; otherwise unknown paths fall back to
/// `index.html` for SPA routing.
pub(crate) fn attach_web_dir(router: Router, web_dir: &Path) -> Router {
    let not_found_file = web_dir.join("404.html");
    if not_found_file.is_file() {
        let service = ServeDir::new(web_dir).not_found_service(ServeFile::new(not_found_file));
        return router.fallback_service(service);
    }
    let index_file = web_dir.join("index.html");
    let service = ServeDir::new(web_dir).fallback(ServeFile::new(index_file));
    router.fallback_service(service)
}
