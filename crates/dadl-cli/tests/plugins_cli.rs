use dadl_kernel::sha256_integrity;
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

fn temp_model(label: &str, source: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "dadl-plugins-{label}-{}-{nanos}.yaml",
        std::process::id()
    ));
    std::fs::write(&path, source).expect("write temp model");
    path
}

#[test]
fn plugins_lists_registry_in_human_and_json() {
    let human = run(&["plugins"]);
    assert_eq!(human.status.code(), Some(0), "{}", stderr(&human));
    let text = stdout(&human);
    assert!(text.contains("Available plugins:"));
    assert!(text.contains("@dadl/plugin-data-core@0.1.0"));
    assert!(text.contains("sections=entities"));
    assert!(text.contains("@dadl/plugin-docs@0.1.0"));
    assert!(text.contains("sections=docs"));
    assert!(text.contains("@dadl/plugin-html@0.1.0"));
    assert!(text.contains("@dadl/plugin-particle-wordmark@0.1.0"));
    assert!(text.contains("components=particle_wordmark"));
    assert!(text.contains("@dadl/plugin-site@0.1.0"));
    assert!(text.contains("sections=site"));
    assert!(text.contains("@dadl/preset-app@0.1.0"));
    assert!(text.contains("@dadl/preset-site@0.1.0"));
    assert!(text.contains("includes=@dadl/plugin-data-core"));

    let json_output = run(&["plugins", "--format", "json"]);
    assert_eq!(
        json_output.status.code(),
        Some(0),
        "{}",
        stderr(&json_output)
    );
    let report: Value = serde_json::from_str(&stdout(&json_output)).unwrap();
    let plugins = report["plugins"].as_array().unwrap();
    assert_eq!(plugins.len(), 14);
    assert_eq!(plugins[0]["id"], "@dadl/plugin-data-core");
    assert_eq!(plugins[0]["sections"][0], "entities");
    assert_eq!(plugins[1]["id"], "@dadl/plugin-docs");
    assert_eq!(plugins[2]["id"], "@dadl/plugin-html");
    assert_eq!(plugins[3]["id"], "@dadl/plugin-particle-wordmark");
    assert_eq!(plugins[3]["components"][0], "particle_wordmark");
    assert_eq!(plugins[4]["id"], "@dadl/plugin-permissions");
    assert_eq!(plugins[5]["id"], "@dadl/plugin-runtime-http");
    assert_eq!(plugins[5]["providers"][0], "runtime:http");
    assert_eq!(plugins[6]["id"], "@dadl/plugin-site");
    assert_eq!(plugins[7]["id"], "@dadl/plugin-storage-memory");
    assert_eq!(plugins[8]["id"], "@dadl/plugin-storage-postgres");
    assert_eq!(plugins[9]["id"], "@dadl/plugin-views");
    assert_eq!(plugins[10]["id"], "@dadl/plugin-web-runtime");
    assert_eq!(plugins[10]["providers"][0], "web-runtime:spa");
    assert_eq!(plugins[11]["id"], "@dadl/plugin-workflows");
    assert_eq!(plugins[12]["id"], "@dadl/preset-app");
    assert_eq!(plugins[13]["id"], "@dadl/preset-site");
}

#[test]
fn plugins_resolves_model_and_emits_lock_hash() {
    let model = workspace_root().join("examples/issue-tracker/dadl.yaml");
    let model_arg = model.to_string_lossy().into_owned();
    let json_output = run(&["plugins", "--model", &model_arg, "--format", "json"]);
    assert_eq!(
        json_output.status.code(),
        Some(0),
        "{}",
        stderr(&json_output)
    );
    let report: Value = serde_json::from_str(&stdout(&json_output)).unwrap();
    assert_eq!(report["valid"], true);
    let ids: Vec<&str> = report["plugins"]
        .as_array()
        .unwrap()
        .iter()
        .map(|plugin| plugin["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        vec![
            "@dadl/plugin-data-core",
            "@dadl/plugin-permissions",
            "@dadl/plugin-workflows",
            "@dadl/plugin-views",
            "@dadl/plugin-storage-memory",
            "@dadl/plugin-storage-postgres",
            "@dadl/plugin-runtime-http",
            "@dadl/plugin-web-runtime",
            "@dadl/preset-app",
        ]
    );
    let lock_hash = report["lock_hash"].as_str().unwrap();
    assert!(lock_hash.starts_with("sha256:"));
    let repeat = run(&["plugins", "--model", &model_arg, "--format", "json"]);
    assert_eq!(stdout(&repeat), stdout(&json_output));

    let human = run(&["plugins", "--model", &model_arg]);
    assert_eq!(human.status.code(), Some(0), "{}", stderr(&human));
    let text = stdout(&human);
    assert!(text.contains("Resolved plugins:"));
    assert!(text.contains("Lock hash: sha256:"));
}

