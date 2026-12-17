# dadl-demo-bootstrap Specification

## Purpose

Define one-command DADL development/demo bootstrap: `dadl dev` starts storage and
runtime, builds/serves the web UI or Studio, seeds a reusable demo actor, and prints
ready URLs/credentials.

## Requirements

### Requirement: One-command dev startup command

`dadl dev` SHALL load/validate the model (default `dadl.yaml`, else example), connect
PostgreSQL (env `DADL_DATABASE_URL` or demo URL), and start runtime with optional
static UI. On connect failure it MUST try `docker compose up -d --wait` when
`compose.yaml` exists unless `--no-docker`; errors exit `1`. Options MUST include
`--model`, `--database-url`, `--bind`, `--ui web|studio|api`, `--web-dir`,
`--no-build`, `--no-docker`.

#### Scenario: Start dev server with API-only UI option

- **WHEN** `dadl dev --model <valid> --database-url <url> --bind <addr> --ui api` runs against reachable PostgreSQL
- **THEN** the runtime starts, serves `/health` and `/api/model`, and prints model/database/URL information

#### Scenario: UI auto-build and static hosting selection

- **WHEN** `--ui web|studio` is selected and its dist index is missing
- **THEN** `dadl dev` runs `pnpm --dir apps/<ui> build` (unless `--no-build`), serves the built dist with SPA fallback, and prints the UI URL

#### Scenario: Database auto-compose fallback and errors

- **WHEN** PostgreSQL is unreachable and `--no-docker` is not set
- **THEN** `dadl dev` tries `docker compose up -d --wait` in cwd when `compose.yaml` exists and retries; failures or invalid models exit `1` with actionable messages

### Requirement: Demo actor seeding and ready output

When the model declares `permissions` and seeding is enabled, `dadl dev` SHALL
find-or-create the role and an assigned actor user via storage transactions, filling
required demo fields and honoring defaults; reruns MUST reuse records. `--seed-role`,
`--seed-name`, `--seed-email`, and `--no-seed` control behavior; models without
permissions or `--no-seed` skip seeding. Ready output MUST include actor UUID and
`?actor=<uuid>` URL when seeded.

#### Scenario: Permissions model seeds and prints actor

- **WHEN** `dadl dev` starts a permissions-enabled model without existing demo records
- **THEN** it creates role/actor records transactionally, prints the actor UUID and clickable actor URL, and API requests using that actor succeed

#### Scenario: Rerun is idempotent and seeding can be disabled

- **WHEN** `dadl dev` runs again on the same database/model, or `--no-seed` is supplied, or the model has no permissions
- **THEN** existing role/actor records are reused without duplicates and seeding is skipped when disabled/not applicable

### Requirement: Root compose and documentation bootstrap

Repository root MUST provide `compose.yaml` with a PostgreSQL service exposed on
`localhost:55432` (`postgres`/`postgres`, database `dadl_test`) with healthcheck.
README and docs MUST document the one-command `pnpm install` + `dadl dev` flow,
options, actor output, and UI/Studio selection.

#### Scenario: Fresh demo starts with one command

- **WHEN** a developer has frontend dependencies installed and Docker available, then runs `dadl dev --bind 127.0.0.1:3100`
- **THEN** compose provides PostgreSQL if needed, the web UI builds if needed, the actor is seeded, and the printed URL opens the working Issue Tracker UI
