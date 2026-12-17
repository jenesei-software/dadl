# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Command location** -> decision: add `dev` subcommand to `dadl` CLI, using `dadl-runtime` library + `PostgresStorage`; add `dadl_runtime::serve(runtime, bind, web_dir)` helper for router/listener startup.
- **Defaults** -> decision: model `./dadl.yaml` if exists else `examples/issue-tracker/dadl.yaml`; database URL env `DADL_DATABASE_URL` else `postgres://postgres:postgres@localhost:55432/dadl_test`; bind `127.0.0.1:3000`; UI `web`; seed role `admin`, name `Demo Admin`, email `demo@example.com`.
- **UI selection/build** -> decision: `--ui web|studio|api` and `--web-dir` override; default web path `apps/web-runtime/dist`, studio `apps/studio/dist`; if index missing and not `--no-build`, run `pnpm --dir apps/<web-runtime|studio> build`; error otherwise.
- **Docker DB fallback** -> decision: on Postgres connect failure, if `compose.yaml` exists in cwd and `--no-docker` false, run `docker compose up -d --wait` and retry once; otherwise error with hint; compose service postgres:16-alpine on 55432 db dadl_test user/password postgres with pg_isready healthcheck.
- **Seeding** -> decision: after `Runtime::new` applies schema, connect second `PostgresStorage`; resolve permissions user_entity/role_field/role target/role_name_field; find/create role by role_name_field value; find/create user with role_field UUID reusing remaining role; fill required non-computed non-role fields with email for Email/`email` names, actor_name for string-like, first enum value for required enum; storage defaults apply when omitted; begin/insert/commit with rollback on error; `--no-seed` disables; models without permissions skip.
- **Output** -> decision: print `DADL dev server ready`, model path, database URL, `URL: http://<bind>/` (0.0.0.0 normalized to 127.0.0.1), actor UUID and `Actor URL: .../?actor=<uuid>` when seeded; no browser auto-open.
- **Runtime serve helper** -> decision: `dadl_runtime::serve(runtime, bind, Option<&Path>)` builds router (with web dir when supplied), binds TcpListener, serves; errors map to `RuntimeError::Bind`.
- **Tests** -> decision: Postgres-gated `crates/dadl-cli/tests/dev_command.rs` spawns `dadl dev --ui api --no-docker` with temp permissions model unique app id on free port, reads stdout for actor UUID, sends HTTP GET `/health` and `/api/entities/issue` with actor header via TcpStream, asserts 200/items, kills server, cleans temp file; skip when `DADL_TEST_DATABASE_URL` unset; plus `dev --help`/usage coverage.
- **Docs** -> decision: README quick start with `pnpm install` + `cargo run -p dadl-cli -- dev --bind 127.0.0.1:3100`; docs/devtools.md dev section; docs/web-runtime.md/docs/studio.md quick-start notes; compose.yaml.
- **Out of scope** -> decision: browser auto-open, arbitrary domain data seeding, hot reload, non-Postgres dev mode.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Browser auto-open | Convenience | Print clickable URL; optional follow-up | architect |
| Arbitrary demo data seeding | Showcase richness | Actor bootstrap only; records via API | architect |
| Dev endpoints auth/hot reload | Production/dev loop | Deferred follow-ups | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
