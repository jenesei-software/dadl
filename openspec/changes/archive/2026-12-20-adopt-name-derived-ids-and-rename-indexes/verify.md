# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-data/src/{schema.rs,schema_planner.rs,memory.rs}, crates/dadl-data/tests/schema_planner.rs, crates/dadl-data-postgres/src/{ddl.rs,storage.rs}, crates/dadl-data-postgres/tests/postgres_conformance.rs, docs/{data-engine.md,roadmap.md}

Planning fingerprint: `sha256:126dd3b2976ac35f39cf3ca533a3b617e8d3f25767e7f390848f293b07f3b13d`

Implementation fingerprint: `sha256:602d4cdb4e3c9542471a17beb7e6ead2954fe9939451cde4718811afb170a98f`

## Acceptance criteria

- [x] Planner matches name-derived current ids to same-name target explicit ids and emits additive `AdoptEntityId`/`AdoptFieldId` changes instead of drops/creates; memory preserves records - evidence: `name_derived_ids_are_adopted_without_drop_create` passes (all additive, adopt changes in JSON, no drop/create, record fields preserved after apply).
- [x] PostgreSQL adoption preserves data and transfers `_dadl.schema_objects` logical ids to explicit ids without old dropped rows - evidence: `postgres_adopts_name_derived_ids_without_dropping_data` passes (record data preserved, active logical ids `entity:note-core`,`field:body-core`,`field:title-core`, old ids count 0).
- [x] PostgreSQL reference indexes rename deterministically on stable-id entity/field renames (combined entity+field) - evidence: `postgres_reference_indexes_rename_with_stable_ids` passes (account/role_ref data preserved, `idx_account_role_ref` present, `idx_user_role` absent; existing rename conformance still passes).
- [x] Docs updated (`docs/data-engine.md`, `docs/roadmap.md`) - evidence: adoption and index rename behavior documented; D-06 complete.

## OpenSpec scenarios

### dadl-schema-planner

- [x] Name-derived id adoption planning / Adopt name-derived entity and field ids - evidence: planner/memory test passing with additive adoption changes and preserved records.

### dadl-data-postgres-adapter

- [x] PostgreSQL adoption metadata and index renames / Adopt ids and rename reference indexes on PostgreSQL - evidence: PostgreSQL adoption and index rename conformance tests passing; schema_objects old rows removed/transferred and data queryable.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/web-runtime test` / `build`: 13 passed / passed
- `pnpm --dir apps/studio test` / `build`: 6 passed / passed
- `pnpm --dir apps/website test` / `build`: 20 passed / passed; `pnpm website:parity`: 3 passed
- `node scripts/check-change-size.mjs`, OpenSpec strict validate/archive, `sdd-state check`: passed

## Specification deviations

- Reference indexes are renamed, while other constraint names (unique/check/FK) stay based on original physical names but remain valid; adoption requires identical physical names.

## Residual gaps

None required for D-06 remaining scope.
