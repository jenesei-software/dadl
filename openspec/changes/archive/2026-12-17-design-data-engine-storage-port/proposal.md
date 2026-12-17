## Goal

Define the normative design of the DADL Data Engine storage port and its hybrid
relational storage model before implementing any database adapter. The change
delivers capability specifications and a design document that make storage
abstraction, physical mapping, schema versioning, migrations, JSONB policy, and
computed-field boundaries explicit so that the PostgreSQL adapter can be implemented
next without architectural rework.

## Context

The first vertical slice (`define-dadl-mvp-language`, archived) delivers the DADL
authoring language, typed Application Model, semantic validation, and `dadl check`
CLI. DADL has no storage layer yet.

The concept in `docs/concept.md` requires Data Engine storage abstraction with
PostgreSQL as the first implementation, plus a hybrid approach: typed fields as real
columns, references as real foreign keys, computed values through the Expression
Engine, arbitrary extensions in JSONB, and application/model versions in system
tables. These decisions must be specified before any adapter code or SQL is written.

This change is design-only. It defines the contract and physical model that
follow-up implementation changes (`implement-postgres-data-adapter` and later
Expression/Dependency integration) will implement and test.

## In scope / out of scope

### In scope

- Provider-neutral logical storage port contract: schema-plan application,
  transaction lifecycle, CRUD, queries (filter/sort/pagination), capability
  discovery, optimistic concurrency, and stable error taxonomy.
- Adapter capability descriptor and rules for rejecting unsupported operations.
- Hybrid mapping from Application Model to physical relational schema:
  entities -> tables, fields -> columns, references -> foreign keys, enum
  representation, exact scalar type mapping, constraints/defaults/unique, reserved
  system columns, JSONB policy, and isolation model.
- System schema `_dadl`: applications, model versions, physical schema state with
  logical-to-physical identifiers, and migration history.
- Schema planning and migration rules: additive/backfill/destructive classes,
  preview/apply behavior, rename and type-change policy, history, and activation of
  model versions.
- Stable identifier handling and an explicit note of the current MVP limitation
  where name-derived ids are not rename-stable.
- Computed-field policy for v1: virtual values, no physical columns by default, and
  rejection of filtering/sorting on computed fields until materialization exists.
- Design document `docs/data-engine.md` and README link.

### Out of scope

- Implementing `dadl-data` or `dadl-data-postgres` crates or any Rust storage code.
- Choosing or adding database drivers/async runtimes (for example SQLx or tokio)
  and running PostgreSQL.
- Actual migration executor, DDL SQL generation, or runtime CRUD API.
- Expression Engine, Dependency Engine, computed-field evaluation, or
  materialization implementation.
- Permissions, authentication, workflows, HTTP API server, and UI Runtime.
- Changes to DADL language syntax, including explicit rename-stable IDs (tracked as
  a prerequisite follow-up).
- Multi-tenant runtime orchestration beyond the documented isolation model.

## Acceptance criteria

- [ ] `docs/data-engine.md` is a normative design document covering the storage port
      contract, capabilities, error taxonomy, transactions/concurrency, query
      semantics, hybrid mapping, `_dadl` system schema, migrations, JSONB policy,
      computed-field policy, stable-ID handling, and isolation model.
- [ ] Four delta capability specs exist and pass strict OpenSpec validation:
      `dadl-data-port`, `dadl-schema-mapping`, `dadl-schema-migrations`, and
      `dadl-computed-field-policy`.
- [ ] Every MVP field type and constraint from `openspec/specs/dadl-language/spec.md`
      has an explicit physical mapping in the design.
- [ ] The JSONB policy is explicit: one reserved per-entity `_extra` JSONB column,
      not addressable as a typed DADL field in v1, with promotion to typed columns
      defined as an explicit migration.
- [ ] `_dadl` system schema tables and their responsibilities are defined, including
      active model version, schema objects with stable ids, and migration history.
- [ ] The design states that current MVP name-derived ids cannot preserve data across
      a rename and that explicit rename-stable IDs are required before automatic
      rename preservation can be relied on.
- [ ] Schema plans classify changes as additive, backfill, or destructive; marking
      destructive changes never applies them automatically and requires explicit
      opt-in; no automatic `DROP` is permitted.
- [ ] Computed fields are virtual by default and filtering/sorting on them is
      rejected in v1; no implicit materialization or caching is allowed.
- [ ] Isolation model is explicit: one application owns one PostgreSQL schema in a
      shared database, platform tables live in `_dadl`, and application schema name
      is stored in system metadata.
- [ ] `README.md` links to `docs/data-engine.md`.
- [ ] No production storage code, Cargo dependencies, or runtime behavior changes are
      introduced by this change.

## Capabilities

### New Capabilities

- `dadl-data-port`: Provider-neutral storage port, adapter capabilities, transactions,
  concurrency, queries, and error taxonomy.
- `dadl-schema-mapping`: Hybrid logical-to-physical mapping, system `_dadl` schema,
  JSONB policy, isolation, and stable-id schema state.
- `dadl-schema-migrations`: Schema plan generation, change classification, apply and
  activation rules, rename/type-change policy, and migration history.
- `dadl-computed-field-policy`: Computed fields remain virtual, are not stored or
  filterable/sortable in v1, and require explicit design for future materialization.

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- The concept decisions in `docs/concept.md` remain authoritative: Rust core,
  PostgreSQL first, storage abstraction required, hybrid column/FK/expression/JSONB/
  system-table model.
- This change produces documentation and specifications only; implementation of the
  port crate and PostgreSQL adapter starts in a follow-up change.
- Detailed decisions recorded in `clarify.md` (isolation, enum representation,
  JSONB policy, computed-field restriction, destructive-migration opt-in) apply to
  the follow-up implementation.
