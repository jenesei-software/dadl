# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Isolation model** -> decision: one application owns one PostgreSQL schema in a shared database; platform metadata lives in the `_dadl` schema; the physical application schema name is stored in `_dadl.applications`.
- **Enum representation** -> decision: store enum values as `text` with a `CHECK` constraint in v1; avoid PostgreSQL enum types because of migration friction.
- **Computed field queries** -> decision: computed fields are virtual and rejected in filter/sort/pagination in v1; no post-pagination computation is allowed.
- **JSONB policy** -> decision: one reserved per-entity `_extra jsonb` column; no typed field maps to it; JSONB keys are not typed query fields; promotion is an explicit migration.
- **Destructive migrations** -> decision: never automatic; a plan with destructive changes fails without explicit opt-in; no automatic `DROP`.
- **Row identity/concurrency** -> decision: every entity table has platform columns `_id uuid`, `_version bigint`, and `_extra jsonb`; updates use expected `_version` optimistic concurrency.
- **Async/runtime trait shape** -> assumption: the design specifies logical operations and DTOs; concrete Rust trait/async runtime/driver signatures are chosen in the PostgreSQL adapter implementation change.
- **Current MVP stable IDs** -> assumption/known limitation: current `entity:<name>` and `field:<entity>.<field>` ids are name-derived and not rename-stable; explicit rename-stable IDs require a follow-up language change before automatic rename preservation can be relied on.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Explicit rename-stable identifiers in DADL | Rename preservation without drop/add | Deferred to follow-up language change; current name-only renames are destructive | architect |
| Concrete Rust port traits and async runtime/driver choice | `dadl-data` and `dadl-data-postgres` API shape | Deferred to adapter implementation change | architect |
| Computed field syntax and Dependency Engine invalidation | Materialization and computed evaluation | Deferred to Expression/Dependency changes | architect |
| Permissions and row-level filters | Query pushdown and authorization | Deferred to Permissions change; not part of storage port v1 | architect |
| Multi-application runtime orchestration | Schema lifecycle and connection routing | Deferred; v1 design supports one schema per app with metadata in `_dadl` | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
