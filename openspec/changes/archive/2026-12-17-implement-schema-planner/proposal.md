## Goal

Implement an automatic schema planner that diffs an active DADL Application Model
against a target model using stable logical identifiers and produces an ordered,
classified `SchemaPlan`. Extend the logical schema-change DTOs and both storage
adapters (in-memory and PostgreSQL) so planner-generated additive/destructive plans,
including stable-id renames and additive field alterations, execute end to end.

## Context

The Data Engine port (`dadl-data`), in-memory adapter, PostgreSQL adapter, and
rename-stable identifiers (`id` on entities/fields) are implemented and archived.
Adapters can apply a supplied `SchemaPlan` with four change kinds (`CreateEntity`,
`AddField`, `DropField`, `DropEntity`), but there is no automatic planner that compares
current and target `ApplicationModel`s, matches objects by stable id, classifies changes,
or emits renames/alterations.

`docs/data-engine.md` §6/§7 defines the planner policy: match by stable id, preserve
data on stable-id renames, treat name-only id changes as destructive drop/add, classify
changes as additive/backfill/destructive, reject backfill execution until explicit
transformations exist, and require opt-in for destructive changes.

## In scope / out of scope

### In scope

- `SchemaPlanner::plan(current: Option<&ApplicationModel>, target: &ApplicationModel) -> SchemaPlan`
  in `dadl-data` (re-exported public API).
- Stable-id-based matching of entities and fields; entity/field renames preserving
  stable id produce `RenameEntity`/`RenameField` additive changes.
- Create/drop entity and add/drop field planning; adding a required field without
  default is `Backfill`, adding optional/defaulted field is `Additive`.
- Field metadata/type diffing via `FieldChange` and `AlterField`:
  - safe type conversions (`string/email/text/enum` family, `integer -> decimal`,
    `date -> datetime`) are `Backfill`;
  - incompatible/lossy type changes are `Destructive`;
  - relaxing `required: true -> false` and changing `default` are `Additive`;
  - tightening `required`, `unique` changes, enum `values` changes, and reference
    `target` changes are `Backfill`.
- Deterministic plan ordering and plan hash (from current/target versions via existing
  `SchemaPlan`).
- Extend `SchemaChangeKind` with `RenameEntity`, `RenameField`,
  `AlterField { entity, field, change: FieldChange }`.
- Both `InMemoryStorage` and `PostgresStorage` execute planner-generated:
  - `RenameEntity`/`RenameField` preserving data and updating `_dadl.schema_objects`
    mapping via stable ids;
  - additive `AlterField` (`default` set/clear, `required true -> false`);
  - destructive `AlterField` type replacement under explicit `allow_destructive`
    (drop/re-add column semantics);
  - backfill changes still return `UnsupportedCapability`.
- Tests: planner unit tests for all classification cases, memory adapter execution
  tests, PostgreSQL planner/rename conformance test, existing workspace tests.
- Documentation updates in `docs/data-engine.md` §7/§9.

### Out of scope

- Backfill transformation executor (plans with Backfill changes remain rejected with
  `UnsupportedCapability`).
- Safe type conversion execution (`integer -> decimal` etc. backfill DDL/cast) — planner
  classifies it, execution deferred to backfill work.
- Planner CLI command, HTTP API, or UI.
- Connection pooling/reconnect/TLS.
- Computed fields, permissions, workflows, UI Runtime.
- Migrating existing name-derived schema state to explicit ids automatically.

## Acceptance criteria

- [ ] `SchemaPlanner::plan` returns initial plan when current is `None`, and empty
      change plan when models are identical (same version/hash behavior via `SchemaPlan`).
- [ ] Entities/fields are matched by stable id; stable-id renames emit
      `RenameEntity`/`RenameField` additive changes; name-only id changes emit
      destructive drop + additive create.
- [ ] Added optional/defaulted fields are `Additive`; added required fields without
      default are `Backfill`; removed fields/entities are `Destructive`.
- [ ] Safe type changes emit `AlterField(Type)` `Backfill`; incompatible type changes
      emit `AlterField(Type)` `Destructive`; metadata changes classify per matrix
      (required relax/default change Additive; required tighten/unique/values/target
      Backfill).
- [ ] Planner output is deterministic (stable change order and plan hash).
- [ ] `InMemoryStorage` and `PostgresStorage` apply planner-generated rename and
      additive AlterField plans preserving records; destructive AlterField applies
      only with `allow_destructive`; backfill plans still return `UnsupportedCapability`.
- [ ] PostgreSQL `_dadl.schema_objects` keeps the same logical id while updating
      physical table/column names after rename and preserves model version/history.
- [ ] Tests cover planner classification and adapter execution (memory + real
      PostgreSQL); all existing tests remain green.
- [ ] `docs/data-engine.md` reflects implemented planner, type matrix, and remaining
      backfill/planner follow-ups.
- [ ] SDD checks and workspace fmt/clippy/tests pass.

## Capabilities

### New Capabilities

- `dadl-schema-planner`: Pure schema diff/planning behavior using stable ids, change
  classification matrix, ordering, and deterministic plan output.
- `dadl-schema-planner-apply`: Adapter execution of planner-generated rename,
  additive alteration, and destructive alteration changes in memory and PostgreSQL.

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- Backfill execution remains unsupported in adapters (as in current capability
  descriptors); planner still emits classified Backfill plans for review.
- The planner works on already-normalized `ApplicationModel`s; it does not parse YAML.
- Destructive `AlterField(Type)` replaces the column (data loss explicit via
  `allow_destructive`), consistent with destructive opt-in semantics.
- PostgreSQL adapter and local Docker PostgreSQL (`localhost:55432`) remain available
  for integration verification.
