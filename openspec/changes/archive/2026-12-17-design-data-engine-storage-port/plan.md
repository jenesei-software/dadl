# Plan

## Approach

Deliver the Data Engine storage-port design as normative specifications plus one
grounded design document. No Rust crates, Cargo dependencies, or runtime behavior
change in this change; follow-up implementation changes will realize the contract.

1. Write `docs/data-engine.md` as the single normative design reference, organized so
   every requirement in the four delta capability specs maps to a concrete section.
2. Structure the document around:
   - Data Engine boundary and provider neutrality;
   - logical storage port operations, capability descriptor, transactions, optimistic
     concurrency (`_version`), typed queries, and stable error taxonomy;
   - isolation model: one application per PostgreSQL schema plus `_dadl` platform
     schema in the shared database, with schema name recorded in `_dadl.applications`;
   - hybrid mapping of every MVP type/constraint, reserved platform columns `_id`,
     `_version`, `_extra`, foreign keys, enum `text + CHECK`, and strict JSONB policy;
   - `_dadl` tables (`applications`, `model_versions`, `schema_objects`,
     `schema_migrations`) and their responsibilities;
   - stable identifiers, the rename-preservation contract, and the explicit current-MVP
     limitation for name-derived ids;
   - schema planning: inspectable ordered plan, additive/backfill/destructive classes,
     destructive opt-in, history, activation only after successful apply;
   - computed-field policy: virtual by default, no filter/sort/pagination in v1, no
     implicit materialization;
   - follow-up changes and an adapter conformance checklist.
3. Add a spec-coverage table in the document mapping each capability and requirement to
   the section that defines it, so verification can check completeness by inspection.
4. Link the new design document from `README.md` under Documentation.

## Affected files and modules

- `docs/data-engine.md`: new normative design document for port, mapping, system
  schema, migrations, stable ids, JSONB, computed policy, and isolation.
- `README.md`: add `docs/data-engine.md` to the Documentation list.
- Planning artifacts under `openspec/changes/design-data-engine-storage-port/`.

## Documentation impact

- `docs/data-engine.md` (new): normative Data Engine storage-port design covering all
  four capabilities and their scenarios.
- `README.md`: link the new design document under Documentation.
- No changes to `AGENTS.md`, `.agents/rules/`, or `docs/language.md` are required by
  this change.

## Decisions and alternatives

- **Design-only change, no storage code yet** -> keeps the review focused on contracts
  and avoids choosing async runtime/driver traits before the PostgreSQL adapter needs
  them. Alternative: prototype `dadl-data` traits now, rejected because concrete Rust
  async/trait shapes belong to the adapter implementation change.
- **Enum as `text` + `CHECK`** -> simpler schema evolution than PostgreSQL enum types
  and provider-neutral. Alternative: PG enum, deferred as an optimization.
- **One application per schema + `_dadl` platform schema** -> isolates application
  tables while keeping model versions, schema state, and migration history in one
  database. Alternative: one database per app, deferred because it complicates
  metadata and connection routing.
- **Reserved platform columns prefixed with `_`** -> DADL names cannot start with `_`,
  so `_id`, `_version`, and `_extra` never collide with user fields.
- **Optimistic concurrency via `_version`** -> provider-neutral conflict detection
  without relying on database locks or SQL-specific row versions.
- **JSONB only in `_extra`** -> prevents JSONB from bypassing typed columns and
  constraints; promotion is an explicit migration.
- **Name-derived MVP ids are not rename-stable** -> design records the rename contract
  and marks name-only changes destructive; explicit stable IDs require a follow-up
  language change before rename preservation can be automatic.
- **Computed fields virtual and unfilterable in v1** -> avoids incorrect pagination
  and hidden caching; materialization is explicitly deferred.

## Compatibility, risks, and rollback

- **Risk: design document drifts from capability specs** -> include a spec-coverage
  table and verify every requirement/scenario has a matching section during
  verification.
- **Risk: future adapter leaks SQL/provider types** -> the port contract explicitly
  forbids provider-specific types in logical DTOs and requires explicit capabilities.
- **Risk: rename causes data loss** -> destructive classification and explicit opt-in
  block silent data loss; stable-ID follow-up is tracked in `clarify.md`.
- **Risk: JSONB becomes a schema-less escape hatch** -> reserved `_extra` only,
  non-queryable as typed fields, promotion requires explicit migration.
- **Rollback:** documentation and specification changes only; revert the change
  commit(s) with no runtime or dependency impact.

## Open assumptions

- References `clarify.md`: async runtime/driver shape is deferred to the PostgreSQL
  adapter implementation change; explicit rename-stable IDs are a prerequisite
  follow-up for automatic renames; computed evaluation belongs to Expression/Dependency
  changes.

## Verification

- Review `docs/data-engine.md` against every acceptance criterion in `proposal.md` and
  every requirement/scenario in the four delta specs; confirm the document's
  spec-coverage table is complete.
- Check `README.md` links to an existing `docs/data-engine.md` file.
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
