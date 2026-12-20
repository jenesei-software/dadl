# Tasks

## 1. Implementation

- [x] 1.1 Create `docs/backlog.json` with schema/version/date, localized snapshot/next-step, ordered sections, all existing P/D/R/X/Q items migrated from current roadmap tables, plus planned P-09 (plugin version contracts/ABI) and P-10 (plugin lockfile); verification: JSON parses and includes every existing ID/status/dependency.
- [x] 1.2 Implement `scripts/backlog.mjs` with `render` and `check` commands: validate schema/required localized fields/unique IDs/allowed statuses/dependency refs, render deterministic EN/RU roadmap Markdown, detect stale/missing files without writes in check; verification: check/render pass and negative validation/stale cases fail with clear errors.
- [x] 1.3 Generate `docs/en-US/roadmap.md` and `docs/ru-RU/roadmap.md` from canonical source and verify existing bilingual docs portal/parity tests still render roadmap; verification: `pnpm --dir apps/website test` and `pnpm website:parity`.
- [x] 1.4 Add `package.json` `backlog:check`/`backlog:render` scripts and CI step running `node scripts/backlog.mjs check`; verification: scripts and workflow review/invocation.
- [x] 1.5 Update `README.md`, `docs/en-US/README.md`, `docs/ru-RU/README.md`, and `AGENTS.md`/SDD rules to document `docs/backlog.json` as canonical, generated roadmap pages, and backlog check/render commands; verification: docs inspections.

## 2. Documentation

- [x] 2.1 Update README docs/SDD sections in both locale mirrors and repository instructions (`AGENTS.md`) for the centralized backlog workflow.
- [x] 2.2 Regenerate EN/RU roadmap pages from `docs/backlog.json` with P-09/P-10 planned items and ensure links/navigation remain valid.

## 3. Verification

- [x] 3.1 Run `node scripts/backlog.mjs check` (and idempotent render check), `pnpm --dir apps/website test`, `pnpm website:parity`, `cargo test --workspace`, and relevant frontend checks; verification: all pass.
- [x] 3.2 Run `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, `node scripts/sdd-state.mjs check`, and `node scripts/check-change-size.mjs`; verification: all pass.
