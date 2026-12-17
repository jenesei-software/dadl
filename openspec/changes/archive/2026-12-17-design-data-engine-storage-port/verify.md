# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: README.md, docs/data-engine.md

Planning fingerprint: `sha256:e7fc878c1b7c2bd43ff92abdd8e050df6cef740b4ca007c0c9e120af279b8f41`

Implementation fingerprint: `sha256:3905a8ef1830cae23de5191cdedefd6133309b6ba9e604873f8ba376fa3da525`

## Acceptance criteria

- [x] `docs/data-engine.md` covers the storage port contract, capabilities, error taxonomy, transactions/concurrency, query semantics, hybrid mapping, `_dadl` system schema, migrations, JSONB policy, computed-field policy, stable-ID handling, and isolation model - evidence: reviewed `docs/data-engine.md` §1–§11; all topics have dedicated normative sections.
- [x] Four delta capability specs exist and pass strict OpenSpec validation - evidence: specs `dadl-data-port`, `dadl-schema-mapping`, `dadl-schema-migrations`, `dadl-computed-field-policy` exist; `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive` passed (`4 passed, 0 failed`).
- [x] Every MVP field type and constraint has an explicit physical mapping - evidence: `docs/data-engine.md` §4.1 scalar mapping table covers `string`, `email`, `text`, `integer`, `decimal`, `boolean`, `date`, `datetime`, `enum`, `reference`; §4.2–§4.3 covers `required`, `unique`, `default`, `values`, `target`.
- [x] JSONB policy is explicit: reserved per-entity `_extra`, not typed field, promotion is explicit migration - evidence: `docs/data-engine.md` §4.4 states all five rules including non-queryability and explicit schema-change promotion.
- [x] `_dadl` system schema tables and responsibilities are defined - evidence: `docs/data-engine.md` §5 table defines `_dadl.applications`, `_dadl.model_versions`, `_dadl.schema_objects`, `_dadl.schema_migrations` including active model version, schema-object mapping, and migration history.
- [x] Design states current MVP name-derived ids cannot preserve data across a rename and explicit rename-stable IDs are required - evidence: `docs/data-engine.md` §6 states `entity:<name>`/`field:<entity>.<field>` are name-derived, name-only changes are destructive drop/add, and follow-up `add-rename-stable-identifiers` is listed in §9.
- [x] Schema plans classify additive/backfill/destructive; destructive requires opt-in and no automatic `DROP` - evidence: `docs/data-engine.md` §7.1 classification table, §7.3 opt-in and no automatic `DROP`, history, and activation rules.
- [x] Computed fields virtual by default; filter/sort rejected; no implicit materialization/caching - evidence: `docs/data-engine.md` §8.1–§8.3 and §4.5 state virtual default, `InvalidQuery`/`UnsupportedCapability` rejection, and explicit materialization prerequisites.
- [x] Isolation model explicit: one app per PostgreSQL schema, platform tables in `_dadl`, schema name in system metadata - evidence: `docs/data-engine.md` §3 state one app per dedicated schema in shared DB, `_dadl` platform schema, schema name stored in `_dadl.applications`.
- [x] `README.md` links to `docs/data-engine.md` - evidence: link verification command checked existing target and README link (`readmeLink: true`).
- [x] No production storage code, Cargo dependencies, or runtime behavior changes introduced - evidence: `git diff --name-only -- crates Cargo.toml Cargo.lock` and untracked code check returned empty; change touched only docs/README/OpenSpec/SDD-documentation files.

## OpenSpec scenarios

### dadl-data-port

- [x] Provider-neutral port contract / Provider-neutral swap - evidence: `docs/data-engine.md` §2.1 defines logical operations/DTOs, forbids provider-specific types, and states two adapters implement identical DTOs; §10 checklist repeats conformance.
- [x] Explicit adapter capabilities / Unsupported capability is rejected - evidence: `docs/data-engine.md` §2.3 capability descriptor fields and `UnsupportedCapability` no-partial-operation rule.
- [x] Transaction and optimistic concurrency semantics / Failed unit rolls back - evidence: `docs/data-engine.md` §2.4 unit-of-work commit/rollback and failed-operation prevention of partial writes.
- [x] Transaction and optimistic concurrency semantics / Stale version conflicts - evidence: `docs/data-engine.md` §2.4 expected-version rule returning `ConcurrencyConflict` with unchanged record.
- [x] Query semantics and validation / Valid query paginates deterministically - evidence: `docs/data-engine.md` §2.5 typed filters/sorting, deterministic ordering with `_id` tie-breaker, logical page request.
- [x] Query semantics and validation / Invalid query is rejected - evidence: `docs/data-engine.md` §2.5 unknown field/operator/invalid pagination rejected with `InvalidQuery` before execution.
- [x] Stable error taxonomy / Provider violation maps to logical error - evidence: `docs/data-engine.md` §2.6 table includes `ConstraintViolation` with stable violation kind and forbids requiring raw provider codes.

