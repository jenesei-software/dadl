use serde_json::Value;
use std::path::PathBuf;
use std::process::{Command, Output};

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

#[test]
fn valid_yaml_exits_zero() {
    let output = run(&["check", &example("issue-tracker/dadl.yaml")]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output).trim(), "OK: issue-tracker (3 entities)");
}

#[test]
fn valid_json_exits_zero() {
    let output = run(&["check", &example("issue-tracker/dadl.json")]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output).trim(), "OK: issue-tracker (3 entities)");
}

#[test]
fn yaml_and_json_print_identical_models() {
    let yaml = run(&[
        "check",
        &example("issue-tracker/dadl.yaml"),
        "--print-model",
    ]);
    let json = run(&[
        "check",
        &example("issue-tracker/dadl.json"),
        "--print-model",
    ]);
    assert_eq!(yaml.status.code(), Some(0), "{}", stderr(&yaml));
    assert_eq!(json.status.code(), Some(0), "{}", stderr(&json));
    assert_eq!(stdout(&yaml), stdout(&json));
    let parsed: Value = serde_json::from_str(&stdout(&yaml)).unwrap();
    assert_eq!(parsed["application"]["id"], "issue-tracker");
    assert_eq!(
        parsed["entities"]["issue"]["fields"]["title"]["required"],
        true
    );
    assert_eq!(
        parsed["entities"]["issue"]["fields"]["title"]["unique"],
        false
    );
}

#[test]
fn invalid_fixtures_exit_one_with_expected_diagnostics() {
    let cases = [
        ("invalid-root.yaml", "version", "DADL_INVALID_VALUE"),
        ("invalid-root.yaml", "application.id", "DADL_INVALID_NAME"),
        ("invalid-entity.yaml", "entities._bad", "DADL_INVALID_NAME"),
        (
            "invalid-entity.yaml",
            "entities._bad.extra",
            "DADL_UNKNOWN_PROPERTY",
        ),
        (
            "invalid-field.yaml",
            "entities.issue.fields.title.type",
            "DADL_INVALID_FIELD_TYPE",
        ),
        (
            "invalid-field.yaml",
            "entities.issue.fields.title.weird",
            "DADL_UNKNOWN_PROPERTY",
        ),
        (
            "invalid-constraints.yaml",
            "entities.issue.fields.status.values",
            "DADL_INVALID_CONSTRAINT",
        ),
        (
            "invalid-constraints.yaml",
            "entities.issue.fields.owner.target",
            "DADL_MISSING_PROPERTY",
        ),
        (
            "invalid-defaults.yaml",
            "entities.issue.fields.status.default",
            "DADL_INVALID_DEFAULT",
        ),
        (
            "invalid-defaults.yaml",
            "entities.issue.fields.due.default",
            "DADL_INVALID_DEFAULT",
        ),
        (
            "invalid-defaults.yaml",
            "entities.issue.fields.required.required",
            "DADL_INVALID_TYPE",
        ),
        (
            "unknown-reference.yaml",
            "entities.issue.fields.assignee.target",
            "DADL_UNKNOWN_REFERENCE",
        ),
        ("yaml-anchor.yaml", "$", "DADL_PARSE_ANCHOR"),
        ("yaml-alias.yaml", "$", "DADL_PARSE_ALIAS"),
        ("yaml-tag.yaml", "$", "DADL_PARSE_TAG"),
        ("yaml-non-string-key.yaml", "$", "DADL_PARSE_NON_STRING_KEY"),
        ("yaml-duplicate-key.yaml", "$", "DADL_DUPLICATE_KEY"),
        ("json-duplicate-key.json", "$", "DADL_DUPLICATE_KEY"),
    ];

    for (fixture, path, code) in cases {
        let output = run(&["check", &example(&format!("invalid/{fixture}"))]);
        assert_eq!(
            output.status.code(),
            Some(1),
            "{fixture} should fail: {}",
            stderr(&output)
        );
        assert!(
            stdout(&output).is_empty(),
            "{fixture} should not print stdout"
        );
        let text = stderr(&output);
        assert!(
            text.contains(&format!("{path}: ")),
            "{fixture} missing path {path}: {text}"
        );
        assert!(
            text.contains(&format!("({code})")),
            "{fixture} missing code {code}: {text}"
        );
    }
}

