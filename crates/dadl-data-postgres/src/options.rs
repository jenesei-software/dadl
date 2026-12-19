use dadl_data::DataError;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

pub const DEFAULT_POOL_SIZE: usize = 8;
pub const MAX_POOL_SIZE: usize = 64;
pub const DEFAULT_CONNECT_TIMEOUT_SECONDS: u64 = 10;
pub const MAX_CONNECT_TIMEOUT_SECONDS: u64 = 300;
pub const DEFAULT_CONNECT_RETRIES: u32 = 3;
pub const MAX_CONNECT_RETRIES: u32 = 20;

/// TLS transport mode for PostgreSQL connections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PostgresTlsMode {
    /// Plaintext connection (`NoTls`).
    #[default]
    Disable,
    /// Encrypted connection without certificate verification.
    Require,
    /// Encrypted connection with certificate and hostname verification.
    VerifyFull,
}

impl FromStr for PostgresTlsMode {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "disable" => Ok(Self::Disable),
            "require" => Ok(Self::Require),
            "verify-full" => Ok(Self::VerifyFull),
            other => Err(format!(
                "invalid PostgreSQL TLS mode `{other}`; expected one of `disable`, `require`, `verify-full`"
            )),
        }
    }
}

impl fmt::Display for PostgresTlsMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Disable => "disable",
            Self::Require => "require",
            Self::VerifyFull => "verify-full",
        })
    }
}

/// PostgreSQL connection pool and TLS configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostgresOptions {
    pub pool_size: usize,
    pub connect_timeout_seconds: u64,
    pub connect_retries: u32,
    pub tls: PostgresTlsMode,
    pub ca_cert_path: Option<PathBuf>,
}

impl Default for PostgresOptions {
    fn default() -> Self {
        Self {
            pool_size: DEFAULT_POOL_SIZE,
            connect_timeout_seconds: DEFAULT_CONNECT_TIMEOUT_SECONDS,
            connect_retries: DEFAULT_CONNECT_RETRIES,
            tls: PostgresTlsMode::Disable,
            ca_cert_path: None,
        }
    }
}

impl PostgresOptions {
    /// Validate option ranges and TLS certificate configuration.
    pub fn validate(&self) -> Result<(), DataError> {
        if !(1..=MAX_POOL_SIZE).contains(&self.pool_size) {
            return Err(config_error(format!(
                "database pool size must be between 1 and {MAX_POOL_SIZE}, got {}",
                self.pool_size
            )));
        }
        if !(1..=MAX_CONNECT_TIMEOUT_SECONDS).contains(&self.connect_timeout_seconds) {
            return Err(config_error(format!(
                "database connect timeout must be between 1 and {MAX_CONNECT_TIMEOUT_SECONDS} seconds, got {}",
                self.connect_timeout_seconds
            )));
        }
        if self.connect_retries > MAX_CONNECT_RETRIES {
            return Err(config_error(format!(
                "database connect retries must be between 0 and {MAX_CONNECT_RETRIES}, got {}",
                self.connect_retries
            )));
        }
        if self.ca_cert_path.is_some() && self.tls != PostgresTlsMode::VerifyFull {
            return Err(config_error(
                "database CA certificate is only valid with TLS mode `verify-full`".to_string(),
            ));
        }
        if let Some(path) = &self.ca_cert_path {
            load_ca_certificate(path)?;
        }
        Ok(())
    }

    /// Load the optional CA certificate when configured for `verify-full`.
    pub(crate) fn load_ca_certificate(&self) -> Result<Option<native_tls::Certificate>, DataError> {
        let Some(path) = &self.ca_cert_path else {
            return Ok(None);
        };
        load_ca_certificate(path).map(Some)
    }
}

