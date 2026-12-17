## Goal

Deliver a one-command development/demo bootstrap: `dadl dev` loads the DADL model,
starts PostgreSQL via Docker Compose when needed, builds and serves the web UI or
Studio, seeds a reusable demo actor for permissions-enabled models, and prints the
clickable URL and actor UUID.

## Context

All platform stages are implemented, but launching the Issue Tracker demo currently
requires several manual steps (Postgres, pnpm build, runtime startup, SQL actor seed).
The concept's first-prototype criterion expects one command to produce a working web
application with database, API, UI, and basic business logic. This change adds the
`dadl dev` bootstrap command, a root `compose.yaml`, storage-backed actor seeding, and
updated quick-start docs.

## In scope / out of scope

### In scope

- `dadl dev` CLI command with options:
  - `--model <path>` (default: `dadl.yaml` in cwd if present, otherwise
    `examples/issue-tracker/dadl.yaml`);
  - `--database-url <url>` (default env `DADL_DATABASE_URL` or
    `postgres://postgres:postgres@localhost:55432/dadl_test`);
  - `--bind <addr>` (default `127.0.0.1:3000`);
  - `--ui web|studio|api` (default `web`) and `--web-dir <dir>` override;
  - `--no-build` (fail instead of auto-running `pnpm --dir apps/<ui> build`);
  - `--no-docker` (do not attempt `docker compose up -d --wait` on DB connect failure);
  - `--seed-role`, `--seed-name`, `--seed-email`, `--no-seed`.
- Auto-build selected UI dist (`apps/web-runtime/dist` or `apps/studio/dist`) when
  missing (unless `--no-build`).
- On database connection failure when `compose.yaml` exists (and Docker not disabled),
  run `docker compose up -d --wait` and retry connect; clear error otherwise.
- Runtime bootstrap: start `Runtime::new` on PostgreSQL, then seed permissions actor
  via a second storage handle:
  - resolve `permissions.user_entity`, `role_field`, role target, `role_name_field`;
  - find/create role record by role name, find existing actor user assigned to that
    role or create one filling required fields heuristically (email/name/enum) and
    letting storage defaults apply;
  - transactional inserts with rollback on failure; idempotent reuse on reruns;
  - skip when model has no `permissions` or `--no-seed`.
- Print ready banner: model, database, URL, actor UUID and `?actor=<uuid>` URL.
- Root `compose.yaml` for local PostgreSQL (`localhost:55432`, db `dadl_test`).
- Runtime library `serve(runtime, bind, web_dir)` helper used by CLI (and optionally
  existing binary).
- Postgres-gated CLI integration test: spawn `dadl dev --ui api` against a temp
  permissions model with unique app id, read printed actor UUID, query `/health` and
  permissions-protected issue list with actor header via TCP, assert 200 and cleanup.
- Docs: README quick start with one command; `docs/devtools.md` dev command,
  `docs/web-runtime.md`/`docs/studio.md` quick-start links, compose usage.

### Out of scope

- Production auth/token provider, dev endpoint auth, runtime model hot reload.
- Cross-platform browser auto-open; command prints URLs.
- Seeding non-permissions/arbitrary domain data beyond role/actor bootstrap (use API
  or custom scripts for extra sample records).
- Replacing pnpm workspace or Docker requirements for development.

## Acceptance criteria

- [ ] `dadl dev` starts the model/runtime with PostgreSQL, optional compose bootstrap,
      optional UI build/static hosting, and prints URL + seeded actor UUID.
- [ ] Actor seeding is idempotent, transactional, fills required demo fields, and
      skips models without permissions or with `--no-seed`.
- [ ] `compose.yaml` and one-command quick-start docs work/documented; existing
      commands/tests unaffected.
- [ ] Postgres-gated dev command integration test verifies HTTP readiness and seeded
      permissions access; all workspace/frontend/SDD checks pass.

## Capabilities

### New Capabilities

- `dadl-demo-bootstrap`: one-command development/demo startup with database bootstrap,
  UI build/hosting selection, and permissions actor seeding.

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- `dadl dev` targets PostgreSQL like `dadl-runtime` binary; in-memory dev mode is out of
  scope.
- Auto-compose only runs when connecting fails and `compose.yaml` exists in the current
  directory; `docker` must be available in PATH.
- Auto-build runs `pnpm --dir apps/<ui> build` in the current repository directory when
  the selected dist index is missing; dependencies are installed via `pnpm install`.
- Default seeded actor fields are `admin` role, `Demo Admin` name, `demo@example.com`
  email; existing role/assigned actor records are reused.