#[test]
fn plugins_loads_external_manifest_directory_and_reports_integrity() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir =
        std::env::temp_dir().join(format!("dadl-external-cli-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let response = r#"{"diagnostics":[]}"#;
    let packed = (((40960u64) << 32) | response.len() as u64) as i64;
    let wat = format!(
        r#"(module
  (memory (export "memory") 2)
  (data (i32.const 40960) "{{\"diagnostics\":[]}}")
  (func (export "dadl_validate") (param i32 i32) (result i64)
    (i64.const {packed})))"#
    );
    let wasm = wat::parse_str(&wat).expect("valid wasm fixture");
    std::fs::write(dir.join("plugin.wasm"), &wasm).unwrap();
    let integrity = sha256_integrity(&wasm);
    let manifest = serde_json::json!({
        "id": "@acme/plugin-extra",
        "version": "0.1.0",
        "dadl": "^0.1",
          "manifest_version": 1,
          "abi": "^1.0",
        "description": "External CLI plugin",
        "sections": ["extra"],
        "permissions": {
            "filesystem": ["read:data/config.txt"],
            "network": ["http:api.example.com"],
            "environment": ["DADL_TEST_TOKEN"]
        },
        "entry": "plugin.wasm",
        "integrity": integrity
    });
    std::fs::write(
        dir.join("plugin.json"),
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();
    let dir_arg = dir.to_string_lossy().into_owned();

    let json_output = run(&["plugins", "--plugin-dir", &dir_arg, "--format", "json"]);
    assert_eq!(
        json_output.status.code(),
        Some(0),
        "{}",
        stderr(&json_output)
    );
    let report: Value = serde_json::from_str(&stdout(&json_output)).unwrap();
    let plugins = report["plugins"].as_array().unwrap();
    assert_eq!(plugins.len(), 15);
    let external = plugins
        .iter()
        .find(|plugin| plugin["id"] == "@acme/plugin-extra")
        .expect("external plugin listed");
    assert_eq!(external["sections"][0], "extra");
    assert_eq!(
        external["permissions"]["filesystem"][0],
        "read:data/config.txt"
    );
    assert_eq!(external["integrity"], integrity);

    let human = run(&["plugins", "--plugin-dir", &dir_arg]);
    assert_eq!(human.status.code(), Some(0), "{}", stderr(&human));
    let text = stdout(&human);
    assert!(text.contains("@acme/plugin-extra@0.1.0"));
    assert!(text.contains("permissions=filesystem[read:data/config.txt]"));
    assert!(text.contains(&format!("integrity={integrity}")));

    let model = temp_model(
        "external",
        "version: 1\napplication:\n  id: external\n  name: External\nplugins:\n  - \"@acme/plugin-extra\"\nextra:\n  enabled: true\n",
    );
    let model_arg = model.to_string_lossy().into_owned();
    let check = run(&[
        "check",
        &model_arg,
        "--plugin-dir",
        &dir_arg,
        "--format",
        "json",
    ]);
    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    let check_report: Value = serde_json::from_str(&stdout(&check)).unwrap();
    assert_eq!(check_report["valid"], true);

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
    assert_eq!(resolved_report["plugins"][0]["id"], "@acme/plugin-extra");
    assert_eq!(resolved_report["plugins"][0]["integrity"], integrity);
    assert!(
        resolved_report["lock_hash"]
            .as_str()
            .unwrap()
            .starts_with("sha256:")
    );
    // A valid manifest whose WASM hook reports a diagnostic fails check with it.
    let bad_dir = std::env::temp_dir().join(format!(
        "dadl-external-cli-bad-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&bad_dir).unwrap();
    let diagnostic_response =
        r#"{"diagnostics":[{"code":"DADL_WASM_CLI","path":"extra.value","message":"bad value"}]}"#;
    let bad_packed = (((40960u64) << 32) | diagnostic_response.len() as u64) as i64;
    let bad_wat = format!(
        r#"(module
  (memory (export "memory") 2)
  (data (i32.const 40960) "{{\"diagnostics\":[{{\"code\":\"DADL_WASM_CLI\",\"path\":\"extra.value\",\"message\":\"bad value\"}}]}}")
  (func (export "dadl_validate") (param i32 i32) (result i64)
    (i64.const {bad_packed})))"#
    );
    let bad_wasm = wat::parse_str(&bad_wat).expect("valid wasm fixture");
    std::fs::write(bad_dir.join("plugin.wasm"), &bad_wasm).unwrap();
    let mut bad_manifest = manifest.clone();
    bad_manifest["entry"] = serde_json::json!("plugin.wasm");
    bad_manifest["integrity"] = serde_json::json!(sha256_integrity(&bad_wasm));
    std::fs::write(
        bad_dir.join("plugin.json"),
        serde_json::to_string_pretty(&bad_manifest).unwrap(),
    )
    .unwrap();
    let bad_dir_arg = bad_dir.to_string_lossy().into_owned();
    let bad_check = run(&[
        "check",
        &model_arg,
        "--plugin-dir",
        &bad_dir_arg,
        "--format",
        "json",
    ]);
    assert_eq!(bad_check.status.code(), Some(1), "{}", stderr(&bad_check));
    let bad_check_report: Value = serde_json::from_str(&stdout(&bad_check)).unwrap();
    assert!(
        bad_check_report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| { d["code"] == "DADL_WASM_CLI" && d["path"] == "extra.value" })
    );
    let _ = std::fs::remove_dir_all(bad_dir);
    let _ = std::fs::remove_file(model);

    // Tampered artifact must fail before plugin commands do any work.
    std::fs::write(dir.join("plugin.wasm"), b"\0asm\x01\0\0\x01").unwrap();
    let bad = run(&["plugins", "--plugin-dir", &dir_arg, "--format", "json"]);
    assert_eq!(bad.status.code(), Some(1));
    let bad_report: Value = serde_json::from_str(&stdout(&bad)).unwrap();
    assert_eq!(bad_report["valid"], false);
    assert!(
        bad_report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| {
                d["code"] == "DADL_INVALID_PLUGIN"
                    && d["path"] == "external.plugin.json.integrity"
                    && d["message"]
                        .as_str()
                        .unwrap()
                        .contains("integrity mismatch")
            })
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn plugins_writes_checks_and_verifies_lockfile() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("dadl-lock-cli-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let model = dir.join("dadl.yaml");
    let out = dir.join("dist");
    std::fs::write(
        &model,
        r#"version: 1
application:
  id: lock-demo
  name: Lock Demo
plugins:
  - "@dadl/preset-site"
site:
  pages:
    home:
      body:
        - element: p
          text: Home
  routes:
    - path: /
      page: home
"#,
    )
    .unwrap();
    let model_arg = model.to_string_lossy().into_owned();
    let lock_path = dir.join("dadl.lock");
    let custom_lock = dir.join("custom.lock");

    let written = run(&[
        "plugins",
        "--model",
        &model_arg,
        "--write-lock",
        "--format",
        "json",
    ]);
    assert_eq!(written.status.code(), Some(0), "{}", stderr(&written));
    let report: Value = serde_json::from_str(&stdout(&written)).unwrap();
    assert_eq!(report["valid"], true);
    assert_eq!(report["lockfile"], lock_path.to_string_lossy().as_ref());
    assert!(lock_path.is_file());
    let lock: Value = serde_json::from_str(&std::fs::read_to_string(&lock_path).unwrap()).unwrap();
    assert_eq!(lock["lock_version"], 1);
    assert_eq!(lock["platform_version"], dadl_kernel::PLATFORM_VERSION);
    assert_eq!(lock["host_abi_version"], dadl_kernel::HOST_ABI_VERSION);
    assert_eq!(
        lock["manifest_schema_version"],
        dadl_kernel::MANIFEST_SCHEMA_VERSION
    );
    assert!(lock["lock_hash"].as_str().unwrap().starts_with("sha256:"));
    assert_eq!(lock["plugins"][0]["id"], "@dadl/plugin-html");

    for flag in ["--check-lock", "--frozen"] {
        let checked = run(&["plugins", "--model", &model_arg, flag, "--format", "json"]);
        assert_eq!(checked.status.code(), Some(0), "{}", stderr(&checked));
        let report: Value = serde_json::from_str(&stdout(&checked)).unwrap();
        assert_eq!(report["valid"], true);
    }

    let check = run(&["check", &model_arg, "--format", "json"]);
    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    let built = run(&[
        "build",
        &model_arg,
        "--out",
        &out.to_string_lossy(),
        "--format",
        "json",
    ]);
    assert_eq!(built.status.code(), Some(0), "{}", stderr(&built));

    // Tampered lockfile fails frozen/check/build before output writes.
    let original_lock = std::fs::read_to_string(&lock_path).unwrap();
    let tampered = original_lock.replace("\"version\": \"0.1.0\"", "\"version\": \"9.9.9\"");
    std::fs::write(&lock_path, tampered).unwrap();
    let frozen = run(&[
        "plugins", "--model", &model_arg, "--frozen", "--format", "json",
    ]);
    assert_eq!(frozen.status.code(), Some(1));
    let report: Value = serde_json::from_str(&stdout(&frozen)).unwrap();
    assert!(report["diagnostics"].as_array().unwrap().iter().any(|d| {
        d["code"] == "DADL_INVALID_LOCKFILE" && d["path"].as_str().unwrap().ends_with(".lock_hash")
    }));
    let check_stale = run(&["check", &model_arg, "--format", "json"]);
    assert_eq!(check_stale.status.code(), Some(1));
    let out_invalid = dir.join("dist-invalid");
    let build_stale = run(&[
        "build",
        &model_arg,
        "--out",
        &out_invalid.to_string_lossy(),
        "--format",
        "json",
    ]);
    assert_eq!(build_stale.status.code(), Some(1));
    assert!(!out_invalid.exists());

    // Missing lockfile fails frozen but is allowed for normal check without a lock.
    std::fs::remove_file(&lock_path).unwrap();
    let frozen_missing = run(&["plugins", "--model", &model_arg, "--frozen"]);
    assert_eq!(frozen_missing.status.code(), Some(1));
    assert!(stderr(&frozen_missing).contains("DADL_LOCKFILE_MISMATCH"));
    let check_no_lock = run(&["check", &model_arg, "--format", "json"]);
    assert_eq!(check_no_lock.status.code(), Some(0));

    // Custom lock path works and does not create the default sibling file.
    let custom = run(&[
        "plugins",
        "--model",
        &model_arg,
        "--lockfile",
        &custom_lock.to_string_lossy(),
        "--write-lock",
    ]);
    assert_eq!(custom.status.code(), Some(0), "{}", stderr(&custom));
    assert!(custom_lock.is_file());
    assert!(!lock_path.exists());
    let custom_check = run(&[
        "plugins",
        "--model",
        &model_arg,
        "--lockfile",
        &custom_lock.to_string_lossy(),
        "--check-lock",
    ]);
    assert_eq!(
        custom_check.status.code(),
        Some(0),
        "{}",
        stderr(&custom_check)
    );

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn plugins_reports_unknown_plugin_and_fails_nonzero() {
    let path = temp_model(
        "unknown",
        "version: 1\napplication:\n  id: bad\n  name: Bad\nplugins:\n  - \"@dadl/missing\"\n",
    );
    let path_arg = path.to_string_lossy().into_owned();
    let human = run(&["plugins", "--model", &path_arg]);
    assert_eq!(human.status.code(), Some(1));
    let text = stderr(&human);
    assert!(text.contains("plugins.0"), "{text}");
    assert!(text.contains("DADL_UNKNOWN_PLUGIN"), "{text}");

    let json_output = run(&["plugins", "--model", &path_arg, "--format", "json"]);
    assert_eq!(json_output.status.code(), Some(1));
    let report: Value = serde_json::from_str(&stdout(&json_output)).unwrap();
    assert_eq!(report["valid"], false);
    assert_eq!(report["diagnostics"][0]["code"], "DADL_UNKNOWN_PLUGIN");
    let _ = std::fs::remove_file(path);
}
