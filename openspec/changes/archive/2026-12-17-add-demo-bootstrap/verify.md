# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, compose.yaml, crates/dadl-cli/**, crates/dadl-runtime/**, README.md, docs/devtools.md, docs/web-runtime.md, docs/studio.md

Planning fingerprint: `sha256:664365f8448739357ff2da84d9e6a9dab0e2e638e01dbe3a79379f86a625cc80`

Implementation fingerprint: `sha256:c3f39fb4f2525aca1f209c61ffaa857b1a5dcf721188155d34b16920ddcb0efa`

## Acceptance criteria

- [x] `dadl dev` starts the model/runtime with PostgreSQL, optional compose bootstrap, optional UI build/static hosting, and prints URL + seeded actor UUID - evidence: `crates/dadl-cli/tests/dev_command.rs` spawns `dadl dev --ui api --no-build --no-docker` against PostgreSQL, verifies ready/URL/actor output, `/health`, `/api/model`, permissions-protected `/api/entities/issue` (401 without actor, 200 with printed actor); explicit `--web-dir` run verifies SPA `/` and fallback route; `compose.yaml` provides PostgreSQL service/healthcheck and `connect_with_compose_retry` runs `docker compose up -d --wait` on connect failure unless `--no-docker`.
- [x] Actor seeding is idempotent, transactional, fills required demo fields, and skips models without permissions or with `--no-seed` - evidence: dev_command test verifies printed actor UUID works for protected request and repeated run reuses the same UUID; `seed_demo_actor` uses transactional inserts with rollback, required email/name/enum heuristics, and early skips for `--no-seed`/no permissions.
- [x] `compose.yaml` and one-command quick-start docs work/documented; existing commands/tests unaffected - evidence: root `compose.yaml`; README Quick start and options; `docs/devtools.md` dev section; `docs/web-runtime.md`/`docs/studio.md` quick-start notes; existing CLI/runtime/frontend tests pass.
- [x] Postgres-gated dev command integration test verifies HTTP readiness and seeded permissions access; all workspace/frontend/SDD checks pass - evidence: `cargo test -p dadl-cli --test dev_command` 2 passed (help + server/actor/web-dir); workspace 138 Rust tests passed; web-runtime 7 + Studio 4 Vitest tests passed; fmt/clippy/OpenSpec/sdd-state pass.

## OpenSpec scenarios

### dadl-demo-bootstrap

- [x] One-command dev startup command / Start dev server with API-only UI option - evidence: `dev_command_starts_server_and_seeds_actor` asserts ready line, Actor URL, `/health` ok, `/api/model` app id, and protected entity list via HTTP.
- [x] One-command dev startup command / UI auto-build and static hosting selection - evidence: `resolve_web_dir` auto-runs cross-platform `pnpm --dir apps/<web-runtime|studio> build` when dist missing and honors `--no-build`/`--web-dir`; dev_command test runs explicit `--ui web --web-dir` and asserts `/` + `/some/client/route` SPA fallback; runtime `web_hosting.rs` covers static hosting/API precedence.
- [x] One-command dev startup command / Database auto-compose fallback and errors - evidence: `connect_with_compose_retry` runs `docker compose up -d --wait` when `compose.yaml` exists and not `--no-docker`, retries once, and returns actionable errors; `dev --help` test asserts `--no-docker` option.
- [x] Demo actor seeding and ready output / Permissions model seeds and prints actor - evidence: dev_command test reads `Actor UUID:`/`Actor URL:` from stdout and successfully calls `/api/entities/issue` with that actor header (401 without, 200 with empty items).
- [x] Demo actor seeding and ready output / Rerun is idempotent and seeding can be disabled - evidence: test runs dev twice against same unique app id and asserts identical Actor UUID (existing role/actor reused); `--no-seed` flag wired to skip seeding; no-permissions models skip seeding.
- [x] Root compose and documentation bootstrap / Fresh demo starts with one command - evidence: `compose.yaml` postgres:16-alpine port 55432 db dadl_test healthcheck; README quick-start `pnpm install` + `cargo run -p dadl-cli -- dev --bind 127.0.0.1:3100` documents auto compose/build/seed and printed URL/actor.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 138 tests total
- `cargo test -p dadl-cli --test dev_command`: 2 passed
- `cargo run -p dadl-cli -- dev --help`: lists model/database/bind/ui/web-dir/no-build/no-docker/seed flags
- `pnpm --dir apps/web-runtime test`: 7 passed
- `pnpm --dir apps/studio test`: 4 passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. No-browser auto-open and non-PostgreSQL dev mode are explicitly out of scope per `clarify.md`.

## Residual gaps

- None for this change. Browser auto-open, arbitrary demo data seeding, dev endpoint auth, and runtime model hot reload remain follow-ups.
