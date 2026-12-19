//! Shared PostgreSQL pool/TLS CLI options and env resolution.

use clap::Args;
use dadl_data_postgres::{
    DEFAULT_CONNECT_RETRIES, DEFAULT_CONNECT_TIMEOUT_SECONDS, DEFAULT_POOL_SIZE, PostgresOptions,
    PostgresTlsMode,
};
use std::path::PathBuf;

/// PostgreSQL pool/TLS options exposed by both `dadl-runtime` and `dadl dev`.
#[derive(Debug, Clone, Args)]
pub struct DatabaseOptionsArgs {
    /// Maximum PostgreSQL pooled connections (env DADL_DATABASE_POOL_SIZE)
    #[arg(long, env = "DADL_DATABASE_POOL_SIZE")]
    database_pool_size: Option<usize>,
    /// PostgreSQL connect timeout in seconds (env DADL_DATABASE_CONNECT_TIMEOUT_SECONDS)
    #[arg(long, env = "DADL_DATABASE_CONNECT_TIMEOUT_SECONDS")]
    database_connect_timeout_seconds: Option<u64>,
    /// PostgreSQL startup connect retries (env DADL_DATABASE_CONNECT_RETRIES)
    #[arg(long, env = "DADL_DATABASE_CONNECT_RETRIES")]
    database_connect_retries: Option<u32>,
    /// PostgreSQL TLS mode: disable, require, or verify-full (env DADL_DATABASE_TLS_MODE)
    #[arg(long, env = "DADL_DATABASE_TLS_MODE")]
    database_tls_mode: Option<String>,
    /// CA certificate PEM for verify-full TLS (env DADL_DATABASE_CA_CERT)
    #[arg(long, env = "DADL_DATABASE_CA_CERT")]
    database_ca_cert: Option<PathBuf>,
}

impl DatabaseOptionsArgs {
    /// Resolve parsed flags/env into validated PostgreSQL options.
    pub fn resolve(&self) -> Result<PostgresOptions, String> {
        let tls = match &self.database_tls_mode {
            Some(value) => value
                .parse::<PostgresTlsMode>()
                .map_err(|error| error.to_string())?,
            None => PostgresTlsMode::Disable,
        };
        let options = PostgresOptions {
            pool_size: self.database_pool_size.unwrap_or(DEFAULT_POOL_SIZE),
            connect_timeout_seconds: self
                .database_connect_timeout_seconds
                .unwrap_or(DEFAULT_CONNECT_TIMEOUT_SECONDS),
            connect_retries: self
                .database_connect_retries
                .unwrap_or(DEFAULT_CONNECT_RETRIES),
            tls,
            ca_cert_path: self.database_ca_cert.clone(),
        };
        options.validate().map_err(|error| error.to_string())?;
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[derive(Parser)]
    struct TestCli {
        #[command(flatten)]
        database: DatabaseOptionsArgs,
    }

    fn parse(args: &[&str]) -> DatabaseOptionsArgs {
        TestCli::try_parse_from(args)
            .expect("test CLI parses")
            .database
    }

    #[test]
    fn resolves_defaults() {
        let options = parse(&["test"]).resolve().expect("defaults resolve");
        assert_eq!(options, PostgresOptions::default());
    }

    #[test]
    fn resolves_explicit_pool_and_tls_flags() {
        let options = parse(&[
            "test",
            "--database-pool-size",
            "3",
            "--database-connect-timeout-seconds",
            "7",
            "--database-connect-retries",
            "2",
            "--database-tls-mode",
            "verify-full",
        ])
        .resolve()
        .expect("flags resolve");
        assert_eq!(options.pool_size, 3);
        assert_eq!(options.connect_timeout_seconds, 7);
        assert_eq!(options.connect_retries, 2);
        assert_eq!(options.tls, PostgresTlsMode::VerifyFull);
        assert_eq!(options.ca_cert_path, None);
    }

    #[test]
    fn rejects_invalid_values_and_modes() {
        let error = parse(&["test", "--database-pool-size", "0"])
            .resolve()
            .expect_err("zero pool size must fail");
        assert!(error.contains("pool size"), "{error}");

        let error = parse(&["test", "--database-tls-mode", "bogus"])
            .resolve()
            .expect_err("invalid TLS mode must fail");
        assert!(error.contains("invalid PostgreSQL TLS mode"), "{error}");

        let error = parse(&[
            "test",
            "--database-tls-mode",
            "require",
            "--database-ca-cert",
            "ca.pem",
        ])
        .resolve()
        .expect_err("CA with require must fail");
        assert!(
            error.contains("only valid with TLS mode `verify-full`"),
            "{error}"
        );
    }
}
