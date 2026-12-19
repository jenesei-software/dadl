use std::path::{Path, PathBuf};
use std::process::Command;

fn runtime_bin() -> &'static str {
    env!("CARGO_BIN_EXE_dadl-runtime")
}

fn model_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/issue-tracker/dadl.yaml")
}

fn base_command() -> Command {
    let mut command = Command::new(runtime_bin());
    command
        .arg("--model")
        .arg(model_path())
        .args([
            "--database-url",
            "postgres://postgres:postgres@127.0.0.1:1/dadl_test",
            "--bind",
            "127.0.0.1:0",
        ])
        .env_remove("DADL_DATABASE_POOL_SIZE")
        .env_remove("DADL_DATABASE_CONNECT_TIMEOUT_SECONDS")
        .env_remove("DADL_DATABASE_CONNECT_RETRIES")
        .env_remove("DADL_DATABASE_TLS_MODE")
        .env_remove("DADL_DATABASE_CA_CERT");
    command
}

#[test]
fn invalid_pool_size_flag_fails_before_connect_or_bind() {
    let output = base_command()
        .args(["--database-pool-size", "0"])
        .output()
        .expect("run dadl-runtime");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("configuration error"), "{stderr}");
    assert!(stderr.contains("pool size"), "{stderr}");
    assert!(!stderr.contains("listening on"), "{stderr}");
}

#[test]
fn invalid_pool_size_env_fails_before_connect() {
    let output = base_command()
        .env("DADL_DATABASE_POOL_SIZE", "0")
        .output()
        .expect("run dadl-runtime");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("configuration error"), "{stderr}");
    assert!(stderr.contains("pool size"), "{stderr}");
    assert!(!stderr.contains("listening on"), "{stderr}");
}

#[test]
fn invalid_tls_mode_env_fails_before_connect() {
    let output = base_command()
        .env("DADL_DATABASE_TLS_MODE", "bogus")
        .output()
        .expect("run dadl-runtime");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("invalid PostgreSQL TLS mode"), "{stderr}");
    assert!(!stderr.contains("listening on"), "{stderr}");
}

#[test]
fn invalid_ca_certificate_fails_before_connect() {
    let missing = std::env::temp_dir().join("dadl-missing-runtime-ca.pem");
    let _ = std::fs::remove_file(&missing);
    let output = base_command()
        .args(["--database-tls-mode", "verify-full", "--database-ca-cert"])
        .arg(&missing)
        .output()
        .expect("run dadl-runtime");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("cannot read database CA certificate"),
        "{stderr}"
    );
    assert!(!stderr.contains("listening on"), "{stderr}");
}

#[test]
fn flags_override_invalid_env_pool_size() {
    let output = base_command()
        .env("DADL_DATABASE_POOL_SIZE", "0")
        .args([
            "--database-pool-size",
            "4",
            "--database-connect-timeout-seconds",
            "1",
            "--database-connect-retries",
            "0",
        ])
        .output()
        .expect("run dadl-runtime");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("pool size"), "{stderr}");
    assert!(
        stderr.contains("failed to connect to PostgreSQL") || stderr.contains("storage error"),
        "{stderr}"
    );
}
