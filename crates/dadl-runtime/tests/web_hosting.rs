use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use dadl_data::InMemoryStorage;
use dadl_parser::DocumentFormat;
use dadl_runtime::{Runtime, RuntimeError, RuntimeOptions, load_model_str};
use tower::ServiceExt;
use uuid::Uuid;

fn model_source() -> &'static str {
    r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: web-hosting
  name: Web Hosting
entities:
  note:
    fields:
      title:
        type: string
        required: true
views:
  default: note_list
  navigation:
    - label: Notes
      view: note_list
  pages:
    note_list:
      type: table
      entity: note
      title: Notes
      columns:
        - field: title
"#
}

async fn body_text(response: axum::response::Response) -> String {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body bytes");
    String::from_utf8(bytes.to_vec()).expect("utf8 body")
}

#[tokio::test]
async fn static_web_hosting_serves_assets_spa_fallback_and_keeps_api_precedence() {
    let web_dir = std::env::temp_dir().join(format!("dadl-web-{}", Uuid::new_v4().simple()));
    std::fs::create_dir_all(web_dir.join("assets")).unwrap();
    std::fs::write(
        web_dir.join("index.html"),
        "<!doctype html><html><body><div id=\"root\">SPA ROOT</div></body></html>",
    )
    .unwrap();
    std::fs::write(web_dir.join("assets/app.js"), "console.log('dadl');").unwrap();

    let model = load_model_str(model_source(), DocumentFormat::Yaml).unwrap();
    let runtime = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions::default(),
    )
    .await
    .unwrap();
    let app = runtime.router_with_web_dir(&web_dir).unwrap();

    let response = app
        .clone()
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(body_text(response).await.contains("SPA ROOT"));

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/assets/app.js")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(body_text(response).await.contains("console.log('dadl')"));

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/some/client/route")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(body_text(response).await.contains("SPA ROOT"));

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/model")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let model_json = body_text(response).await;
    assert!(model_json.contains("\"id\":\"web-hosting\""));

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(body_text(response).await.contains("\"status\":\"ok\""));

    let missing = web_dir.join("does-not-exist");
    let error = runtime.router_with_web_dir(&missing).unwrap_err();
    assert!(matches!(error, RuntimeError::Io(_)));
    let _ = std::fs::remove_dir_all(&web_dir);
}

#[tokio::test]
async fn static_web_hosting_serves_static_404_when_present() {
    let web_dir = std::env::temp_dir().join(format!("dadl-web-404-{}", Uuid::new_v4().simple()));
    std::fs::create_dir_all(web_dir.join("docs")).unwrap();
    std::fs::write(
        web_dir.join("index.html"),
        "<!doctype html><html><body>LANDING</body></html>",
    )
    .unwrap();
    std::fs::write(
        web_dir.join("404.html"),
        "<!doctype html><html><body><main class=\"not-found-page\">NOT FOUND PAGE</main></body></html>",
    )
    .unwrap();
    std::fs::write(
        web_dir.join("docs/index.html"),
        "<!doctype html><html><body>DOCS INDEX</body></html>",
    )
    .unwrap();

    let model = load_model_str(model_source(), DocumentFormat::Yaml).unwrap();
    let runtime = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions::default(),
    )
    .await
    .unwrap();
    let app = runtime.router_with_web_dir(&web_dir).unwrap();

    let response = app
        .clone()
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(body_text(response).await.contains("LANDING"));

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/docs/")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(body_text(response).await.contains("DOCS INDEX"));

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/docs/does-not-exist")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert!(body_text(response).await.contains("NOT FOUND PAGE"));

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/model")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(body_text(response).await.contains("\"id\":\"web-hosting\""));
    let _ = std::fs::remove_dir_all(&web_dir);
}
