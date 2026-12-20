use serde_json::Value;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_dadl")
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn run(args: &[&str]) -> Output {
    Command::new(bin())
        .args(args)
        .output()
        .expect("dadl binary runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    std::env::temp_dir().join(format!("dadl-build-{label}-{}-{nanos}", std::process::id()))
}

const SITE_MODEL: &str = r#"
version: 1
application:
  id: site-build
  name: Site Build
plugins:
  - "@dadl/preset-site"
site:
  title: Site Build
  lang: en
  head:
    meta:
      - name: viewport
        content: width=device-width, initial-scale=1
    fonts:
      - family: Bricolage Grotesque
        weights: [800]
    stylesheets: [/styles.css]
    scripts: [/app.js]
  pages:
    landing:
      body:
        - element: main
          id: stage
          class: stage
          children:
            - element: h1
              text: "DADL & Docs"
            - element: a
              attributes:
                href: /docs
              text: Docs
    docs:
      body:
        - element: p
          text: Documentation
  routes:
    - path: /
      page: landing
    - path: /docs
      page: docs
  assets:
    - path: styles.css
      content: "body { background: #0e0f12; }"
    - path: app.js
      content: "console.log('site');"
"#;

#[test]
fn build_renders_site_pages_assets_and_json_report() {
    let dir = temp_dir("valid");
    std::fs::create_dir_all(&dir).unwrap();
    let model = dir.join("dadl.yaml");
    let out = dir.join("dist");
    std::fs::write(&model, SITE_MODEL).unwrap();
    let model_arg = model.to_string_lossy().into_owned();
    let out_arg = out.to_string_lossy().into_owned();

    let human = run(&["build", &model_arg, "--out", &out_arg]);
    assert_eq!(human.status.code(), Some(0), "{}", stderr(&human));
    let text = stdout(&human);
    assert!(text.contains("Built site to"), "{text}");
    assert!(text.contains("(2 pages, 2 assets)"), "{text}");

    let index = std::fs::read_to_string(out.join("index.html")).unwrap();
    assert!(index.contains("<html lang=\"en\">"));
    assert!(index.contains("<title>Site Build</title>"));
    assert!(
        index.contains("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">")
    );
    assert!(index.contains(
        "https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:wght@800&display=swap"
    ));
    assert!(index.contains("id=\"stage\" class=\"stage\""));
    assert!(index.contains("DADL &amp; Docs"));
    assert!(index.contains("<a href=\"/docs\">Docs</a>"));
    assert!(index.contains("<link rel=\"stylesheet\" href=\"/styles.css\">"));
    assert!(index.contains("<script src=\"/app.js\" defer></script>"));
    let docs = std::fs::read_to_string(out.join("docs/index.html")).unwrap();
    assert!(docs.contains("<title>Site Build</title>"));
    assert!(docs.contains("<p>Documentation</p>"));
    assert_eq!(
        std::fs::read_to_string(out.join("styles.css")).unwrap(),
        "body { background: #0e0f12; }"
    );
    assert_eq!(
        std::fs::read_to_string(out.join("app.js")).unwrap(),
        "console.log('site');"
    );

    let out_json = dir.join("dist-json");
    let out_json_arg = out_json.to_string_lossy().into_owned();
    let json_output = run(&[
        "build",
        &model_arg,
        "--out",
        &out_json_arg,
        "--format",
        "json",
    ]);
    assert_eq!(
        json_output.status.code(),
        Some(0),
        "{}",
        stderr(&json_output)
    );
    let report: Value = serde_json::from_str(&stdout(&json_output)).unwrap();
    assert_eq!(report["valid"], true);
    assert_eq!(
        report["pages"],
        serde_json::json!(["docs/index.html", "index.html"])
    );
    assert_eq!(
        report["assets"],
        serde_json::json!(["app.js", "styles.css"])
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn build_generates_docs_pages_and_merges_report() {
    let dir = temp_dir("docs");
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    std::fs::write(
        dir.join("README.md"),
        "# Docs Home\n\nSee [language](docs/language.md).\n\n## Overview Section\n\nContent.\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("docs/language.md"),
        "# Language\n\n## Rules\n\nBack to [home](../README.md).\n",
    )
    .unwrap();
    let model = r#"
version: 1
application:
  id: docs-build
  name: Docs Build
plugins:
  - "@dadl/preset-site"
site:
  pages:
    landing:
      body:
        - element: main
          text: Landing
  routes:
    - path: /
      page: landing
docs:
  title: Documentation
  sources: [README.md, docs/*.md]
  overview: README.md
"#;
    let model_path = dir.join("dadl.yaml");
    std::fs::write(&model_path, model).unwrap();
    let out = dir.join("dist");
    let output = run(&[
        "build",
        &model_path.to_string_lossy(),
        "--out",
        &out.to_string_lossy(),
        "--format",
        "json",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let report: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(report["valid"], true);
    assert_eq!(
        report["pages"],
        serde_json::json!(["docs/index.html", "docs/language/index.html", "index.html"])
    );
    assert_eq!(
        report["assets"],
        serde_json::json!(["docs/docs.css", "docs/docs.js"])
    );
    let overview = std::fs::read_to_string(out.join("docs/index.html")).unwrap();
    assert!(overview.contains("<h2 id=\"overview-section\">Overview Section</h2>"));
    assert!(overview.contains("href=\"/docs/language/\""));
    let language = std::fs::read_to_string(out.join("docs/language/index.html")).unwrap();
    assert!(language.contains("<h2 id=\"rules\">Rules</h2>"));
    assert!(language.contains("href=\"/docs/\">home</a>"));
    assert!(out.join("docs/docs.css").is_file());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn build_renders_declarative_website_landing_and_docs() {
    let model = workspace_root().join("examples/website/dadl.yaml");
    let out = temp_dir("website");
    let output = run(&[
        "build",
        &model.to_string_lossy(),
        "--out",
        &out.to_string_lossy(),
        "--format",
        "json",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let report: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(report["valid"], true);
    let mut expected_pages = vec![
        "404.html".to_string(),
        "docs/index.html".to_string(),
        "index.html".to_string(),
    ];
    expected_pages.push("docs/ru-RU/index.html".to_string());
    for entry in std::fs::read_dir(workspace_root().join("docs/en-US")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap()
                .to_ascii_lowercase();
            if stem != "readme" {
                expected_pages.push(format!("docs/{stem}/index.html"));
            }
        }
    }
    for entry in std::fs::read_dir(workspace_root().join("docs/ru-RU")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap()
                .to_ascii_lowercase();
            if stem != "readme" {
                expected_pages.push(format!("docs/ru-RU/{stem}/index.html"));
            }
        }
    }
    expected_pages.sort();
    let report_pages: Vec<String> = report["pages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|page| page.as_str().unwrap().to_string())
        .collect();
    assert_eq!(report_pages, expected_pages);
    assert_eq!(
        report["assets"],
        serde_json::json!([
            "assets/particle-wordmark.css",
            "assets/particle-wordmark.js",
            "assets/site.js",
            "docs/docs.css",
            "docs/docs.js",
            "site.css"
        ])
    );
    let landing = std::fs::read_to_string(out.join("index.html")).unwrap();
    assert!(landing.contains("<main id=\"stage\" class=\"stage\">"));
    assert!(landing.contains("<div class=\"wordmark-wrap\" data-wordmark-text=\"DADL\""));
    assert!(landing.contains("<canvas class=\"wordmark-canvas\" aria-hidden=\"true\"></canvas>"));
    assert!(landing.contains("<h1 class=\"wordmark\">DADL</h1>"));
    assert!(landing.contains("<a class=\"landing-docs-link\" href=\"/docs\">Docs</a>"));
    assert!(landing.contains("/assets/particle-wordmark.css"));
    assert!(landing.contains("/assets/particle-wordmark.js"));
    assert!(landing.contains("Bricolage+Grotesque:opsz,wght@12..96,800"));
    assert!(landing.contains("/site.css"));
    let css = std::fs::read_to_string(out.join("site.css")).unwrap();
    assert!(css.contains("--bg: #0e0f12"));
    assert!(css.contains(".landing-docs-link"));
    let wordmark_css = std::fs::read_to_string(out.join("assets/particle-wordmark.css")).unwrap();
    assert!(wordmark_css.contains(".wordmark-wrap"));
    let wordmark_js = std::fs::read_to_string(out.join("assets/particle-wordmark.js")).unwrap();
    assert!(wordmark_js.contains("DEFAULT_COLORS"));
    assert!(wordmark_js.contains("prefers-reduced-motion"));
    assert!(wordmark_js.contains("IntersectionObserver"));
    let overview = std::fs::read_to_string(out.join("docs/index.html")).unwrap();
    assert!(overview.contains("Documentation"));
    assert!(overview.contains("Declarative Application Definition Language"));
    assert!(overview.contains("href=\"/docs/language/\""));
    assert!(overview.contains("href=\"/docs/runtime/\""));
    assert!(overview.contains("href=\"/docs/wordmark-plugin/\""));
    let language = std::fs::read_to_string(out.join("docs/language/index.html")).unwrap();
    assert!(language.contains("DADL MVP language reference"));
    assert!(language.contains(
        "<a href=\"/docs/language/\" class=\"active\" aria-current=\"page\">Language reference</a>"
    ));
    assert!(language.contains("<a href=\"/docs/\">Overview</a>"));
    let wordmark = std::fs::read_to_string(out.join("docs/wordmark-plugin/index.html")).unwrap();
    assert!(wordmark.contains("Particle Wordmark Plugin"));
    assert!(wordmark.contains("href=\"/docs/docs-plugin/\""));
    let ru_language = std::fs::read_to_string(out.join("docs/ru-RU/language/index.html")).unwrap();
    assert!(ru_language.contains("lang=\"ru-RU\""));
    assert!(ru_language.contains("Справочник по языку DADL MVP"));
    assert!(ru_language.contains("<a href=\"/docs/ru-RU/\">Обзор</a>"));
    assert!(ru_language.contains("href=\"/docs/language/\" hreflang=\"en-US\""));
    assert!(out.join("docs/docs.js").is_file());
    assert!(out.join("docs/ru-RU/index.html").is_file());
    let not_found = std::fs::read_to_string(out.join("404.html")).unwrap();
    assert!(not_found.contains("<main class=\"not-found-page\">"));
    assert!(not_found.contains("<h1 id=\"not-found-title\">Page not found</h1>"));
    assert!(not_found.contains("<p id=\"not-found-message\">"));
    assert!(not_found.contains("<a href=\"/docs\">Documentation</a>"));
    assert!(not_found.contains("<a href=\"/\">Landing</a>"));
    assert!(not_found.contains("/assets/site.js"));
    let not_found_js = std::fs::read_to_string(out.join("assets/site.js")).unwrap();
    assert!(not_found_js.contains("Document not found"));
    assert!(not_found_js.contains("not-found-message"));
    let _ = std::fs::remove_dir_all(out);
}

#[test]
fn build_applies_base_path_override_to_site_and_docs() {
    let model = workspace_root().join("examples/website/dadl.yaml");
    let out = temp_dir("website-base-path");
    let output = run(&[
        "build",
        &model.to_string_lossy(),
        "--out",
        &out.to_string_lossy(),
        "--base-path",
        "/dadl",
        "--format",
        "json",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let report: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(report["valid"], true);
    assert!(
        report["pages"]
            .as_array()
            .unwrap()
            .iter()
            .any(|page| page == "docs/index.html")
    );
    assert!(
        report["pages"]
            .as_array()
            .unwrap()
            .iter()
            .any(|page| page == "docs/ru-RU/language/index.html")
    );
    assert!(!out.join("dadl").exists());

    let landing = std::fs::read_to_string(out.join("index.html")).unwrap();
    assert!(landing.contains("href=\"/dadl/docs\""));
    assert!(landing.contains("href=\"/dadl/site.css\""));
    assert!(landing.contains("src=\"/dadl/assets/site.js\""));
    assert!(landing.contains("href=\"/dadl/assets/particle-wordmark.css\""));
    assert!(landing.contains("src=\"/dadl/assets/particle-wordmark.js\""));
    let overview = std::fs::read_to_string(out.join("docs/index.html")).unwrap();
    assert!(overview.contains("<link rel=\"stylesheet\" href=\"/dadl/docs/docs.css\">"));
    assert!(overview.contains("<script src=\"/dadl/docs/docs.js\" defer></script>"));
    assert!(overview.contains("<a class=\"docs-brand\" href=\"/dadl/\">DADL</a>"));
    assert!(overview.contains("href=\"/dadl/docs/language/\""));
    let language = std::fs::read_to_string(out.join("docs/ru-RU/language/index.html")).unwrap();
    assert!(language.contains("href=\"/dadl/docs/language/\" hreflang=\"en-US\""));
    let script = std::fs::read_to_string(out.join("docs/docs.js")).unwrap();
    assert!(script.contains("\"url\":\"/dadl/docs/language/\""));
    let not_found = std::fs::read_to_string(out.join("404.html")).unwrap();
    assert!(not_found.contains("href=\"/dadl/docs\""));
    assert!(not_found.contains("href=\"/dadl/\""));
    let _ = std::fs::remove_dir_all(&out);

    let invalid_out = temp_dir("website-base-path-invalid");
    let invalid = run(&[
        "build",
        &model.to_string_lossy(),
        "--out",
        &invalid_out.to_string_lossy(),
        "--base-path",
        "../escape",
        "--format",
        "json",
    ]);
    assert_eq!(invalid.status.code(), Some(1), "{}", stderr(&invalid));
    let report: Value = serde_json::from_str(&stdout(&invalid)).unwrap();
    assert_eq!(report["valid"], false);
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| { d["code"] == "DADL_INVALID_SITE" && d["path"] == "site.base_path" })
    );
    assert!(!invalid_out.exists());
}

#[test]
fn build_rejects_unknown_component_and_invalid_wordmark_props() {
    let dir = temp_dir("component-invalid");
    std::fs::create_dir_all(&dir).unwrap();
    let unknown = dir.join("unknown.yaml");
    std::fs::write(
        &unknown,
        r#"
version: 1
application:
  id: unknown-component
  name: Unknown Component
plugins:
  - "@dadl/preset-site"
site:
  pages:
    landing:
      body:
        - component: missing_widget
  routes:
    - path: /
      page: landing
"#,
    )
    .unwrap();
    let out = dir.join("out-unknown");
    let output = run(&[
        "build",
        &unknown.to_string_lossy(),
        "--out",
        &out.to_string_lossy(),
        "--format",
        "json",
    ]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let report: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|diagnostic| {
                diagnostic["code"] == "DADL_INVALID_SITE"
                    && diagnostic["path"] == "site.pages.landing.body.0"
            })
    );
    assert!(!out.exists());

    let invalid_props = dir.join("invalid-props.yaml");
    std::fs::write(
        &invalid_props,
        r##"
version: 1
application:
  id: invalid-wordmark
  name: Invalid Wordmark
plugins:
  - "@dadl/preset-site"
site:
  pages:
    landing:
      body:
        - component: particle_wordmark
          props:
            colors: ["#F3F2EE"]
  routes:
    - path: /
      page: landing
"##,
    )
    .unwrap();
    let out = dir.join("out-invalid-props");
    let output = run(&[
        "build",
        &invalid_props.to_string_lossy(),
        "--out",
        &out.to_string_lossy(),
        "--format",
        "json",
    ]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let report: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|diagnostic| {
                diagnostic["code"] == "DADL_INVALID_WORDMARK"
                    && diagnostic["path"] == "site.pages.landing.body.0.props.text"
            })
    );
    assert!(!out.exists());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn build_rejects_missing_plugin_invalid_site_and_traversal() {
    let dir = temp_dir("invalid");
    std::fs::create_dir_all(&dir).unwrap();

    let missing_plugin = dir.join("missing-plugin.yaml");
    std::fs::write(
        &missing_plugin,
        "version: 1\napplication:\n  id: x\n  name: X\nsite:\n  pages:\n    p:\n      body: []\n  routes:\n    - path: /\n      page: p\n",
    )
    .unwrap();
    let out = dir.join("out-missing");
    let output = run(&[
        "build",
        &missing_plugin.to_string_lossy(),
        "--out",
        &out.to_string_lossy(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("DADL_MISSING_CAPABILITY"),
        "{}",
        stderr(&output)
    );
    assert!(!out.exists());

    let invalid_site = dir.join("invalid-site.yaml");
    let invalid = SITE_MODEL.replace("- path: /docs", "- path: /../escape");
    std::fs::write(&invalid_site, invalid).unwrap();
    let out = dir.join("out-invalid");
    let output_json = run(&[
        "build",
        &invalid_site.to_string_lossy(),
        "--out",
        &out.to_string_lossy(),
        "--format",
        "json",
    ]);
    assert_eq!(output_json.status.code(), Some(1));
    let report: Value = serde_json::from_str(&stdout(&output_json)).unwrap();
    assert_eq!(report["valid"], false);
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|diagnostic| diagnostic["code"] == "DADL_INVALID_SITE")
    );
    assert!(!out.exists());

    let no_site = dir.join("no-site.yaml");
    std::fs::write(
        &no_site,
        "version: 1\napplication:\n  id: bare\n  name: Bare\nplugins:\n  - \"@dadl/preset-site\"\n",
    )
    .unwrap();
    let out = dir.join("out-no-site");
    let output = run(&[
        "build",
        &no_site.to_string_lossy(),
        "--out",
        &out.to_string_lossy(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("DADL_INVALID_SITE"),
        "{}",
        stderr(&output)
    );
    assert!(!out.exists());
    let _ = std::fs::remove_dir_all(dir);
}
