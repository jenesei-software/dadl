---
navTitle: "Data engine"
---

# Data Engine storage-port design

Status: normative design for the first Data Engine slice.

This document defines the provider-neutral storage contract and the hybrid relational
mapping for DADL applications. It is the reference for the follow-up
`implement-data-engine-port` and `implement-postgres-data-adapter` changes.

Related documents:

- [`concept.md`](concept.md) — platform concept and roadmap.
- [`language.md`](language.md) — MVP authoring language and Application Model.
- [`diagnostics.md`](diagnostics.md) — CLI diagnostic contract.

## 1. Scope and boundaries

The Data Engine owns typed application data: schema planning, schema application,
transactions, records, queries, and provider adaptation. The storage port is the only
interface between the logical Data Engine and a physical storage provider.

The following are outside the Data Engine:

- **Expression Engine and Dependency Engine** — compute virtual values and dependency
  invalidation (see §10).
- **Permissions** — authorization and future row-level filters. The port must stay
  extensible for them, but v1 does not define them.
- **HTTP API, UI Runtime, Workflows** — consume Data Engine operations later.
- **Language syntax** — this design does not change `dadl.yaml` or the Application
  Model grammar. Follow-up language changes are listed in §11.

PostgreSQL is the first target provider, but every rule below is expressed in
provider-neutral logical terms. A PostgreSQL adapter implements the port; the logical
Data Engine never branches on provider identity.

## 2. Logical storage port

### 2.1 Provider neutrality

The port defines logical operations and DTOs for:

- schema-plan application (and reading current schema state);
- transaction lifecycle (begin, commit, rollback);
- record insert, read, update, and delete;
- typed queries with filters, sorting, and pagination;
- adapter capability discovery.

Logical DTOs and traits MUST NOT expose SQL strings, driver row types, connection
handles, or PostgreSQL-specific values. Two adapters for different providers implement
the same logical DTOs; only the adapter implementation changes.

Concrete Rust trait signatures, async/runtime primitives, and driver choices are
explicitly deferred to `implement-data-engine-port` and
`implement-postgres-data-adapter`.

### 2.2 Port operations

At the logical level, the port supports:

| Operation group | Logical behavior |
|---|---|
| Schema | read current schema state; preview a plan; apply an approved plan |
| Transactions | open a unit of work; commit; rollback on error or explicit request |
| Records | insert; get by `_id`; update with expected `_version`; delete |
| Queries | filter fields/operators, sort stored fields, page deterministically |
| Capabilities | return the adapter's structured capability descriptor |

Record identifiers are platform-generated UUID values stored in `_id`; every record
also carries `_version` and `_extra` (see §6.1). Record DTOs carry logical field names
and typed values, not provider column metadata or raw row objects.

### 2.3 Adapter capability descriptor

Every adapter exposes a structured capability descriptor covering at least:

- transaction support and supported isolation levels;
- transactional DDL support;
- JSONB/JSON extension data support;
- supported filter and sort operators;
- pagination support;
- optimistic concurrency/expected-version enforcement;
- supported schema-change classes (additive, backfill, destructive execution).

If a caller requests an operation that needs a capability absent from the descriptor,
the port returns `UnsupportedCapability` and does not execute a partial provider
operation. An adapter MUST NOT silently emulate a missing capability.

### 2.4 Transactions and optimistic concurrency

Records are mutated inside a unit of work. A unit either commits all writes or rolls
back; if any operation inside the unit fails, earlier writes from that unit MUST NOT
become visible. Nested transaction emulation, savepoints, and isolation-level details
are adapter capabilities.

Every record has `_version` (starting at `1`). Updates supply an expected version:

- matching version: the write succeeds and increments `_version`;
- stale expected version: the update fails with `ConcurrencyConflict` and the stored
  record is unchanged.

Optimistic concurrency is part of the logical contract; adapters must implement it
rather than leaving it to callers.

### 2.5 Query semantics and validation

Queries are typed logical queries over stored fields:

- **Filters** use logical field names and typed operators (for example equality,
  comparison, membership, null checks, logical combinations). Supported operators are
  declared by adapter capabilities; the baseline port validates the query against the
  Application Model.
- **Filtering/sorting** supports stored and declared computed fields plus optional
  `QueryPolicy` record condition; adapters evaluate computed expressions and policy
  conditions before pagination/total (PostgreSQL SQL translation, in-memory dependency
  evaluation). Sorting MUST produce deterministic order (stable `_id` tie-breaker,
  ASC nulls first / DESC nulls last).
