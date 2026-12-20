## Why

D-04: verify-full TLS behavior is only unit-tested against options/validation and
non-downgrade against a non-TLS server. A reproducible TLS-enabled PostgreSQL test
environment is needed to prove real `verify-full` handshakes with a CA certificate.

## What Changes

- Add `compose.tls.yaml` PostgreSQL 16 service with `ssl=on` on port 55433 using a
  named certificate volume and named data volume.
- Add `scripts/postgres-tls.sh` (`up|down`) generating a local CA + localhost server
  cert via openssl, installing certs with postgres ownership into the volume, and
  starting/stopping the TLS service; prints `DADL_TEST_TLS_DATABASE_URL`/
  `DADL_TEST_TLS_CA_CERT`.
- Add env-gated integration test `verify_full_tls_connects_with_ca_and_rejects_untrusted`:
  verify-full with CA succeeds (encrypted verified connection + schema state), require
  succeeds, verify-full without CA fails instead of downgrading.
- Docs/roadmap/ignore updates.

## Capabilities

- `dadl-data-postgres-adapter` (added): real TLS verify-full integration test
  environment.

## Assumptions

- Local/CI environment has Docker and openssl available in bash (Git Bash/Ubuntu CI);
  generated `.postgres-tls-certs/` is ignored.
- Server certificate CN/SAN includes localhost and 127.0.0.1; URL host is localhost and
  CA is passed explicitly via `PostgresOptions.ca_cert_path`.
- Test skips when env variables are unset so default workspace tests remain DB-agnostic.
