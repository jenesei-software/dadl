# Plan

## Approach

1. **Runtime serve helper** (`crates/dadl-runtime/src/lib.rs` or `runtime.rs`):
   - expose `pub async fn serve(runtime: Runtime, bind: &str, web_dir: Option<&Path>) -> Result<(), RuntimeError>`
     which selects `router_with_web_dir` or `router`, binds `TcpListener`, and runs
     `axum::serve` mapping errors to `RuntimeError::Bind`.
   - optionally refactor `main.rs` to use it (keeping CLI flags/output).
2. **Root `compose.yaml`** with PostgreSQL service:
   - image `postgres:16-alpine`, env POSTGRES_USER/PASSWORD/DB, port `55432:5432`,
     named volume, `pg_isready` healthcheck (interval 2s, retries 15).
3. **CLI `dev` command** (`crates/dadl-cli/Cargo.toml`, `src/main.rs`):
   - dependencies: `dadl-runtime`, `dadl-data`, `dadl-data-postgres`, `tokio`
     (rt-multi-thread/net/macros/sync);
   - clap subcommand `Dev` with `--model Option<PathBuf>`, `--database-url
     Option<String>`, `--bind` default `127.0.0.1:3000`, `--ui` ValueEnum
     `web|studio|api` default web, `--web-dir Option<PathBuf>`, `--no-build`,
     `--no-docker`, `--seed-role` default admin, `--seed-name` default Demo Admin,
     `--seed-email` default demo@example.com, `--no-seed`;
   - `run_dev` builds a tokio runtime and blocks on async flow:
     - resolve model path (default existing `dadl.yaml` else example path), validate
       via existing `check_path` and emit diagnostics on failure;
     - resolve database URL env/default; connect with one docker-compose retry when
       compose.yaml exists and not disabled; clear error otherwise;
     - resolve web dir via `--web-dir` or UI selection; auto-run pnpm build when dist
       missing and not `--no-build`; error if still missing; `api` -> None;
     - `Runtime::new(Box::new(storage), model.clone(), default)`; map errors;
     - seed demo actor via second `PostgresStorage`: query role/user records, reuse or
       insert role/user transactionally with required field heuristics, rollback on
       error; skip no-seed/no-permissions; collect actor UUID;
     - print ready banner (model, database, URL normalized for 0.0.0.0, actor UUID and
       actor URL when seeded);
     - `dadl_runtime::serve(runtime, &bind, web_dir.as_deref()).await`.
   - helpers `normalize_url`, `seed_required_value`, `ensure_ui_dist`,
     `connect_with_compose_retry`.
4. **Tests**:
   - `crates/dadl-cli/tests/devtools_cli.rs` or new `dev_command.rs`:
     - `dev_help_lists_options`: `dadl dev --help` contains flags/default mentions;
     - Postgres-gated integration test: create temp YAML permissions model with unique
       app id (role/user/issue), pick free TCP port, spawn `dadl dev --model <temp>
       --database-url env --bind 127.0.0.1:<port> --ui api --no-docker --no-build`,
       read stdout lines until Actor UUID printed (timeout/bounded), raw HTTP GET
       `/health` and `/api/entities/issue` with `X-DADL-Actor: uuid` -> 200/body items,
       also `/api/entities/issue` without actor -> 401; kill child/wait, remove temp.
   - Existing tests unaffected.
5. **Docs**:
   - README Quick start: one command `pnpm install` then `cargo run -p dadl-cli -- dev
     --bind 127.0.0.1:3100` (with compose auto-start, auto-build, actor URL output);
     options reference; note `DADL_DATABASE_URL`/Docker.
   - `docs/devtools.md`: `dadl dev` section with flags/flow/example; `docs/web-runtime.md`
     and `docs/studio.md`: mention `dadl dev --ui web|studio` quick-start.
   - `docs/data-engine.md` §9 maybe append demo bootstrap note? optional README/devtools enough.

## Affected files and modules

- `Cargo.toml`, `Cargo.lock`
- `crates/dadl-runtime/src/{lib,runtime,main}.rs`
- `crates/dadl-cli/Cargo.toml`, `crates/dadl-cli/src/main.rs`,
  `crates/dadl-cli/tests/dev_command.rs`
- `compose.yaml`
- `README.md`, `docs/devtools.md`, `docs/web-runtime.md`, `docs/studio.md`

## Documentation impact

- `README.md`: Quick start one-command flow and options.
- `docs/devtools.md`: `dadl dev` reference and bootstrap behavior.
- `docs/web-runtime.md`, `docs/studio.md`: quick-start note pointing to `dadl dev --ui`.

## Decisions and alternatives

- **Rust CLI command + compose** -> single cross-platform command; reuses runtime and
  storage crates rather than duplicating server orchestration in shell/Node.
- **Second storage handle for seeding** -> avoids exposing Runtime internals; schema
  creation still owned by `Runtime::new`; storage transactions handle roles/users.
- **Auto compose on failure only** -> existing PostgreSQL instances (e.g. test/demo
  containers) are used without starting a second server; fresh machines get container
  automatically when Docker is present.
- **Heuristic actor required-field fill** -> generic enough for permissions models with
  string/email/enum required fields while storage defaults handle optional/defaults;
  unsupported required field types fail with actionable message.

## Compatibility, risks, and rollback

- **Compatibility:** additive CLI command and compose file; existing `dadl-runtime`
  binary/API behavior preserved; `serve` helper additive.
- **Risk: port conflicts** -> clear bind error from runtime; docs use `--bind` hint;
  test uses free port.
- **Risk: compose startup latency/failures** -> retry once after `--wait`; `--no-docker`
  and error message provide escape hatch.
- **Risk: destructive schema changes** -> dev uses default `RuntimeOptions`; existing
  active schema mismatch errors as in runtime.
- **Rollback:** remove `dev` subcommand/helper/compose/tests/docs; no data model/storage
  schema changes.

## Open assumptions

- `clarify.md` records defaults, seeding algorithm, compose behavior, test approach,
  and deferred features.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL`
- `cargo test -p dadl-cli --test dev_command`
- `cargo run -p dadl-cli -- dev --help`
- `pnpm --dir apps/web-runtime test` / build; `pnpm --dir apps/studio test` / build
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
