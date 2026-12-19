# Plan

## Approach

1. **StoragePort** (`crates/dadl-data/src/port.rs`):
   - add default `open_session(&self) -> Option<Box<dyn StoragePort>>`.
2. **PostgresStorage** (`crates/dadl-data-postgres/src/storage.rs`):
   - implement `open_session` cloning pool/options/app/schema/model with no transaction.
3. **Runtime** (`crates/dadl-runtime/src/runtime.rs`, `src/api.rs`):
   - add `StorageLease` and `Runtime::storage_lease`;
   - switch all request handlers and schema_state to lease; keep transaction semantics.
4. **Tests/docs**:
   - runtime test (fake session adapter) asserting two concurrent leases are Session and
     fallback exclusive behavior; existing tests for InMemory/Postgres;
   - update docs/runtime.md, docs/data-engine.md, docs/roadmap.md.

## Affected files

- `crates/dadl-data/src/port.rs`
- `crates/dadl-data-postgres/src/storage.rs`
- `crates/dadl-runtime/src/runtime.rs`, `crates/dadl-runtime/src/api.rs`
- `crates/dadl-runtime/tests/runtime_api.rs` (or unit tests in runtime.rs)
- `docs/runtime.md`, `docs/data-engine.md`, `docs/roadmap.md`

## Documentation impact

- `docs/runtime.md`: per-request storage sessions remove global serialization for
  pooled adapters; InMemory remains serialized.
- `docs/data-engine.md`: `StoragePort::open_session` optional session hook.
- `docs/roadmap.md`: mark D-01 done.

## Decisions and alternatives

- Keep existing trait methods `&mut self` and add optional session factory instead of
  rewriting all adapters/tests to interior mutability; Postgres gets concurrency, InMemory
  stays safe/simple.
- Lease locks base only to clone/open session; avoids holding lock during request.
- Alternative full `&self` trait redesign rejected as larger compatibility risk.

## Compatibility, risks, rollback

- Default trait method keeps all existing `StoragePort` implementations compiling.
- Postgres sessions clone metadata; schema changes only occur on base at startup.
- Risk: concurrent PostgreSQL transactions now truly concurrent (expected); tests must
  not assume global serialization for Postgres.
- Rollback: remove open_session/Lease changes; behavior returns to global mutex.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `pnpm --dir apps/website test` and build
- OpenSpec/SDD checks
