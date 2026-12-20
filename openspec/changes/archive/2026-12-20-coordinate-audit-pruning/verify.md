# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-data/src/port.rs, crates/dadl-data-postgres/src/storage.rs, crates/dadl-data-postgres/tests/postgres_conformance.rs, crates/dadl-runtime/src/runtime.rs, crates/dadl-runtime/tests/postgres_runtime.rs, docs/{runtime.md,data-engine.md,roadmap.md}

Planning fingerprint: `sha256:abba89ae8fb7eae56ebb7dadaef969c71ac4f58c3def946f8fd4a77658e7f9e2`

Implementation fingerprint: `sha256:abb3529689e410156506ad66930bd0aa9967196bc6da3c03693112f179c12b4a`

## Acceptance criteria

- [x] `StoragePort::try_acquire_maintenance_lock` default `Ok(true)` and PostgreSQL advisory transaction lock implementation - evidence: `postgres_maintenance_lock_is_exclusive_until_transaction_ends` passed: first session acquires, second concurrent same-lock returns false, different app/lock acquired independently, rollback releases for second/next session.
- [x] Runtime startup/periodic pruning coordinates via helper checking `workflow-audit-prune` lock and rolls back/skips when held - evidence: `runtime_audit_retention_skips_when_maintenance_lock_is_held` passed: blocker holds lock, runtime starts and keeps history total 1; after blocker rollback, next runtime prunes to total 0; existing InMemory startup/periodic retention tests still pass.
- [x] Docs updates (`docs/runtime.md`, `docs/data-engine.md`, `docs/roadmap.md`) - evidence: audit retention/multi-replica coordination and adapter checklist/roadmap updates recorded.

## OpenSpec scenarios

### dadl-data-port-api

- [x] Optional maintenance lock operation / Maintenance lock default and shared behavior - evidence: default method returns Ok(true) for InMemory/custom; Postgres first true/second false/different lock true test passed.

### dadl-data-postgres-adapter

- [x] PostgreSQL transaction advisory maintenance locks / Postgres maintenance lock exclusivity - evidence: conformance test verifies exclusivity, distinct lock/app independence, and rollback release.

### dadl-workflow-audit

- [x] Coordinated multi-replica audit pruning / Runtime skips pruning when another replica holds the lock - evidence: Postgres runtime test shows skipped prune preserves audit row while lock held and next runtime prunes after release; existing startup/periodic tests pass.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/studio test` / `build`: 6 passed / passed
- `pnpm --dir apps/web-runtime test` / `build`: 10 passed / passed
- `pnpm --dir apps/website test` / `build`: 20 passed / passed; `pnpm website:parity`: 3 passed
- `node scripts/check-change-size.mjs`, OpenSpec strict validate/archive, `sdd-state check`: passed

## Specification deviations

None.

## Residual gaps

- Advisory lock hashing uses PostgreSQL `hashtext` int4 keys; theoretical hash collision between unrelated maintenance lock names is negligible and scoped to this coordination path.
