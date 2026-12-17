# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-data/**, crates/dadl-data-postgres/**, docs/data-engine.md

Planning fingerprint: `sha256:e9edd03f03a97687b4d92d00b0ae25edcc249bab03d6c4124bb028a995e43ea7`

Implementation fingerprint: `sha256:bdc6df168de1ab292e7441c6c072ed185b81c8cf8cbcb9664c683043875cce80`

## Acceptance criteria

- [x] `SchemaPlanner::plan` returns initial plan for `None` and empty plan for identical models - evidence: planner test `initial_and_identical_plans` asserts initial changes equal `SchemaPlan::initial`, from_version `None`/`Some(1)`, and identical models yield empty changes.
- [x] Entities/fields matched by stable id; stable-id renames emit rename changes; name-only id changes emit drop + create - evidence: tests `stable_id_rename_vs_name_only_entity_change` (`RenameEntity` for `issue -> work_item`, `DropEntity legacy` + `CreateEntity modern`) and `stable_id_field_rename_vs_name_only_change` (`RenameField title->summary`, `DropField status` + `AddField state`).
- [x] Added optional/defaulted fields additive, required without default backfill, removed destructive - evidence: test `field_add_and_drop_classification` asserts `AddField extra` Additive, `AddField owner` Backfill, `DropField priority` Destructive.
- [x] Type and metadata classification matrix correct - evidence: test `field_change_classification` asserts `AlterField(Type)` `integer->decimal` Backfill, `string->integer` Destructive; Required relax/Default Additive; Required tighten/Unique/Target/Values Backfill.
- [x] Planner output deterministic (order + hash) - evidence: test `deterministic_plan_order_and_hash` compares repeated plans identical changes and 64-char `plan_hash`, with destructive/drop ordering after additive changes.
- [x] Memory and PostgreSQL adapters apply planner-generated rename/additive alteration plans and preserve data; destructive AlterField only with opt-in; backfill rejected - evidence: memory tests `memory_adapter_applies_planned_rename_and_additive_alter` and `memory_destructive_type_alter_requires_opt_in_and_backfill_rejected`; PostgreSQL test `postgres_schema_planner_conformance` (rename entity/field, additive default/required/AddField, destructive String->Integer opt-in) passed; existing `backfill_plan_unsupported` tests pass.
- [x] PostgreSQL `_dadl.schema_objects` keeps same logical id while updating physical names after rename; model version/history intact - evidence: `postgres_schema_planner_conformance` queries `_dadl.schema_objects` and asserts `entity:issue-core -> work_item` and `field:issue_title -> summary`, checks old table removed/new columns exist, rows preserved, and `schema_state` active version 2 then 3.
- [x] Tests cover planner classification and adapter execution; existing tests remain green - evidence: `cargo test --workspace` with PostgreSQL env passed 75 tests (analyzer 16, CLI 10, data unit 2, data port 17, data planner 8, postgres unit 10, postgres conformance 2, model 2, parser 8); `cargo test -p dadl-data` and `cargo test -p dadl-data-postgres` passed.
- [x] `docs/data-engine.md` reflects implemented planner, type matrix, and remaining follow-ups - evidence: §7.1 documents `SchemaPlanner::plan`, stable-id rename/drop-create, ordering, type conversion matrix, metadata classification, and backfill rejection; §9.3 updated status with planner implemented and backfill/pooling/TLS remaining.
- [x] SDD checks and workspace fmt/clippy/tests pass - evidence: commands in Checks section all exit 0.

## OpenSpec scenarios

### dadl-schema-planner

- [x] Planner API and stable-id matching / Initial and identical plans - evidence: test `initial_and_identical_plans` verifies initial additive creates and empty identical plan with versions/hash.
- [x] Entity planning and rename classification / Entity create and drop - evidence: test `stable_id_rename_vs_name_only_entity_change` asserts additive `CreateEntity modern` and destructive `DropEntity legacy`.
- [x] Entity planning and rename classification / Stable-id rename versus name-only change - evidence: same test asserts `RenameEntity issue -> work_item` and drop/create for legacy/modern.
- [x] Field planning and rename classification / Field add and drop classification - evidence: test `field_add_and_drop_classification` asserts additive/backfill AddField and destructive DropField.
- [x] Field planning and rename classification / Stable-id field rename versus name-only change - evidence: test `stable_id_field_rename_vs_name_only_change` asserts `RenameField title->summary` and `DropField status` + `AddField state`.
- [x] Field change classification / Type change classification - evidence: test `field_change_classification` asserts safe `integer->decimal` Backfill and incompatible `string->integer` Destructive.
- [x] Field change classification / Additive metadata changes - evidence: same test asserts Required true->false Additive and Default change Additive.
- [x] Field change classification / Backfill metadata changes - evidence: same test asserts Required false->true, Unique, Target, Values changes Backfill.
- [x] Deterministic ordering / Deterministic plan output - evidence: test `deterministic_plan_order_and_hash` compares repeated plans for identical changes/hash.

### dadl-schema-planner-apply

- [x] Rename execution preserves data / Memory adapter rename preserves records - evidence: test `memory_adapter_applies_planned_rename_and_additive_alter` renames issue->work_item and title->summary; query returns record with summary `First`; old entity query returns `InvalidQuery`.
- [x] Rename execution preserves data / PostgreSQL adapter rename preserves data and mapping - evidence: `postgres_schema_planner_conformance` checks old table absent, new columns/rows preserved, `_dadl.schema_objects` stable ids mapped to new names.
- [x] Additive AlterField execution / Memory adapter additive AlterField - evidence: memory test verifies existing code `X` unchanged, new inserts get default `Y` and `extra` default `n`, required relaxation stored.
- [x] Additive AlterField execution / PostgreSQL adapter additive AlterField - evidence: PostgreSQL planner test verifies existing row code `X` unchanged, new insert defaults code `Y` and extra `n`, and DDL columns updated.
- [x] Destructive AlterField type replacement / Destructive type alteration requires opt-in - evidence: memory test applies destructive priority Integer->String without opt-in -> `MigrationRequired` active v1, with opt-in -> active v2 and value `Null`; PostgreSQL test same for `extra` String->Integer, raw type becomes `bigint`, active v3.
- [x] Destructive AlterField type replacement / Backfill plan remains unsupported - evidence: memory planner test backfill plan returns `UnsupportedCapability`; existing PostgreSQL `backfill_plan_unsupported` test returns `UnsupportedCapability` and records failed migration.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 75 tests
- `cargo test -p dadl-data` / `cargo test -p dadl-data-postgres`: passed (planner, memory, PostgreSQL tests included)
- `node scripts/check-change-size.mjs`: passed (`1 change(s) within the budget (4 capabilities, 24 scenarios)`)
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None.

## Residual gaps

- None for this change. Backfill transformation execution, PostgreSQL connection pooling/reconnect/TLS, computed fields, and permissions remain follow-ups per `docs/data-engine.md` §9 and `clarify.md`.
