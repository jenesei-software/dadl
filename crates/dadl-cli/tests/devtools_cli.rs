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

fn example(relative: &str) -> String {
    workspace_root()
        .join("examples")
        .join(relative)
        .to_string_lossy()
        .into_owned()
}

fn run(args: &[&str]) -> Output {
    Command::new(bin())
        .current_dir(workspace_root())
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
    std::env::temp_dir().join(format!("dadl-cli-{label}-{}-{nanos}", std::process::id()))
}

#[test]
fn inspect_human_and_json_outputs() {
    let path = example("issue-tracker/dadl.yaml");
    let human = run(&["inspect", &path]);
    assert_eq!(human.status.code(), Some(0), "{}", stderr(&human));
    let text = stdout(&human);
    assert!(text.contains("issue-tracker (Issue Tracker)"));
    assert!(text.contains("Entities: 5 | Fields: 23 | Computed fields: 6"));
    assert!(text.contains("Permissions: user_entity=user"));
    assert!(text.contains("Workflows:"));
    assert!(text.contains("Views: default=issue_list pages=13"));
    assert!(text.contains("display: string computed="));

    let json_output = run(&["inspect", &path, "--format", "json"]);
    assert_eq!(
        json_output.status.code(),
        Some(0),
        "{}",
        stderr(&json_output)
    );
    let report: Value = serde_json::from_str(&stdout(&json_output)).unwrap();
    assert_eq!(report["application_id"], "issue-tracker");
    assert_eq!(report["entity_count"], 5);
    assert_eq!(report["computed_field_count"], 6);
    assert_eq!(report["entities"].as_array().unwrap().len(), 5);
    assert_eq!(report["permissions"]["user_entity"], "user");
    assert_eq!(
        report["permissions"]["policies"]["issue"]["delete"][0],
        "admin"
    );
    assert_eq!(
        report["permissions"]["policies"]["project"]["read"][0],
        "admin"
    );
    assert_eq!(
        report["permissions"]["policies"]["comment"]["read"][1],
        "member"
    );
    assert_eq!(report["workflows"][0]["field"], "status");
    assert_eq!(report["workflows"][0]["initial"], "open");
    assert_eq!(
        report["workflows"][0]["transitions"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(report["views"]["default"], "issue_list");
    assert_eq!(report["views"]["pages"].as_array().unwrap().len(), 13);

    let invalid = run(&["inspect", &example("invalid/invalid-root.yaml")]);
    assert_eq!(invalid.status.code(), Some(1));
    assert!(stderr(&invalid).contains("DADL_INVALID_VALUE"));
}

#[test]
fn inspect_reports_workflow_guards() {
    let directory = temp_dir("inspect-guard");
    std::fs::create_dir_all(&directory).unwrap();
    let model_path = directory.join("dadl.yaml");
    std::fs::write(
        &model_path,
        r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: guard-inspect
  name: Guard Inspect
entities:
  issue:
    fields:
      title:
        type: string
      status:
        type: enum
        values: [open, done]
workflows:
  issue:
    field: status
    initial: open
    transitions:
      - from: open
        to: done
        guard: 'title != ""'
"#,
    )
    .unwrap();
    let path = model_path.to_string_lossy().into_owned();
    let human = run(&["inspect", &path]);
    assert_eq!(human.status.code(), Some(0), "{}", stderr(&human));
    assert!(stdout(&human).contains("guard=`title != \"\"`"));

    let json_output = run(&["inspect", &path, "--format", "json"]);
    assert_eq!(
        json_output.status.code(),
        Some(0),
        "{}",
        stderr(&json_output)
    );
    let report: Value = serde_json::from_str(&stdout(&json_output)).unwrap();
    assert_eq!(
        report["workflows"][0]["transitions"][0]["guard"],
        "title != \"\""
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn graph_human_json_and_mermaid_outputs() {
    let path = example("computed-fields/dadl.yaml");
    let human = run(&["graph", &path]);
    assert_eq!(human.status.code(), Some(0), "{}", stderr(&human));
    let text = stdout(&human);
    assert!(text.contains("Entity order:"));
    assert!(text.contains("evaluation order: greeting, subtotal, doubled"));
    assert!(text.contains("- doubled = subtotal * 2"));
    assert!(text.contains("dependencies: subtotal"));
    assert!(text.contains("external inputs: price, quantity"));

    let json_output = run(&["graph", &path, "--format", "json"]);
    assert_eq!(
        json_output.status.code(),
        Some(0),
        "{}",
        stderr(&json_output)
    );
    let report: Value = serde_json::from_str(&stdout(&json_output)).unwrap();
    let entity = &report["entities"][0];
    assert_eq!(entity["entity"], "order");
    assert_eq!(entity["evaluation_order"].as_array().unwrap().len(), 3);
    let nodes = entity["nodes"].as_array().unwrap();
    let doubled = nodes
        .iter()
        .find(|node| node["field"] == "doubled")
        .expect("doubled node");
    assert_eq!(doubled["dependencies"][0], "subtotal");
    let subtotal = nodes
        .iter()
        .find(|node| node["field"] == "subtotal")
        .expect("subtotal node");
    let inputs: Vec<&str> = subtotal["external_inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect();
    assert_eq!(inputs, vec!["price", "quantity"]);

    let mermaid = run(&["graph", &path, "--format", "mermaid"]);
    assert_eq!(mermaid.status.code(), Some(0), "{}", stderr(&mermaid));
    let diagram = stdout(&mermaid);
    assert!(diagram.contains("flowchart LR"));
    assert!(diagram.contains("order_subtotal --> order_doubled"));
    assert!(diagram.contains("order_subtotal[\"subtotal = price * quantity\"]"));
}

#[test]
fn eval_debugger_success_and_errors() {
    let path = example("computed-fields/dadl.yaml");
    let success = run(&[
        "eval",
        &path,
        "--entity",
        "order",
        "--expression",
        "subtotal * 2",
        "--context",
        r#"{"price":"10.5","quantity":2}"#,
        "--format",
        "json",
    ]);
    assert_eq!(success.status.code(), Some(0), "{}", stderr(&success));
    let report: Value = serde_json::from_str(&stdout(&success)).unwrap();
    assert_eq!(report["valid"], true);
    assert_eq!(report["entity"], "order");
    assert_eq!(report["type"], "decimal");
    assert_eq!(report["references"][0], "subtotal");
    let value = report["value"].as_str().expect("decimal string result");
    assert_eq!(value.parse::<f64>().unwrap(), 42.0);

    let human = run(&[
        "eval",
        &path,
        "--entity",
        "order",
        "--expression",
        "greeting",
        "--context",
        r#"{"customer":"Bob"}"#,
    ]);
    assert_eq!(human.status.code(), Some(0), "{}", stderr(&human));
    let text = stdout(&human);
    assert!(text.contains("type: string"));
    assert!(text.contains("references: greeting"));
    assert!(text.contains("result: \"Hello, Bob\""));

    let issue = example("issue-tracker/dadl.yaml");
    let fallback = run(&[
        "eval",
        &issue,
        "--entity",
        "issue",
        "--expression",
        r#"coalesce(assignee.name, "Unassigned")"#,
        "--context",
        r#"{"title":"Fix","status":"open","assignee":null}"#,
        "--format",
        "json",
    ]);
    assert_eq!(fallback.status.code(), Some(0), "{}", stderr(&fallback));
    let fallback_report: Value = serde_json::from_str(&stdout(&fallback)).unwrap();
    assert_eq!(fallback_report["value"], "Unassigned");
    assert_eq!(fallback_report["references"][0], "assignee.name");

    let unknown_entity = run(&[
        "eval",
        &path,
        "--entity",
        "ghost",
        "--expression",
        "1 + 1",
        "--format",
        "json",
    ]);
    assert_eq!(unknown_entity.status.code(), Some(1));
    let error: Value = serde_json::from_str(&stdout(&unknown_entity)).unwrap();
    assert_eq!(error["valid"], false);
    assert_eq!(error["error"]["code"], "DADL_UNKNOWN_ENTITY");

    let bad_context = run(&[
        "eval",
        &path,
        "--entity",
        "order",
        "--expression",
        "1 + 1",
        "--context",
        "{not-json",
        "--format",
        "json",
    ]);
    assert_eq!(bad_context.status.code(), Some(1));
    let error: Value = serde_json::from_str(&stdout(&bad_context)).unwrap();
    assert_eq!(error["error"]["code"], "DADL_INVALID_CONTEXT");

    let bad_expression = run(&[
        "eval",
        &path,
        "--entity",
        "order",
        "--expression",
        "missing + 1",
        "--format",
        "json",
    ]);
    assert_eq!(bad_expression.status.code(), Some(1));
    let error: Value = serde_json::from_str(&stdout(&bad_expression)).unwrap();
    assert_eq!(error["error"]["code"], "DADL_INVALID_EXPRESSION");

    let wrong_type = run(&[
        "eval",
        &issue,
        "--entity",
        "issue",
        "--expression",
        "title",
        "--context",
        r#"{"title":123}"#,
        "--format",
        "json",
    ]);
    assert_eq!(wrong_type.status.code(), Some(1));
    let error: Value = serde_json::from_str(&stdout(&wrong_type)).unwrap();
    assert_eq!(error["error"]["code"], "DADL_INVALID_CONTEXT");
}

#[test]
fn init_creates_templates_and_refuses_overwrite() {
    let blank_dir = temp_dir("blank");
    let blank = run(&["init", blank_dir.to_str().unwrap(), "--template", "blank"]);
    assert_eq!(blank.status.code(), Some(0), "{}", stderr(&blank));
    assert!(stdout(&blank).contains("template: blank"));
    let blank_file = blank_dir.join("dadl.yaml");
    assert!(blank_file.is_file());
    let check_blank = run(&["check", blank_file.to_str().unwrap()]);
    assert_eq!(
        check_blank.status.code(),
        Some(0),
        "{}",
        stderr(&check_blank)
    );
    assert_eq!(stdout(&check_blank).trim(), "OK: my-app (1 entities)");

    let issue_dir = temp_dir("issue");
    let issue = run(&[
        "init",
        issue_dir.to_str().unwrap(),
        "--template",
        "issue-tracker",
    ]);
    assert_eq!(issue.status.code(), Some(0), "{}", stderr(&issue));
    let issue_file = issue_dir.join("dadl.yaml");
    let check_issue = run(&["check", issue_file.to_str().unwrap()]);
    assert_eq!(
        check_issue.status.code(),
        Some(0),
        "{}",
        stderr(&check_issue)
    );
    assert_eq!(
        stdout(&check_issue).trim(),
        "OK: issue-tracker (5 entities)"
    );

    std::fs::write(&blank_file, "sentinel\n").unwrap();
    let overwrite = run(&["init", blank_dir.to_str().unwrap()]);
    assert_eq!(overwrite.status.code(), Some(1));
    assert!(stderr(&overwrite).contains("already exists"));
    assert_eq!(std::fs::read_to_string(&blank_file).unwrap(), "sentinel\n");

    let bad_template = run(&[
        "init",
        temp_dir("bad").to_str().unwrap(),
        "--template",
        "unknown",
    ]);
    assert_eq!(bad_template.status.code(), Some(2));
    assert!(stderr(&bad_template).contains("invalid value"));

    let _ = std::fs::remove_dir_all(&blank_dir);
    let _ = std::fs::remove_dir_all(&issue_dir);
}

#[test]
fn plugin_init_scaffolds_external_wasm_plugin_and_build_refreshes_integrity() {
    let dir = temp_dir("plugin-scaffold");
    let dir_arg = dir.to_string_lossy().into_owned();
    let init = run(&["plugin", "init", &dir_arg, "--id", "@acme/demo"]);
    assert_eq!(init.status.code(), Some(0), "{}", stderr(&init));
    assert!(stdout(&init).contains("Created 5 files"));
    for file in [
        "manifest.json",
        "plugin.wat",
        "plugin.wasm",
        "model.yaml",
        "README.md",
    ] {
        assert!(dir.join(file).is_file(), "missing scaffold file {file}");
    }
    let manifest_path = dir.join("manifest.json");
    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(&manifest_path).unwrap()).unwrap();
    let integrity = manifest["integrity"].as_str().unwrap().to_string();
    assert_eq!(manifest["id"], "@acme/demo");
    assert_eq!(manifest["sections"][0], "example");
    assert_eq!(manifest["components"][0], "example_widget");
    assert!(integrity.starts_with("sha256:"));

    let listed = run(&["plugins", "--plugin-dir", &dir_arg, "--format", "json"]);
    assert_eq!(listed.status.code(), Some(0), "{}", stderr(&listed));
    let listed_report: Value = serde_json::from_str(&stdout(&listed)).unwrap();
    let external = listed_report["plugins"]
        .as_array()
        .unwrap()
        .iter()
        .find(|plugin| plugin["id"] == "@acme/demo")
        .expect("scaffold plugin listed");
    assert_eq!(external["components"][0], "example_widget");
    assert_eq!(external["integrity"], integrity);

    let model = dir.join("model.yaml");
    let model_arg = model.to_string_lossy().into_owned();
    let check = run(&["check", &model_arg, "--plugin-dir", &dir_arg]);
    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert!(stdout(&check).contains("OK: plugin-example-app"));

    let resolved = run(&[
        "plugins",
        "--model",
        &model_arg,
        "--plugin-dir",
        &dir_arg,
        "--format",
        "json",
    ]);
    assert_eq!(resolved.status.code(), Some(0), "{}", stderr(&resolved));
    let resolved_report: Value = serde_json::from_str(&stdout(&resolved)).unwrap();
    assert!(
        resolved_report["plugins"]
            .as_array()
            .unwrap()
            .iter()
            .any(|plugin| plugin["id"] == "@acme/demo" && plugin["integrity"] == integrity)
    );
    assert!(
        resolved_report["lock_hash"]
            .as_str()
            .unwrap()
            .starts_with("sha256:")
    );

    let out = temp_dir("plugin-scaffold-out");
    let out_arg = out.to_string_lossy().into_owned();
    let build = run(&[
        "build",
        &model_arg,
        "--out",
        &out_arg,
        "--plugin-dir",
        &dir_arg,
        "--format",
        "json",
    ]);
    assert_eq!(build.status.code(), Some(0), "{}", stderr(&build));
    let build_report: Value = serde_json::from_str(&stdout(&build)).unwrap();
    assert_eq!(build_report["valid"], true);
    assert_eq!(build_report["pages"], serde_json::json!(["index.html"]));
    let html = std::fs::read_to_string(out.join("index.html")).unwrap();
    assert!(html.contains("<div class=\"example-widget\">Rendered by wasm plugin</div>"));
    assert!(html.contains(
        "<style>.example-widget{padding:1rem;border:1px solid #7cc2f5;border-radius:8px}</style>"
    ));

    // Tamper manifest integrity; `plugin build` must recompile and refresh it.
    let mut tampered: Value =
        serde_json::from_str(&std::fs::read_to_string(&manifest_path).unwrap()).unwrap();
    tampered["integrity"] = serde_json::json!(
        "sha256:0000000000000000000000000000000000000000000000000000000000000000"
    );
    std::fs::write(
        &manifest_path,
        serde_json::to_string_pretty(&tampered).unwrap(),
    )
    .unwrap();
    let rebuild = run(&["plugin", "build", &dir_arg]);
    assert_eq!(rebuild.status.code(), Some(0), "{}", stderr(&rebuild));
    assert!(stdout(&rebuild).contains("Updated"));
    let refreshed: Value =
        serde_json::from_str(&std::fs::read_to_string(&manifest_path).unwrap()).unwrap();
    assert_eq!(refreshed["integrity"], integrity);
    let reload = run(&["plugins", "--plugin-dir", &dir_arg, "--format", "json"]);
    assert_eq!(reload.status.code(), Some(0), "{}", stderr(&reload));

    let overwrite = run(&["plugin", "init", &dir_arg]);
    assert_eq!(overwrite.status.code(), Some(1));
    assert!(stderr(&overwrite).contains("refusing to overwrite"));
    assert_eq!(
        serde_json::from_str::<Value>(&std::fs::read_to_string(&manifest_path).unwrap()).unwrap()["integrity"],
        integrity
    );

    let empty = temp_dir("plugin-scaffold-empty");
    std::fs::create_dir_all(&empty).unwrap();
    let missing = run(&["plugin", "build", &empty.to_string_lossy()]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(stderr(&missing).contains("cannot read"));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&out);
    let _ = std::fs::remove_dir_all(&empty);
}

#[test]
fn token_command_issues_signed_token_and_reports_errors() {
    let actor = "33333333-3333-3333-3333-333333333333";
    let output = run(&[
        "token",
        "--actor",
        actor,
        "--secret",
        "test-secret",
        "--ttl-seconds",
        "60",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let token = stdout(&output).trim().to_string();
    let parts: Vec<&str> = token.split('.').collect();
    assert_eq!(parts.len(), 3, "token: {token}");
    assert_eq!(parts[0], "dadl1");
    assert!(!parts[1].is_empty());
    assert!(!parts[2].is_empty());

    let missing_secret = Command::new(bin())
        .current_dir(workspace_root())
        .env_remove("DADL_AUTH_SECRET")
        .args(["token", "--actor", actor])
        .output()
        .expect("dadl binary runs");
    assert_eq!(missing_secret.status.code(), Some(1));
    assert!(stderr(&missing_secret).contains("missing token secret"));

    let invalid_actor = run(&["token", "--actor", "not-a-uuid", "--secret", "test-secret"]);
    assert_eq!(invalid_actor.status.code(), Some(1));
    assert!(stderr(&invalid_actor).contains("invalid actor UUID"));
}