fn load_ca_certificate(path: &Path) -> Result<native_tls::Certificate, DataError> {
    let bytes = fs::read(path).map_err(|error| {
        config_error(format!(
            "cannot read database CA certificate `{}`: {error}",
            path.display()
        ))
    })?;
    native_tls::Certificate::from_pem(&bytes).map_err(|error| {
        config_error(format!(
            "invalid database CA certificate `{}`: {error}",
            path.display()
        ))
    })
}

fn config_error(message: String) -> DataError {
    DataError::AdapterFailure {
        message: format!("invalid PostgreSQL configuration: {message}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn defaults_are_local_friendly() {
        let options = PostgresOptions::default();
        assert_eq!(options.pool_size, 8);
        assert_eq!(options.connect_timeout_seconds, 10);
        assert_eq!(options.connect_retries, 3);
        assert_eq!(options.tls, PostgresTlsMode::Disable);
        assert_eq!(options.ca_cert_path, None);
        options.validate().expect("defaults are valid");
    }

    #[test]
    fn rejects_out_of_range_options() {
        let cases = [
            PostgresOptions {
                pool_size: 0,
                ..Default::default()
            },
            PostgresOptions {
                pool_size: 65,
                ..Default::default()
            },
            PostgresOptions {
                connect_timeout_seconds: 0,
                ..Default::default()
            },
            PostgresOptions {
                connect_timeout_seconds: 301,
                ..Default::default()
            },
            PostgresOptions {
                connect_retries: 21,
                ..Default::default()
            },
        ];
        for options in cases {
            let error = options.validate().expect_err("invalid options");
            assert!(
                error
                    .to_string()
                    .contains("invalid PostgreSQL configuration"),
                "{error}"
            );
        }
    }

    #[test]
    fn parses_and_displays_tls_modes() {
        assert_eq!(
            "disable".parse::<PostgresTlsMode>().expect("disable"),
            PostgresTlsMode::Disable
        );
        assert_eq!(
            " REQUIRE ".parse::<PostgresTlsMode>().expect("require"),
            PostgresTlsMode::Require
        );
        assert_eq!(
            "verify-full".parse::<PostgresTlsMode>().expect("verify"),
            PostgresTlsMode::VerifyFull
        );
        assert!("verify".parse::<PostgresTlsMode>().is_err());
        assert_eq!(PostgresTlsMode::VerifyFull.to_string(), "verify-full");
    }

    #[test]
    fn ca_certificate_requires_verify_full_and_readable_pem() {
        let missing = std::env::temp_dir().join(format!("dadl-missing-ca-{}.pem", Uuid::new_v4()));
        let options = PostgresOptions {
            tls: PostgresTlsMode::Disable,
            ca_cert_path: Some(missing.clone()),
            ..Default::default()
        };
        assert!(
            options
                .validate()
                .expect_err("ca with disable must fail")
                .to_string()
                .contains("only valid with TLS mode `verify-full`")
        );

        let options = PostgresOptions {
            tls: PostgresTlsMode::VerifyFull,
            ca_cert_path: Some(missing.clone()),
            ..Default::default()
        };
        assert!(
            options
                .validate()
                .expect_err("missing ca must fail")
                .to_string()
                .contains("cannot read database CA certificate")
        );

        let malformed =
            std::env::temp_dir().join(format!("dadl-malformed-ca-{}.pem", Uuid::new_v4()));
        fs::write(&malformed, b"not a certificate").expect("write malformed CA");
        let options = PostgresOptions {
            tls: PostgresTlsMode::VerifyFull,
            ca_cert_path: Some(malformed.clone()),
            ..Default::default()
        };
        let error = options.validate().expect_err("malformed ca must fail");
        assert!(
            error
                .to_string()
                .contains("invalid database CA certificate"),
            "{error}"
        );
        let _ = fs::remove_file(malformed);
        let _ = fs::remove_file(missing);
    }

    #[test]
    fn verify_full_without_ca_is_valid() {
        let options = PostgresOptions {
            tls: PostgresTlsMode::VerifyFull,
            ..Default::default()
        };
        options.validate().expect("system roots are valid");
    }
}
