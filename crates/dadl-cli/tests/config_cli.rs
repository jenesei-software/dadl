use std::process::Command;

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_dadl")
}

fn base_command() -> Command {
    let mut command = Command::new(cli_bin());
    command
        .arg("dev")
        .env_remove("DADL_DATABASE_POOL_SIZE")
        .env_remove("DADL_DATABASE_CONNECT_TIMEOUT_SECONDS")
        .env_remove("DADL_DATABASE_CONNECT_RETRIES")
        .env_remove("DADL_DATABASE_TLS_MODE")
        .env_remove("DADL_DATABASE_CA_CERT");
    command
}

#[test]
fn dev_invalid_pool_size_fails_before_ui_or_compose() {
    let output = base_command()
        .args(["--database-pool-size", "0", "--no-docker", "--no-build"])
        .output()
        .expect("run dadl dev");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("pool size"), "{stderr}");
    assert!(!stderr.contains("DADL dev server ready"), "{stderr}");
}

#[test]
fn dev_invalid_tls_mode_fails_before_compose() {
    let output = base_command()
        .env("DADL_DATABASE_TLS_MODE", "bogus")
        .args(["--no-docker", "--no-build"])
        .output()
        .expect("run dadl dev");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("invalid PostgreSQL TLS mode"), "{stderr}");
    assert!(!stderr.contains("starting docker compose"), "{stderr}");
}
