# Plan

## Approach

1. Add planner adoption matching and new additive change kinds; update JSON/memory
   handling and tests.
2. Add PostgreSQL adoption metadata transfer + reference index renaming and tests.
3. Update docs/data-engine.md and docs/roadmap.md D-06; run full checks.

## Affected files

- `crates/dadl-data/src/{schema.rs,schema_planner.rs,memory.rs}`
- `crates/dadl-data/tests/schema_planner.rs`
- `crates/dadl-data-postgres/src/{ddl.rs,storage.rs}`
- `crates/dadl-data-postgres/tests/postgres_conformance.rs`
- `docs/{data-engine.md,roadmap.md}`

## Documentation impact

- `docs/data-engine.md`: name-derived schema adoption and reference index rename behavior.
- `docs/roadmap.md`: D-06 remaining gaps complete.

## Decisions and alternatives

- Adoption is modeled as explicit additive plan changes rather than heuristic
  rename/drop so it is inspectable/previewable and preserves metadata created_version.
- Index renaming keys off deterministic reference index names and existence checks to
  stay idempotent across combined entity+field renames.

## Compatibility, risks, rollback

- Name-only id changes without explicit target id remain destructive drop/add;
  adoption only triggers same physical name + derived current id + explicit target id.
- Risk: index name collision/blob length handled by existing constraint_name hash;
  metadata update is transactional with DDL.
- Rollback: remove change kinds/matching/metadata/index rename/test/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- frontend tests/build/parity, OpenSpec/SDD checks