- **Pagination** is expressed as a page request in the logical query and returns page
  metadata plus deterministic rows.
- A query referencing an unknown field, wrong-typed literal, invalid/non-boolean
  policy expression, unsupported operator, or invalid pagination MUST fail with
  `InvalidQuery` before execution; per-row policy evaluation failures fail closed.

Correct pagination MUST NOT depend on fetching an unbounded result set and post-
filtering or post-sorting in memory.

### 2.6 Stable error taxonomy

Provider failures map to stable logical error categories. Callers MUST NOT need
provider error codes or raw driver messages to distinguish them:

| Category | Meaning |
|---|---|
| `NotFound` | Record or requested object does not exist |
| `ConstraintViolation` | Unique, foreign-key, not-null, or check constraint failed; includes a stable violation kind |
| `ConcurrencyConflict` | Expected record version did not match the stored version |
| `InvalidQuery` | Unknown field/operator, wrong literal type, invalid policy expression, or invalid pagination |
| `UnsupportedCapability` | Operation requires a capability absent from the adapter descriptor |
| `SchemaConflict` | Target schema conflicts with current physical state or unsupported DDL transition |
| `MigrationRequired` | Applying the plan requires missing/stale migration state or destructive opt-in |
| `AdapterFailure` | Provider/transport failure with an adapter-specific diagnostic payload |

Raw provider error codes may appear only as non-normative diagnostic metadata inside
`AdapterFailure`/`ConstraintViolation` details; they are never the logical contract.

## 3. Isolation model

One application owns one dedicated PostgreSQL schema inside a shared database. The
platform metadata lives in the `_dadl` schema in the same database; `_dadl` never
contains application records.

- `_dadl.applications` records each application id and its physical schema name.
- The application schema name is platform-generated (safe SQL identifier, length-safe)
  and stored in `_dadl.applications`; runtime code reads it from metadata rather than
  deriving SQL identifiers from untrusted user input on every request.
- Application tables for entities live only in that application schema.
- `_dadl` tables are shared platform metadata scoped by `app_id`.
- One application may have multiple model versions, but only one active version at a
  time (enforced through `_dadl.model_versions` state).

## 4. Hybrid relational mapping

### 4.1 Entity tables, scalar columns, and platform columns

Each DADL entity maps to one table in the application schema. Each declared stored
field maps to a column. Scalar types map as follows:

| DADL type | Physical PostgreSQL type | Notes |
|---|---|---|
| `string` | `text` | No implicit length limit |
| `email` | `text` | Email shape is validated by DADL language/application layer, not a DB check in v1 |
| `text` | `text` | Long text |
| `integer` | `bigint` | Signed 64-bit integer |
| `decimal` | `numeric` | Exact numeric; no float conversion |
| `boolean` | `boolean` | Standard boolean |
| `date` | `date` | Calendar date |
| `datetime` | `timestamptz` | Timestamp with time zone stored in UTC semantics |
| `enum` | `text` + `CHECK` | Values restricted to declared `values` (see §4.3) |
| `reference` | UUID column + foreign key | References target table `_id` (see §4.3) |

Every entity table MUST include these reserved platform columns:

- `_id uuid PRIMARY KEY` — platform-generated record identifier;
- `_version bigint NOT NULL DEFAULT 1` — optimistic concurrency version;
- `_extra jsonb NOT NULL DEFAULT '{}'::jsonb` — reserved extension data (§4.4).

DADL entity and field names cannot start with `_` (see `docs/language.md`), so declared
fields cannot collide with `_`-prefixed platform columns.

### 4.2 Required, unique, and default constraints

- `required: true` maps to `NOT NULL`; omitted/`false` maps to nullable.
- `unique: true` maps to a database uniqueness constraint (or unique index) on the
  physical column.
- `default` maps to the physical column default using the same typed value
  (integer/decimal/boolean/string, quoted date/datetime, enum literal in values).

Constraint violations surface through `ConstraintViolation` (§2.6).

### 4.3 References and enums

- A `reference` field maps to a column of type `uuid` (named after the field) with a
  foreign key to the target entity table's `_id`. The default referential action is
  `ON DELETE RESTRICT`; different behavior is not part of v1 and would require an
  explicit future model/migration extension.
