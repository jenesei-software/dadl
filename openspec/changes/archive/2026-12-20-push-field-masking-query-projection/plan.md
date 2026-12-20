# Plan

## Approach

1. Add Query projection + memory/PostgreSQL projection implementations/validation and
   conformance tests.
2. Compute runtime projection for list/query and add runtime projection assertion test;
   update docs/roadmap.

## Affected files

- `crates/dadl-data/src/{query.rs,memory.rs}`
- `crates/dadl-data-postgres/src/{sql.rs,storage.rs}`
- `crates/dadl-data/tests/port_conformance.rs`
- `crates/dadl-data-postgres/tests/postgres_conformance.rs`
- `crates/dadl-runtime/src/api.rs`, `crates/dadl-runtime/tests/record_field_permissions.rs`
- `docs/{data-engine.md,runtime.md,roadmap.md}`

## Documentation impact

- `docs/data-engine.md`: query projection contract/list-query field-masking SELECT
  pushdown in memory/PostgreSQL.
- `docs/runtime.md`: list/query field projection pushdown + computed dependency roots.
- `docs/roadmap.md`: D-03 complete.

## Decisions and alternatives

- Explicit Query projection keeps storage provider-neutral and lets PostgreSQL choose
  a narrower SELECT list; runtime includes computed dependency roots to preserve
  computed evaluation while masking output.
- Default None preserves existing adapter behavior and tests.

## Compatibility, risks, rollback

- Additive Query field/builder; behavior without projection unchanged. Risk: row
  decoder column order must match projected select list; shared helper ensures order.
- Rollback: remove field/builder, adapter projection branches, runtime helper, tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- frontend tests/build/parity, OpenSpec/SDD checks
