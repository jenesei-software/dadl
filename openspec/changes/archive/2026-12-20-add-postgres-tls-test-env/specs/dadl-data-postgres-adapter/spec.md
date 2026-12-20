## ADDED Requirements

### Requirement: TLS verify-full integration test environment

The repository SHALL provide a reproducible TLS-enabled PostgreSQL environment
(`compose.tls.yaml` + openssl cert script) and an env-gated integration test using
`DADL_TEST_TLS_DATABASE_URL`/`DADL_TEST_TLS_CA_CERT`. With trusted CA, `verify-full`
MUST connect and perform storage operations over verified TLS; `require` MUST connect
encrypted; `verify-full` without a trusted CA MUST fail with `AdapterFailure` instead of
falling back to plaintext.

#### Scenario: Verify-full succeeds with trusted CA

- **WHEN** the TLS PostgreSQL service is started and the integration test connects with `PostgresTlsMode::VerifyFull` plus the generated CA path
- **THEN** connection/schema state succeeds over verified TLS (and `require` also succeeds)

#### Scenario: Verify-full rejects untrusted server

- **WHEN** the same TLS server is connected with `VerifyFull` but no CA certificate
- **THEN** connection fails with `AdapterFailure` and no plaintext fallback occurs; test skips without TLS env
