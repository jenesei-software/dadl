# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-data/src/schema.rs, crates/dadl-cli/src/main.rs, crates/dadl-runtime/src/{dev.rs,runtime.rs,api.rs}, crates/dadl-runtime/tests/dev_api.rs, apps/studio/src/{model.ts,api.ts,MigrationPanel.tsx,App.tsx,styles.css,App.test.tsx}, docs/{studio.md,devtools.md,runtime.md,roadmap.md}

Planning fingerprint: `sha256:d86f92c2d9be3f1378d87b374ad5698309f68cb14c9ca0c9906f26e526e22d9a`

Implementation fingerprint: `sha256:543a15e719a026b30acc00fa9c0dc06bdce3ffa3217f7ca4bcd24c9bc5d68947`

## Acceptance criteria

- [x] SchemaPlan JSON serialization + runtime dev migration preview/apply endpoints with backfills, no-op, destructive guard, app-id match, plugin check, snapshot swap - evidence: `dev_migration_preview_apply_backfill_and_noop` and `dev_migration_destructive_guard_app_mismatch_and_invalid_requests` pass; `cargo test -p dadl-runtime --test dev_api` 5 passed.
- [x] Studio migration API client/types/panel wired into App with backfill JSON, destructive checkbox, preview-gated apply, plan change display, local JSON errors - evidence: Studio `App.test.tsx` 6 tests pass covering migration preview/apply payloads, destructive disabling/opt-in, applied status, and local `INVALID_BACKFILLS` without network calls; `pnpm --dir apps/studio build` passes.
- [x] Docs updates (`docs/studio.md`, `docs/devtools.md`, `docs/runtime.md`, `docs/roadmap.md`) - evidence: dev API rows, migration panel behavior, CLI/Studio relationship, and D-05 completion documented.

## OpenSpec scenarios

### dadl-dev-api

- [x] Dev migration preview endpoint / Preview a backfill migration - evidence: preview returns plan add_field/backfill/fill_with without mutating runtime model; no-op reports up_to_date.
- [x] Dev migration apply endpoint / Apply backfill and safety guards - evidence: apply returns applied/migration/version 2 and runtime model updated; destructive without opt-in returns 409 MIGRATION_REQUIRED unchanged, with opt-in succeeds; matching content no-op; app mismatch 400; invalid backfills 400.

### dadl-studio

- [x] Studio interactive schema migration panel / Studio previews and applies a migration - evidence: fake API test asserts preview body source/format/backfills, plan hash/change/destructive warning, Apply disabled until opt-in, apply body includes allow_destructive true, and applied status rendered.
- [x] Studio interactive schema migration panel / Studio rejects invalid backfill JSON locally - evidence: test asserts `INVALID_BACKFILLS` and no `/api/dev/migrate/*` calls.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/studio test` / `build`: 6 passed / passed
- `pnpm --dir apps/web-runtime test` / `build`: 10 passed / passed
- `pnpm --dir apps/website test` / `build`: 20 passed / passed
- `pnpm website:parity`: 3 passed
- `node scripts/check-change-size.mjs`, OpenSpec strict validate/archive, `sdd-state check`: passed

## Specification deviations

- Dev migration backfills use JSON scalar values (`entity.field` keys) rather than CLI `entity.field=value` strings; both map to logical `DataValue`s.
- Apply endpoints act on the running runtime's configured storage/app schema; active version is bumped to `active.version + 1`.

## Residual gaps

- Browser configuration of arbitrary database connection URLs/pool/TLS options remains CLI-only (`dadl migrate`).
