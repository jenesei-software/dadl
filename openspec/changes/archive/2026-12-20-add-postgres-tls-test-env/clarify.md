# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Compose** -> decision: `.gitignore /.postgres-tls-certs/`; `compose.tls.yaml` service `postgres-tls` image postgres:16-alpine, env postgres/postgres/dadl_test, ports `55433:5432`, healthcheck pg_isready, command `["postgres","-c","ssl=on","-c","ssl_cert_file=/certs/server.crt","-c","ssl_key_file=/certs/server.key","-c","ssl_ca_file=/certs/ca.crt"]`, named volumes `dadl-postgres-tls-data:/var/lib/postgresql/data` and `dadl-postgres-tls-certs:/certs:ro`; volume names explicit.
- **Script** -> decision: `scripts/postgres-tls.sh` bash; `set -euo pipefail`; root dir; certs in `.postgres-tls-certs`; openssl generate CA (CN=DADL Test CA), server key/csr (CN=localhost) with extfile subjectAltName=DNS:localhost,IP:127.0.0.1 + extendedKeyUsage=serverAuth; install into volume using `docker run --rm --user root --entrypoint sh -v .postgres-tls-certs:/src:ro -v dadl-postgres-tls-certs:/certs postgres:16-alpine -c "cp ...; chown postgres:postgres /certs/*; chmod 600 /certs/server.key; chmod 644 ..."`; `docker compose -f compose.tls.yaml up -d --wait`; print env lines; `down` runs `docker compose -f compose.tls.yaml down -v`. Use absolute cert path for CA env printed.
- **Test** -> decision: add to postgres_pool_tls.rs: read DADL_TEST_TLS_DATABASE_URL and DADL_TEST_TLS_CA_CERT (skip if either unset/empty); app_id unique; options connect_timeout 5 retries 0; VerifyFull + ca path connect succeeds and schema_state works; Require connects; VerifyFull without ca_cert returns AdapterFailure. Maybe also verify server ssl on via URL? enough.
- **Docs/roadmap** -> decision: docs/data-engine.md PostgreSQL pool/TLS section add TLS test env commands/env vars; docs/roadmap D-04 done.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| CI TLS service job | Automated CI run of TLS test | Local/repro script+env-gated test; optional CI wiring can run script | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