#[test]
fn json_output_contract_for_valid_and_invalid() {
    let valid = run(&[
        "check",
        &example("issue-tracker/dadl.yaml"),
        "--format",
        "json",
    ]);
    assert_eq!(valid.status.code(), Some(0), "{}", stderr(&valid));
    let parsed: Value = serde_json::from_str(&stdout(&valid)).unwrap();
    assert_eq!(parsed["valid"], true);
    assert_eq!(parsed["diagnostics"], Value::Array(vec![]));
    assert!(parsed.get("model").is_none());

    let invalid = run(&[
        "check",
        &example("invalid/unknown-reference.yaml"),
        "--format",
        "json",
    ]);
    assert_eq!(invalid.status.code(), Some(1), "{}", stderr(&invalid));
    assert!(stderr(&invalid).is_empty());
    let parsed: Value = serde_json::from_str(&stdout(&invalid)).unwrap();
    assert_eq!(parsed["valid"], false);
    let diagnostics = parsed["diagnostics"].as_array().unwrap();
    assert!(!diagnostics.is_empty());
    for diagnostic in diagnostics {
        assert_eq!(diagnostic["severity"], "error");
        assert!(diagnostic["code"].as_str().is_some());
        assert!(diagnostic["path"].as_str().is_some());
        assert!(diagnostic["message"].as_str().is_some());
    }
}

#[test]
fn json_output_with_print_model_includes_model() {
    let output = run(&[
        "check",
        &example("issue-tracker/dadl.yaml"),
        "--format",
        "json",
        "--print-model",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let parsed: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(parsed["valid"], true);
    assert_eq!(parsed["model"]["application"]["id"], "issue-tracker");
}

#[test]
fn invalid_document_print_model_emits_no_model() {
    let output = run(&[
        "check",
        &example("invalid/unknown-reference.yaml"),
        "--print-model",
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("DADL_UNKNOWN_REFERENCE"));
}

#[test]
fn usage_errors_exit_two() {
    let output = run(&["check"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("Usage"));

    let output = run(&["check", &example("issue-tracker/dadl.yaml"), "--unknown"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("Usage"));
}

#[test]
fn missing_file_and_unsupported_extension_exit_one() {
    let missing = run(&["check", "does-not-exist.yaml"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(stderr(&missing).contains("DADL_IO_ERROR"));

    let unsupported = run(&["check", "does-not-exist.txt"]);
    assert_eq!(unsupported.status.code(), Some(1));
    assert!(stderr(&unsupported).contains("DADL_UNSUPPORTED_FORMAT"));
}

#[test]
fn explicit_stable_ids_are_printed_and_yaml_json_models_match() {
    let yaml = run(&["check", &example("stable-ids/dadl.yaml"), "--print-model"]);
    let json = run(&["check", &example("stable-ids/dadl.json"), "--print-model"]);
    assert_eq!(yaml.status.code(), Some(0), "{}", stderr(&yaml));
    assert_eq!(json.status.code(), Some(0), "{}", stderr(&json));
    assert_eq!(stdout(&yaml), stdout(&json));
    let parsed: Value = serde_json::from_str(&stdout(&yaml)).unwrap();
    assert_eq!(parsed["entities"]["work_item"]["id"], "entity:issue-core");
    assert_eq!(
        parsed["entities"]["work_item"]["fields"]["summary"]["id"],
        "field:issue_title"
    );
}

#[test]
fn computed_fields_are_printed_and_yaml_json_models_match() {
    let yaml = run(&[
        "check",
        &example("computed-fields/dadl.yaml"),
        "--print-model",
    ]);
    let json = run(&[
        "check",
        &example("computed-fields/dadl.json"),
        "--print-model",
    ]);
    assert_eq!(yaml.status.code(), Some(0), "{}", stderr(&yaml));
    assert_eq!(json.status.code(), Some(0), "{}", stderr(&json));
    assert_eq!(stdout(&yaml), stdout(&json));
    let parsed: Value = serde_json::from_str(&stdout(&yaml)).unwrap();
    let order = &parsed["entities"]["order"]["fields"];
    assert_eq!(order["subtotal"]["id"], "field:order_subtotal");
    assert_eq!(order["subtotal"]["computed"], "price * quantity");
    assert_eq!(order["doubled"]["computed"], "subtotal * 2");
    assert_eq!(
        order["greeting"]["computed"],
        "concat(\"Hello, \", customer)"
    );
}