### dadl-schema-mapping

- [x] Hybrid relational mapping / Scalar fields and platform columns map - evidence: `docs/data-engine.md` §4.1 type table and reserved `_id uuid`, `_version bigint`, `_extra jsonb` columns plus `_`-prefix collision rule.
- [x] Constraints, defaults, references, and enums / Field constraints map to database constraints - evidence: `docs/data-engine.md` §4.2 maps `required` -> `NOT NULL`, `unique` -> uniqueness constraint, `default` -> column default.
- [x] Constraints, defaults, references, and enums / References and enums map to integrity constraints - evidence: `docs/data-engine.md` §4.3 maps reference to `uuid` FK to target `_id` with `ON DELETE RESTRICT`; enum to `text + CHECK`.
- [x] Reserved JSONB extension policy / Extension data stays in reserved JSONB - evidence: `docs/data-engine.md` §4.4 stores untyped data only in `_extra`, forbids typed mapping/queryability, requires explicit promotion migration.
- [x] System schema and application isolation / Application data and metadata are isolated - evidence: `docs/data-engine.md` §3 and §5 define dedicated app schema, `_dadl` metadata tables, and forbid application records in `_dadl`.
- [x] Stable schema-object identifiers / Rename preservation depends on stable identity - evidence: `docs/data-engine.md` §6 preserves rename for stable id and classifies name-only id change as destructive drop/add.

### dadl-schema-migrations

- [x] Schema plan generation and classification / Additive change plan - evidence: `docs/data-engine.md` §7.1 defines read-only ordered plan with `additive` class for new entities/optional fields without row rewrite.
- [x] Schema plan generation and classification / Destructive change plan - evidence: `docs/data-engine.md` §7.1 classifies removed field or incompatible narrowing as `destructive`.
- [x] Safe apply, opt-in, and history / Destructive migration is blocked without opt-in - evidence: `docs/data-engine.md` §7.3 blocks destructive changes without opt-in with `MigrationRequired`/blocked result and no storage change.
- [x] Safe apply, opt-in, and history / Successful migration records history and activates version - evidence: `docs/data-engine.md` §7.3 records from/to version and plan hash in `_dadl.schema_migrations`, then activates target.
- [x] Safe apply, opt-in, and history / Failed migration keeps previous version active - evidence: `docs/data-engine.md` §7.3 keeps previous active version on failure and records failure without advancing.
- [x] Rename and type-change policy / Rename and type change classification - evidence: `docs/data-engine.md` §7.2 stable rename preserves data, unstable rename destructive, safe conversion backfill, incompatible conversion destructive.

### dadl-computed-field-policy

- [x] Computed fields are virtual by default / Computed field adds no column - evidence: `docs/data-engine.md` §8.1 and §4.5 state computed fields do not create columns by default.
- [x] No filter or sort on computed fields in v1 / Computed predicate is rejected - evidence: `docs/data-engine.md` §8.2 rejects computed filters/sorts/pagination with `InvalidQuery`/`UnsupportedCapability` and forbids post-pagination computation.
- [x] No implicit materialization / Materialization requires explicit design - evidence: `docs/data-engine.md` §8.3 forbids implicit cache/materialization and requires explicit model declaration, physical column/migration, and dependency invalidation, otherwise `UnsupportedCapability`.

## Checks

- `node -e` coverage/link check: passed (`requirements: 16`, `missing: []`, `readmeLink: true`, `conceptLink: true`, `languageLink: true`)
- `git diff --name-only -- crates Cargo.toml Cargo.lock` + untracked code check: empty (no code/dependency changes)
- `node scripts/check-change-size.mjs`: passed (`1 change(s) within the budget (4 capabilities, 24 scenarios)`)
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed (`Schema 'sdd-loop' is valid`)
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed (`4 passed, 0 failed`)
- `npx --yes @fission-ai/openspec@1.15.0 validate --archived --strict --no-interactive`: passed (`1 passed, 0 failed`)
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. `README.md` also corrected the existing development command from `cargo fmt --workspace -- --check` to `cargo fmt --all -- --check`; this is a documentation correction and does not change the specification.

## Residual gaps

- None for this change. Implementation of the port crate, PostgreSQL adapter, and explicit rename-stable IDs is intentionally out of scope and listed as follow-up changes in `docs/data-engine.md` §9 and `clarify.md`.