- An `enum` field maps to a `text` column with a `CHECK` constraint restricting the
  value to the declared non-empty unique `values` list. PostgreSQL enum types are not
  used in v1 because altering them has migration friction.

### 4.4 Reserved JSONB policy

`_extra` is reserved per-entity extension storage:

- arbitrary additional untyped data lives only in `_extra`;
- typed DADL fields are never mapped into `_extra`;
- `_extra` keys are not addressable as typed query fields in v1;
- JSONB indexes on `_extra` keys are not created implicitly and require an explicit
  schema/indexing change;
- promoting an `_extra` key to a typed field is an explicit schema change that adds a
  typed column and migrates data; it is never inferred.

### 4.5 Computed fields

Computed fields are not stored columns by default. See §10 for the normative policy.

## 5. System schema `_dadl`

The `_dadl` schema stores platform metadata for all applications in the shared
database. Application records are never stored in `_dadl` tables.

| Table | Responsibility | Key fields (logical) |
|---|---|---|
| `_dadl.applications` | Application registry and physical isolation | `app_id`, `schema_name`, `created_at` |
| `_dadl.model_versions` | Versioned Application Model and activation | `app_id`, `version`, `model_hash`, `model_json`, `status`, `is_active`, `created_at`, `activated_at` |
| `_dadl.schema_objects` | Stable logical-to-physical schema mapping | `app_id`, `logical_id`, `kind` (`entity`/`field`), `physical_name`, `physical_type`, `created_version`, `dropped_version` |
| `_dadl.schema_migrations` | Migration history and audit | `id`, `app_id`, `from_version`, `to_version`, `plan_hash`, `status`, `applied_at`, `details` |

Notes:

- At most one `model_versions` row per `app_id` has active status; activation changes
  are atomic with migration success.
- `schema_objects` is keyed by stable logical id and records physical table/column
  names so schema state can be diffed against the target model.
- `schema_migrations` records successful and failed attempts with from/to version,
  plan hash, status, and non-normative details.

## 6. Stable identifiers and rename limitation

Every schema-object state entry is keyed by a stable logical identifier from the
Application Model. If a target model preserves the stable id while changing the
physical name, the planner classifies the change as a rename and preserves data.

The language now supports optional explicit rename-stable identifiers on entities and
fields (`id` property, normalized to `entity:<id>` and `field:<id>`; see
`docs/language.md`). Renaming an entity/field while keeping its explicit id preserves
its logical identity in the Application Model and `_dadl.schema_objects`.

When no explicit `id` is declared, identifiers remain name-derived:

- entity id: `entity:<name>`;
- field id: `field:<entity>.<field>`.

A name-only change to an element without an explicit id still changes its derived id
and MUST be treated as drop/add, i.e. destructive requiring explicit opt-in; there is
no heuristic auto-rename. Planner/adapters implement stable-id rename execution:
`RenameEntity`/`RenameField` additive changes preserve data (memory remaps table/record
fields; PostgreSQL executes transactional `ALTER TABLE ... RENAME`/`RENAME COLUMN`
and updates `_dadl.schema_objects` physical names). Coverage is exercised by memory
planner tests (`crates/dadl-data/tests/schema_planner.rs`) and PostgreSQL planner
conformance (`crates/dadl-data-postgres/tests/postgres_conformance.rs`). Existing
name-derived schemas can adopt explicit ids when physical entity/field names stay the
same: planner emits additive `AdoptEntityId`/`AdoptFieldId` changes instead of
drop/create; memory preserves data and PostgreSQL transfers `_dadl.schema_objects`
logical-id rows without dropping data. PostgreSQL also renames deterministic reference
indexes (`idx_<entity>_<field>`) on stable-id entity/field renames (including combined
renames); other constraint names remain stable and valid.

## 7. Schema planning and migrations

### 7.1 Plan generation and classification

The automatic planner is implemented in `dadl-data` as
`SchemaPlanner::plan(current: Option<&ApplicationModel>, target: &ApplicationModel)`.
It matches entities and fields by stable id (`EntityModel.id`, `FieldModel.id`), not
by names, and produces an ordered `SchemaPlan` with deterministic hash. Entity/field
renames with preserved stable id are `RenameEntity`/`RenameField` additive changes;
same-name name-derived-to-explicit id transitions emit additive
`AdoptEntityId`/`AdoptFieldId` changes;
name-only id changes are destructive drop + additive create. Plan change order is:
entity renames, retained-entity field changes, entity drops, entity creates.

