use serde_json::Value;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_dadl")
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
    std::env::temp_dir().join(format!(
        "dadl-migrate-{label}-{}-{nanos}",
        std::process::id()
    ))
}

fn model(app_id: &str, extra_field: bool, drop_title: bool) -> String {
    let title = if drop_title {
        String::new()
    } else {
        "      title:\n        type: string\n        required: true\n".to_string()
    };
    let status = if extra_field {
        "      status:\n        type: string\n        required: true\n"
    } else {
        ""
    };
    format!(
        "version: 1\nplugins:\n  - \"@dadl/preset-app\"\napplication:\n  id: {app_id}\n  name: Migrate Demo\nentities:\n  note:\n    fields:\n{title}{status}"
    )
}

#[test]
fn migrate_cli_previews_applies_backfills_and_handles_noop_destructive() {
    let Ok(database_url) = std::env::var("DADL_TEST_DATABASE_URL") else {
        eprintln!("skipping migrate_cli test: DADL_TEST_DATABASE_URL not set");
        return;
    };
    if database_url.trim().is_empty() {
        eprintln!("skipping migrate_cli test: DADL_TEST_DATABASE_URL empty");
        return;
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let app_id = format!("migrate-cli-{nanos}");
    let dir = temp_dir("models");
    std::fs::create_dir_all(&dir).unwrap();
    let model_v1 = dir.join("v1.yaml");
    let model_v2 = dir.join("v2.yaml");
    let model_v3 = dir.join("v3.yaml");
    std::fs::write(&model_v1, model(&app_id, false, false)).unwrap();
    std::fs::write(&model_v2, model(&app_id, true, false)).unwrap();
    std::fs::write(&model_v3, model(&app_id, true, true)).unwrap();

    let v1_arg = model_v1.to_string_lossy().into_owned();
    let v2_arg = model_v2.to_string_lossy().into_owned();
    let v3_arg = model_v3.to_string_lossy().into_owned();
    let db_arg = database_url.clone();
    let app_arg = app_id.clone();

    // Dry-run initial schema preview.
    let dry_v1 = run(&[
        "migrate",
        &v1_arg,
        "--database-url",
        &db_arg,
        "--app-id",
        &app_arg,
        "--dry-run",
        "--format",
        "json",
    ]);
    assert_eq!(dry_v1.status.code(), Some(0), "{}", stderr(&dry_v1));
    let report: Value = serde_json::from_str(&stdout(&dry_v1)).unwrap();
    assert_eq!(report["valid"], true);
    assert_eq!(report["dry_run"], true);
    assert_eq!(report["applied"], false);
    assert_eq!(report["plan"]["changes"][0]["kind"], "create_entity");
    assert_eq!(report["plan"]["to_version"], 1);

    // Apply initial schema.
    let apply_v1 = run(&[
        "migrate",
        &v1_arg,
        "--database-url",
        &db_arg,
        "--app-id",
        &app_arg,
        "--format",
        "json",
    ]);
    assert_eq!(apply_v1.status.code(), Some(0), "{}", stderr(&apply_v1));
    let report: Value = serde_json::from_str(&stdout(&apply_v1)).unwrap();
    assert_eq!(report["applied"], true);
    assert_eq!(report["migration"]["status"], "applied");
    assert_eq!(report["migration"]["to_version"], 1);

    // Repeated identical model is an up-to-date no-op.
    let repeat = run(&[
        "migrate",
        &v1_arg,
        "--database-url",
        &db_arg,
        "--app-id",
        &app_arg,
        "--format",
        "json",
    ]);
    assert_eq!(repeat.status.code(), Some(0), "{}", stderr(&repeat));
    let report: Value = serde_json::from_str(&stdout(&repeat)).unwrap();
    assert_eq!(report["up_to_date"], true);
    assert_eq!(report["applied"], false);

    // Preview required-field backfill.
    let dry_v2 = run(&[
        "migrate",
        &v2_arg,
        "--database-url",
        &db_arg,
        "--app-id",
        &app_arg,
        "--backfill",
        "note.status=active",
        "--dry-run",
        "--format",
        "json",
    ]);
    assert_eq!(dry_v2.status.code(), Some(0), "{}", stderr(&dry_v2));
    let report: Value = serde_json::from_str(&stdout(&dry_v2)).unwrap();
    assert_eq!(report["applied"], false);
    let changes = report["plan"]["changes"].as_array().unwrap();
    assert!(changes.iter().any(|change| {
        change["class"] == "backfill"
            && change["kind"] == "add_field"
            && change["field"] == "status"
            && change["transformation"]
                .as_str()
                .unwrap()
                .contains("active")
    }));

    // Apply backfill migration.
    let apply_v2 = run(&[
        "migrate",
        &v2_arg,
        "--database-url",
        &db_arg,
        "--app-id",
        &app_arg,
        "--backfill",
        "note.status=active",
        "--format",
        "json",
    ]);
    assert_eq!(apply_v2.status.code(), Some(0), "{}", stderr(&apply_v2));
    let report: Value = serde_json::from_str(&stdout(&apply_v2)).unwrap();
    assert_eq!(report["applied"], true);
    assert_eq!(report["migration"]["to_version"], 2);

    // Destructive change requires opt-in.
    let destructive = run(&[
        "migrate",
        &v3_arg,
        "--database-url",
        &db_arg,
        "--app-id",
        &app_arg,
        "--format",
        "json",
    ]);
    assert_eq!(
        destructive.status.code(),
        Some(1),
        "{}",
        stdout(&destructive)
    );
    let report: Value = serde_json::from_str(&stdout(&destructive)).unwrap();
    assert_eq!(report["valid"], false);
    assert_eq!(report["error"]["code"], "DADL_MIGRATION_ERROR");

    let forced = run(&[
        "migrate",
        &v3_arg,
        "--database-url",
        &db_arg,
        "--app-id",
        &app_arg,
        "--allow-destructive",
        "--format",
        "json",
    ]);
    assert_eq!(forced.status.code(), Some(0), "{}", stderr(&forced));
    let report: Value = serde_json::from_str(&stdout(&forced)).unwrap();
    assert_eq!(report["applied"], true);
    assert_eq!(report["migration"]["to_version"], 3);
    let _ = std::fs::remove_dir_all(dir);
}
