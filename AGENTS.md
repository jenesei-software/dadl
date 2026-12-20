# Agent Instructions

## Project

DADL (Declarative Application Definition Language). The repository is new and its implementation stack is not chosen yet. Do not assume npm, pnpm, or a `package.json`; do not add a package manager, lockfile, or package manifest just for tooling.

## Spec-Driven Development

Specify behavior with the OpenSpec `sdd-loop` loop before implementing it. Start a change with `$sdd-start`, return findings to the loop with `$sdd-rework`, and verify with `$sdd-verify` only after tasks are complete. Artifacts live under `openspec/`; the SDD state guard is `scripts/sdd-state.mjs`.

Documentation is part of implementation: record documentation impact in `plan.md` by naming affected files (`README.md`, `AGENTS.md`, `.agents/rules/`, docs, diagrams) or stating `None.`, cover required updates in the `Documentation` section of `tasks.md`, and close those tasks before verification.

SDD tooling runs on Node.js only:

- OpenSpec CLI: `npx --yes @fission-ai/openspec@1.15.0 <command>` (pinned version, no global install required).
- Generated `openspec-*` skills use bare `openspec ...` commands; treat every such command as `npx --yes @fission-ai/openspec@1.15.0 ...`.
- Repository guards: `node scripts/sdd-state.mjs check`, `node scripts/sdd-state.mjs fingerprint -- <change-name>`, `node scripts/check-change-size.mjs`.
- Centralized backlog: `docs/backlog.json` is the single canonical source; never hand-edit generated `docs/en-US/roadmap.md` or `docs/ru-RU/roadmap.md`. Update the JSON, run `node scripts/backlog.mjs render`, and keep `node scripts/backlog.mjs check` passing (also run `node --test scripts/backlog.test.mjs`).

Keep a change inside the reviewable budget: at most 4 capabilities and 24 delta scenarios, enforced by `node scripts/check-change-size.mjs` (changes created on or after 2026-11-09). Split a larger change into sequential ones instead of growing a single verification cycle.

Full rules: `.agents/rules/sdd.md`.
