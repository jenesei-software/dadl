# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-data/src/{capabilities,port,lib}.rs, crates/dadl-data-postgres/src/storage.rs, crates/dadl-runtime/src/{metrics,api}.rs, crates/dadl-runtime/tests/security_api.rs, docs/{runtime,roadmap}.md

Planning fingerprint: `sha256:dfabdf6fed3bdf28b82c2514f601a3b83842d8249c46353643fd236c5372180d`

Implementation fingerprint: `sha256:7a5b17e1d2e4f54b86f617444e4b922108ca6b2e01609b41eac6e6f48665c49b`

## Acceptance criteria

- [x] PoolStats + StoragePort::pool_stats default None; Postgres adapter returns deadpool pool status fields - evidence: port/lib/postgres changes compile; all adapter conformance tests pass.
- [x] Metrics render includes existing lines plus labeled entity operation ok/error counters for create/read/update/delete/list/query and pool available/in_use/max/waiting gauges (zeros when no pool) - evidence: metrics test asserts labeled counters and zero pool gauges.
- [x] CRUD/list/query handlers instrument outcomes; metrics handler reads pool stats via storage lease - evidence: metrics test creates/reads/lists/queries/updates/deletes note + missing read error and scrapes counters (create/update/delete/list/query ok=1; read ok=1/error=1; requests=9/errors=2).
- [x] Docs/roadmap updated - evidence: docs/runtime.md metrics section lists new series; docs/roadmap.md R-05 complete.

## OpenSpec scenarios

### dadl-runtime-security

- [x] Query, entity, and pool metrics / CRUD and pool metrics are reported - evidence: `metrics_endpoint_reports_request_counters` passed.

### dadl-data-port-api

- [x] Optional adapter pool statistics / Pool stats exposed without breaking adapters - evidence: default trait method compiles existing adapters/wrappers; Postgres override added; workspace tests pass.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- Frontend tests/build passed in prior change baseline and unchanged here
- OpenSpec strict validate/archive, `check-change-size`, `sdd-state check`: passed

## Specification deviations

- Entity operation counters count storage-operation outcomes globally (no entity/table label) to keep Prometheus cardinality bounded; auth/validation HTTP failures remain in HTTP error counters.

## Residual gaps

- Per-rule policy counters remain optional future refinement.
