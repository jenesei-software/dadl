# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-data/src/{query.rs,memory.rs}, crates/dadl-data-postgres/src/{sql.rs,storage.rs}, crates/dadl-data/tests/port_conformance.rs, crates/dadl-data-postgres/tests/postgres_conformance.rs, crates/dadl-runtime/src/api.rs, crates/dadl-runtime/tests/record_field_permissions.rs, docs/{data-engine.md,runtime.md,roadmap.md}

Planning fingerprint: `sha256:52c1de2125c63574adb3832fb194a11325a1d86edd7a56173259d1a87e3c4930`

Implementation fingerprint: `sha256:a912ea3ea7df20adb265039a138502b845b9ca5f279d244a494b7594e4450732`

## Acceptance criteria

- [x] Query projection contract/builder + memory/PostgreSQL implementations with unknown/computed validation - evidence: `memory_query_projection_returns_only_stored_fields` and `postgres_query_projection_selects_only_requested_columns` pass; projected results contain only requested stored fields plus id/version/extra; full query still returns all fields; projection of unknown/computed field returns InvalidQuery.
- [x] Runtime list/query computes projection from allowed read fields + computed external input roots and passes it to storage while response masking remains - evidence: `record_conditions_and_field_masking_apply` records projections from SharedStorage; member list/typed query projection equals `["owner","title"]` (excludes hidden status/secret; includes owner dependency for owner_label), responses omit hidden stored/computed fields and allowed computed owner_label evaluates correctly.
- [x] Docs updated (`docs/data-engine.md`, `docs/runtime.md`, `docs/roadmap.md`) - evidence: projection pushdown and D-03 completion documented with single-read scope note.

## OpenSpec scenarios

### dadl-query-pushdown

- [x] Query stored-field projection pushdown / Memory and PostgreSQL return only projected fields - evidence: memory and PostgreSQL projection tests passing; PostgreSQL SQL SELECT list built via `select_columns_projected` and decoded with projected row decoder.

### dadl-record-field-permissions

- [x] Runtime list/query field projection / List/query pushes field projection and preserves computed output - evidence: runtime SharedStorage projection assertions and existing computed/masking assertions passed.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/web-runtime test` / `build`: 13 passed / passed
- `pnpm --dir apps/studio test` / `build`: 6 passed / passed
- `pnpm --dir apps/website test` / `build`: 20 passed / passed; `pnpm website:parity`: 3 passed
- `node scripts/check-change-size.mjs`, OpenSpec strict validate/archive, `sdd-state check`: passed

## Specification deviations

- Projection pushdown applies to list/query SELECTs; single-record reads/creates/updates keep full-record storage fetch plus response masking (policy/workflow evaluation needs stored fields on those paths).

## Residual gaps

- Single-record `GET` SELECT projection remains optional future work.