Type changes are classified as safe `Backfill` (`string`/`email`/`text`/`enum` family,
`integer -> decimal`, `date -> datetime`) or `Destructive` otherwise. Metadata changes:
`required true -> false` and `default` changes are `Additive`; `required false -> true`,
`unique`, `enum values`, and reference `target` changes are `Backfill`.

Backfill changes carry an explicit `BackfillTransformation` (`Convert` for safe type
conversion, `FillNulls`/`FillWith(DataValue)` for required fills, `Validate` for unique
changes, `RebuildConstraint` for enum values/reference target), included in the plan
hash. `SchemaPlanner::plan_with_backfills(current, target, &BTreeMap<String, DataValue>)`
accepts explicit fill values keyed by `"<entity>.<field>"`; `plan` uses an empty map.
Both adapters advertise `Additive`, `Backfill`, and `Destructive` classes and execute
backfill plans: memory converts/fills/validates over cloned state; PostgreSQL runs
transactional DDL/DML (nullable add + fill + SET NOT NULL, type conversion USING cast,
unique/check/FK rebuild) and rolls back with failed migration history on validation
errors. Backfill failures surface stable `ConstraintViolation` kinds (`NotNull`,
`Unique`, `Check`, `ForeignKey`) or `SchemaConflict` for unsupported conversions.

The schema planner compares the active model version and recorded schema state with
the target model and produces an ordered, inspectable `SchemaPlan` without modifying
storage. Every change is classified as:

| Class | Meaning | Examples |
|---|---|---|
| `additive` | Adds structure without rewriting existing rows | new table; new nullable/optional column; new index/constraint that does not require data rewrite |
| `backfill` | Requires a data transformation step and result | safe type conversion; populating a new required column; promoting JSONB key into a typed column |
| `destructive` | Removes or incompatibly changes existing physical objects | drop table/column; changing stable id without rename mapping; lossy/incompatible type change |

Planning is read-only and previewable; a plan lists ordered changes with class,
target object, and any backfill description.

### 7.2 Rename and type-change policy

- Physical rename with preserved stable logical id: rename, data preserved.
- Rename without stable identity (name-only id change in current MVP): destructive
  drop/add.
- Type change with a safe explicit conversion: backfill with named transformation.
- Incompatible or lossy type change: destructive.

### 7.3 Safe apply, opt-in, history, and activation

- Additive changes may be applied automatically in plan order.
- Backfill changes execute their declared `BackfillTransformation` atomically as part
  of the schema-application transaction; validation data failures roll back and record
  failed migration history without activating the target version.
- Destructive changes MUST NOT apply automatically. They require explicit opt-in;
  without opt-in, applying the plan fails with `MigrationRequired` or a blocked-plan
  result and storage stays unchanged. No automatic `DROP` is permitted.
- Successful apply records a `_dadl.schema_migrations` row with `from_version`,
  `to_version`, `plan_hash`, and status, and advances the active model version only
  after schema apply succeeds.
- Failed apply MUST NOT activate the target version; the previous active model
  version remains current and the failure is recorded.
- If the adapter does not support transactional DDL, it declares that capability
  absent; the planner/executor must still keep active-version activation blocked on
  failure and surface `SchemaConflict`/`AdapterFailure` with recorded state.

## 8. Computed-field policy (v1)

### 8.1 Virtual by default

Computed fields are declared in DADL with `computed` expressions and validated at
analysis time (expression compilation/type matching, dependency cycles; see
`docs/language.md`). They do not create physical columns: storage contains only
declared non-computed fields plus platform columns, and `_dadl.schema_objects` omits
computed fields. A standalone typed Expression Engine is implemented in
`crates/dadl-expressions` (see `docs/expressions.md`) and the Dependency Engine is
implemented in `crates/dadl-dependencies` (see `docs/dependencies.md`). Evaluating
computed fields on runtime API read responses is implemented in `crates/dadl-runtime`
(see `docs/runtime.md`); computed query filter/sort pushdown and policy query pushdown
are implemented in both storage adapters (`add-query-pushdown`), and explicit
computed-field materialization is implemented in `add-materialized-computed-fields`
(see §8.4).

