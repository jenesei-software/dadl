# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-cli/src/main.rs, crates/dadl-cli/tests/migrate_cli.rs, docs/devtools.md, docs/runtime.md, docs/roadmap.md

Planning fingerprint: `sha256:dbf5b386a0a8c2ef315f88d8c0ba34cce6a68de671ad4f19f232b3d41fed7739`

Implementation fingerprint: `sha256:57517074d62b91f720f2f49ce6b97703aba2db9e2aaa9c43318fdd8296dffbba`

## Acceptance criteria

- [x] `dadl migrate <model>` supports `--database-url`, `--app-id`, `--dry-run`, `--allow-destructive`, repeatable `--backfill entity.field=value`, `--format`, and database pool/TLS options - evidence: command variant/dispatch and run_migrate; CLI help names flags.
- [x] Plans against active PostgreSQL model, reports no-op for identical content, dry-run emits changes/hash without writes, apply records migration with backfill/destructive options - evidence: `migrate_cli` test covers dry-run create, apply v1, repeat up-to-date no-op, backfill preview/apply v2, destructive rejection/allowed v3.
- [x] Invalid connection/backfill/apply errors exit non-zero with JSON/human error - evidence: destructive rejection returns exit 1 with JSON `{valid:false,error:{code:"DADL_MIGRATION_ERROR"}}`; parser/connect/apply errors route through `migration_error`.
- [x] Docs/roadmap updated; fmt/clippy/tests/website build/OpenSpec checks pass - evidence: checks below.

## OpenSpec scenarios

### dadl-devtools

- [x] Schema migration preview and apply CLI / Dry-run previews planned changes - evidence: `migrate_cli` dry-run v1/v2 asserts applied=false and plan changes.
- [x] Schema migration preview and apply CLI / Apply and backfill update active model - evidence: `migrate_cli` apply v1/v2 asserts applied=true, migration status/version/plan_hash; backfill transformation contains active.
- [x] Schema migration preview and apply CLI / Destructive and no-op safety - evidence: repeat model returns up_to_date=true/applied=false; destructive without flag exits 1 and with `--allow-destructive` succeeds version 3.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (migrate_cli 1 integration test, all workspace suites)
- `pnpm --dir apps/website test`: 13 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-migrate-cli --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. Backfill values are scalar (bool/int/JSON-quoted/bare string); interactive Studio migration UI remains future.

## Residual gaps

- Interactive migration UI/editor and non-scalar backfill transformations remain outside CLI scope; other backlog items remain.
