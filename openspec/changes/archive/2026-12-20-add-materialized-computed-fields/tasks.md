# Tasks

## 1. Implementation

- [x] 1.1 Add materialized model/analyzer/capability/planner support with tests; verification: model/analyzer/planner tests pass.
- [x] 1.2 Implement memory and PostgreSQL physical columns, recompute/invalidation, migration backfill/rollback with tests; verification: workspace tests with PostgreSQL pass.
- [x] 1.3 Keep computed fields out of API `fields` output and add runtime test; verification: runtime test confirms computed-only JSON.

## 2. Documentation

- [x] 2.1 Update `docs/data-engine.md`, `docs/language.md`, `docs/roadmap.md`; verification: docs match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, web/website tests; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after updating tasks/fingerprints; verification: all pass.