### 8.2 Computed query filter/sort pushdown

Queries MAY filter, sort, and paginate by declared computed fields. The storage
adapter MUST evaluate computed expressions (including dependencies and reference
paths) before computing `total`, pagination, and ordering: PostgreSQL translates
expressions to parameterized SQL; the in-memory adapter evaluates the dependency graph
and resolves references. Computed fields remain virtual/non-writable, and correctness
MUST NOT depend on fetching rows and post-filtering after storage pagination.

### 8.3 No implicit materialization

The Data Engine MUST NOT implicitly cache or materialize computed values. A future
stored/materialized computed field requires:

1. explicit model declaration of a stored/materialized field;
2. a physical column and explicit migration;
3. dependency-driven invalidation rules from the Dependency Engine.

Adapters that do not advertise `materialized_computed_fields` reject plans containing
materialized fields with `UnsupportedCapability`.

### 8.4 Materialized computed-field design (D-02)

This section specifies the accepted design and implemented behavior for explicit
materialization. Non-materialized computed fields remain virtual by default.

#### 8.4.1 Explicit declaration

A computed field MAY opt in to materialization only via an explicit boolean property
on the field itself:

```yaml
fields:
  display:
    type: string
    computed: 'concat(title, " [", coalesce(status, "open"), "]")'
    materialized: true
```

Rules:

- `materialized` is a boolean defaulting to `false`; setting it on a non-computed field
  is `DADL_INVALID_FIELD`/`DADL_INVALID_CONSTRAINT` at the field path;
- a materialized computed field is still non-writable by clients and excluded from
  `required`/`unique`/`default`/`values` literal declarations (its value is derived);
- the expression uses the same compiled dependency graph/type checking as virtual
  computed fields; dependency cycles remain rejected;
- canonical JSON adds `"materialized": true` only when true so virtual-only models keep
  identical canonical output.

#### 8.4.2 Physical column and migrations

- A materialized computed field maps to a physical column of its declared type (same
  PostgreSQL type mapping as stored fields), nullable at the physical level even when
  the expression is logically non-null.
- `_dadl.schema_objects` records materialized fields like stored fields using their
  stable `field:<id>` logical id and physical type; `SchemaPlanner` includes adding,
  dropping, and type-changing materialized computed columns in plans (expression-only
  changes bump the model version with no structural diff).
- Enabling materialization on an existing computed field is an Additive/Backfill change:
  add column, evaluate expressions for existing rows in adapter migration/backfill
  (or fill via runtime recomputation), then activate the target version. Disabling is
  Destructive (drop column) requiring opt-in. Unsafe type conversions follow existing
  type-change classification.
- PostgreSQL writes computed values in the same transaction as row insert/update;
  bulk migration recomputation is transactional and rolls back with the migration.

#### 8.4.3 Write-time computation and invalidation

- On `insert`/`update` of a record, adapters compute all materialized computed fields of
  that entity in dependency order after stored fields/patch are applied and before
  record validation/unique/reference checks that depend on values.
- Invalidation is driven by the compiled dependency graph plus reference graph:
  modifying/deleting a record MUST mark/recompute materialized fields that depend on
  changed stored fields of the record and on referenced target records. A record's
  materialized values are recomputed inside the same transaction when its dependency
  closure includes a changed field/reference; failed recomputation rolls back the
  write and records no partial values (consistent with computed/guard failures).
- Cross-record invalidation traverses reference reverse edges discovered from the
  active model (including intermediate entities without materialized fields for nested
  chains): mutations seed the changed record, compute the transitive affected set, and
  persist only affected rows inside the transaction (migrations still backfill all
  rows). PostgreSQL targeted writes query reverse edges for affected records and load
  only affected plus transitively referenced forward target rows by id batch instead of
  loading full entity table snapshots.
- Deletes/reference target changes recompute or null affected dependent records before
  commit; no stale materialized field is observable after commit (deleting referenced
  records remains blocked by storage FK/restrict checks).
- Query filter/sort pushdown on materialized computed fields in PostgreSQL reads the
  physical column instead of re-expanding SQL expressions, while preserving the same
  null/type semantics and deterministic ordering. Virtual (non-materialized) computed
  fields keep expression translation.

#### 8.4.4 Read semantics and error handling

