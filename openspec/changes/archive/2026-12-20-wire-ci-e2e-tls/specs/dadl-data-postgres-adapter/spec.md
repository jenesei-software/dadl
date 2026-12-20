## ADDED Requirements

### Requirement: CI TLS verify-full coverage

Repository CI MUST run the PostgreSQL TLS harness (`scripts/postgres-tls.sh up`) and
the env-gated `verify_full_tls_connects_with_ca_and_rejects_untrusted` test with
`DADL_TEST_TLS_DATABASE_URL`/`DADL_TEST_TLS_CA_CERT`, tearing down compose resources
even on failure.

#### Scenario: CI executes TLS test env

- **WHEN** the rust CI job runs on GitHub Actions
- **THEN** it starts the TLS PostgreSQL service, executes the verify-full/require/untrusted test successfully, and runs TLS compose teardown
