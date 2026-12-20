# Plan

## Approach

1. Add StoragePort maintenance lock + Postgres advisory implementation and conformance
   test.
2. Refactor runtime startup/periodic audit pruning to coordinate through the lock and
   update docs/roadmap.

## Affected files

- `crates/dadl-data/src/port.rs`
- `crates/dadl-data-postgres/src/storage.rs`
- `crates/dadl-data-postgres/tests/postgres_conformance.rs`
- `crates/dadl-runtime/src/runtime.rs`
- `docs/{runtime.md,roadmap.md}`, `docs/data-engine.md` (audit retention notes if present)

## Documentation impact

- `docs/runtime.md`: coordinated/transaction-locked multi-replica audit pruning.
- `docs/roadmap.md`: R-03 multi-replica coordination complete.
- `docs/data-engine.md`: adapter maintenance lock note if applicable.

## Decisions and alternatives

- PostgreSQL transaction advisory lock keyed by hashed app id + lock name avoids
  blocking and auto-releases on rollback/commit.
- Default `Ok(true)` keeps InMemory/custom adapters and single-process behavior
  unchanged; skipped sweeps retry on next periodic interval.

## Compatibility, risks, rollback

- Additive optional trait method with default; no schema changes. Risk: hash collision
  of advisory keys is low; lock only coordinates audit pruning.
- Rollback: remove method/override/helper/test/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- frontend tests/build/parity, OpenSpec/SDD checks