- `get`/`query` returns materialized computed values in the normal computed map; the
  stored column is an implementation detail (not client-writable `fields`), while
  runtime computed evaluation must agree with stored values (stored value may be used
  directly when fresh, but expression remains source of truth).
- If a materialized value cannot be computed (expression error, missing/invalid
  reference) writes fail with the existing computed/validation error mapping instead
  of storing null silently; reads of legacy rows with null materialized values may
  recompute on demand or return the computed error according to the adapter contract.
- Capability descriptor gains an explicit `materialized_computed_fields` capability
  flag; adapters without it reject plans declaring materialized fields with
  `UnsupportedCapability` rather than silently using virtual columns.

#### 8.4.5 Implementation and test contract

The implementation is covered by model/analyzer/planner tests, memory conformance
tests (`crates/dadl-data/tests/materialized_fields.rs`), PostgreSQL conformance tests
`postgres_materialized_computed_fields_recompute_and_backfill` and
`postgres_materialized_nested_chain_targeted_refresh`, and runtime API test
`materialized_computed_fields_stay_out_of_api_fields_and_refresh`. Mutations use
targeted reverse-reference invalidation (`evaluate_materialized_fields_for_records`)
and PostgreSQL targeted input loading so unrelated rows are not read/rewritten
(verified by an untouched sentinel row test), nested reference chains invalidate
downstream dependents, and PostgreSQL materialized filter/sort pushdown reads the
stored physical column. Migrations still recompute all rows for backfill. Runtime
record JSON omits materialized computed columns from `fields` and returns them under
`computed`.

## 9. Follow-up changes and implementation status

The logical port and adapters implemented so far:

- **`crates/dadl-data`** — `StoragePort`, logical DTOs, capability/error types,
  query/schema-plan types, and `InMemoryStorage` conformance adapter (no provider
  dependency).
- **`crates/dadl-data-postgres`** — `PostgresStorage` over `tokio-postgres` with
  `deadpool-postgres` pooling, configurable reconnect/retry policy and TLS
  (`disable`/`require`/`verify-full`), `_dadl` bootstrap and app schema isolation,
  PostgreSQL DDL mapping, safe schema-plan application with migration history/model
  activation, transactional CRUD/queries, PostgreSQL SQLSTATE error mapping, and
  env-gated conformance/pool tests against real PostgreSQL (`DADL_TEST_DATABASE_URL`).
  PostgreSQL DDL mapping also creates deterministic idempotent indexes on non-computed
  reference-field columns (`idx_<entity>_<field>`) for initial tables, added fields,
  and reference alterations (`add-reference-indexes`); field-level `fields` masking
  query/list pushdown selects only projected stored columns (projection includes
  computed dependency roots; id/version/extra retained).
- **`crates/dadl-runtime`** — `Runtime` startup schema synchronization, computed-field
  evaluation on API reads (dependency chains and nested reference paths with
  null-object/cycle/depth guards), axum CRUD/list/query endpoints with transactional
  mutations, typed JSON mapping, structured errors, and Issue Tracker vertical-slice
  tests against in-memory and PostgreSQL storage (`docs/runtime.md`).

Planned/remaining follow-ups:

1. **`add-rename-stable-identifiers`** — implemented in the DADL language/Application
   Model (`id` property on entities/fields), schema-planner/adapter rename execution,
   name-derived id adoption to explicit ids, and PostgreSQL reference-index renaming
   on stable-id physical renames (memory + PostgreSQL conformance tests).
2. **`implement-data-engine-port`** — implemented in `crates/dadl-data`.
3. **`implement-postgres-data-adapter`** — implemented in `crates/dadl-data-postgres`;
   automatic schema planner (`SchemaPlanner` in `dadl-data`), rename/additive alteration
   execution, and backfill transformations (`BackfillTransformation`,
   `plan_with_backfills`, adapter conversion/fill/constraint rebuild) are implemented in
   both adapters. Connection pooling, reconnect, and TLS are implemented in
   `harden-postgres-storage` (see below).
4. **`add-expression-engine`** — standalone typed expression engine implemented in
   `crates/dadl-expressions`; **`add-dependency-engine`** — dependency graph/order and
   incremental recomputation implemented in `crates/dadl-dependencies`;
   **`add-computed-fields`** — computed-field syntax/validation and virtual storage
   policy implemented; **`implement-runtime-api`** — record-level computed evaluation
   on API reads implemented in `crates/dadl-runtime`; computed filter/sort query
   pushdown implemented in both adapters (`add-query-pushdown`), explicit storage
   materialization implemented in `add-materialized-computed-fields`.
5. **`add-permissions`** — role-based entity/action policies implemented in the model,
   analyzer, and runtime HTTP endpoints (`docs/language.md`, `docs/runtime.md`);
   record/field-level filtering is implemented via policy where/fields rules; list/query where conditions are pushed to storage (PostgreSQL SQL/in-memory parity) and field allowlists push stored-field projections into adapters (PostgreSQL SELECT lists) with response masking, while single-record reads remain runtime-masked.
6. **Runtime API / Issue Tracker vertical slice / Stage 7** — implemented in
   `crates/dadl-runtime`: bootstrap, computed evaluation, CRUD/query, role-based
   permissions, and state-machine workflows with transition roles/actions
   (`docs/runtime.md`), covered by PostgreSQL and in-memory tests. Declarative UI
   `views` definitions (`docs/language.md`) are rendered by the React web runtime in
   `apps/web-runtime` (`docs/web-runtime.md`) and can be served same-origin from
   `dadl-runtime --web-dir`. Transition guard expressions and durable workflow audit
   history are implemented in `add-workflow-guards-audit`; policy/computed query
   pushdown is implemented in `add-query-pushdown`; runtime request concurrency uses
   `StoragePort::open_session` per-request sessions for pooled adapters
   (`add-storage-sessions`), while bearer auth/CORS/rate limiting and PostgreSQL
   pool/TLS were added in item 8.
7. **Stage 9 Developer Experience / Studio** — implemented: `dadl-devtools` crate,
   `dadl inspect`/`graph`/`eval`/`init` CLI commands and templates
   (`docs/devtools.md`), local `/api/dev/*` runtime endpoints, and DADL Studio React
   editor with live validation, inspector, dependency graph viewer, and expression
   debugger (`docs/studio.md`). Optional bearer auth for dev endpoints is implemented
   (`add-dev-endpoint-auth`); browser save/multi-file workspace, HTTP LSP, and model
   watcher/hot reload remain follow-ups.
8. **Production runtime hardening** — signed HMAC bearer-token authentication
   (dadl token), /api/dev/* disabled by default (--dev-endpoints), CORS allowlist,
   global rate limiting, and PostgreSQL connection pool/reconnect/TLS
   (`harden-postgres-storage`, docs/runtime.md), plus policy/computed query pushdown
   (`add-query-pushdown`, docs/runtime.md), and concurrent PostgreSQL sessions
   (`add-storage-sessions`); OIDC/JWKS and distributed rate limiting remain
   follow-ups.

### PostgreSQL pool, reconnect, and TLS

`PostgresOptions` configures `PostgresStorage::connect_with_options` (while
`PostgresStorage::connect` keeps local defaults):

| Option | Default | Valid range / meaning |
|---|---|---|
| `pool_size` | `8` | `1..=64` pooled connections |
| `connect_timeout_seconds` | `10` | `1..=300` seconds for connect, create, and checkout |
| `connect_retries` | `3` | `0..=20` startup retries after the initial attempt (200ms exponential backoff capped at 2s) |
| `tls` | `disable` | `disable` (`NoTls`), `require` (encrypt, no certificate checks), `verify-full` (verify certificate and hostname) |
| `ca_cert_path` | none | Optional PEM CA certificate; valid only with `verify-full` |

Non-transaction reads check out a pooled connection per operation and return it.
Transactions pin one checked-out connection until commit or rollback releases it;
`apply_schema_plan` uses its own checked-out connection. Closed/broken pooled
connections are discarded by the pool and replaced on the next operation, so a
dropped PostgreSQL connection or restart does not require recreating storage. TLS
never silently downgrades to plaintext: `require` and `verify-full` force
`SslMode::Require`; invalid modes, unreadable/malformed CA files, and out-of-range
options fail `PostgresOptions::validate` / `connect_with_options` with
`DataError::AdapterFailure`. Runtime requests use `StoragePort::open_session` to run
in independent PostgreSQL sessions over the pool (bounded by pool size); `InMemoryStorage`
returns `None` and keeps the exclusive runtime mutex fallback.

For real `verify-full` TLS testing, `compose.tls.yaml` + `scripts/postgres-tls.sh`
generate a self-signed test CA/server certificate with openssl, install them into a
Docker volume owned by postgres, and start PostgreSQL 17 TLS on `localhost:55433`:

```bash
bash scripts/postgres-tls.sh up
# prints:
# DADL_TEST_TLS_DATABASE_URL=postgres://postgres:postgres@localhost:55433/dadl_test
# DADL_TEST_TLS_CA_CERT=<absolute path to .postgres-tls-certs/ca.crt>
bash scripts/postgres-tls.sh down
```

With those environment variables set,
`postgres_pool_tls::verify_full_tls_connects_with_ca_and_rejects_untrusted` connects
with `PostgresTlsMode::VerifyFull` + CA and performs schema-state reads, confirms
`Require` connects encrypted, and confirms `VerifyFull` without a trusted CA fails with
`AdapterFailure` instead of falling back to plaintext. Without TLS env vars the test
skips cleanly.

### Workflow audit storage

`StoragePort` includes `append_workflow_audit(NewWorkflowAuditEntry)` and
`workflow_history(entity, record_id, PageRequest)`, returning `WorkflowAuditEntry`
records with monotonic id, entity, record id, from/to states, optional actor id/role,
and occurrence timestamp:

- `InMemoryStorage` keeps audit entries in cloned transaction state (`State`), requires
  an active transaction for appends, rolls entries back with failed transactions, and
  slices history oldest-first.
- `PostgresStorage` bootstraps `_dadl.workflow_audit` (bigserial id, app_id FK,
  entity, record_id, from_state, to_state, nullable actor_id/actor_role, occurred_at
  timestamptz, and `(app_id, entity, record_id, id)` index). Appends use the pinned
  transaction client; history requires the record to exist and returns paged
  oldest-first rows.
- Runtime appends the audit entry inside the same update transaction as the successful
  transition and rolls back the update if audit persistence fails.

## 10. Adapter conformance checklist

A future storage adapter is conformant when it:

- exposes only logical DTOs with no provider-specific types in the logical contract;
- reports accurate capabilities and rejects unsupported operations with
  `UnsupportedCapability`;
- enforces transaction rollback on failure and optimistic concurrency via `_version`;
- validates queries and returns deterministic paginated results;
- maps provider errors to the stable taxonomy, including `ConstraintViolation` kinds;
- creates/updates `_dadl` metadata and application schema objects exactly as specified
  in §5–§7;
- preserves data on stable-id renames and treats name-only id changes as destructive;
- evaluates filters/sorts on computed fields and query policy conditions before
  pagination/total and never implicitly materializes computed fields;
- refuses destructive apply without explicit opt-in and never activates a model
  version after failed apply;
- implements shared maintenance coordination (for example PostgreSQL advisory locks)
  or returns the default `true` from `try_acquire_maintenance_lock` for single-process
  adapters.

## 11. Spec coverage

| Capability | Requirement | Sections |
|---|---|---|
| `dadl-data-port` | Provider-neutral port contract | §2.1, §2.2 |
| `dadl-data-port` | Explicit adapter capabilities | §2.3 |
| `dadl-data-port` | Transaction and optimistic concurrency semantics | §2.2, §2.4 |
| `dadl-data-port` | Query semantics and validation | §2.5 |
| `dadl-data-port` | Stable error taxonomy | §2.6 |
| `dadl-schema-mapping` | Hybrid relational mapping | §4.1 |
| `dadl-schema-mapping` | Constraints, defaults, references, and enums | §4.2, §4.3 |
| `dadl-schema-mapping` | Reserved JSONB extension policy | §4.4 |
| `dadl-schema-mapping` | System schema and application isolation | §3, §4.1, §5 |
| `dadl-schema-mapping` | Stable schema-object identifiers | §6 |
| `dadl-schema-migrations` | Schema plan generation and classification | §7.1 |
| `dadl-schema-migrations` | Safe apply, opt-in, and history | §7.3 |
| `dadl-schema-migrations` | Rename and type-change policy | §7.2 |
| `dadl-computed-field-policy` | Computed fields are virtual by default | §4.5, §8.1 |
| `dadl-computed-field-policy` | Computed query filter/sort pushdown and no implicit materialization | §8.2–§8.3 |
| `dadl-computed-field-policy` | No implicit materialization | §8.3 |

Every scenario in the delta capability specs is covered by the requirement sections
above and the adapter conformance checklist in §10.
