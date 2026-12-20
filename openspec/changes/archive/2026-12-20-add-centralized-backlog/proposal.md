## Goal

Provide one canonical, machine-readable backlog in the repository and generate
the localized roadmap documentation pages from it so statuses, notes, and next-step
guidance no longer drift between English and Russian docs or scattered follow-up
sections.

## Context

The live backlog currently lives in two manually maintained Markdown files
(`docs/en-US/roadmap.md`, `docs/ru-RU/roadmap.md`), while additional follow-up notes
are spread across individual docs and archived OpenSpec verifications. There is no
single source of truth, no ID/dependency validation, and no drift check.

## In scope / out of scope

### In scope

- Add `docs/backlog.json` as the canonical schema-versioned backlog with localized
  (`en`/`ru`) snapshot, sections, items (ID, status, priority, title, notes,
  dependencies), and next-step text.
- Add `scripts/backlog.mjs` with deterministic `render` and `check` commands:
  validate required fields, unique IDs, allowed statuses, dependency references, and
  non-empty English/Russian fields; render generated `docs/en-US/roadmap.md` and
  `docs/ru-RU/roadmap.md`; `check` fails when generated pages are stale.
- Migrate the existing P/D/R/X/Q backlog items plus planned plugin versioning/lockfile
  backlog entries into `docs/backlog.json`; generate both roadmap pages.
- Expose root package scripts `backlog:check`/`backlog:render`, run
  `node scripts/backlog.mjs check` in CI, and document the canonical source/workflow.

### Out of scope

- Replacing OpenSpec specs/changes with the backlog.
- Moving backlog items to GitHub Issues/Projects or adding a server/database tracker.
- Selecting statuses beyond the documented set (`planned`, `in-progress`, `done`).

## Acceptance criteria

- [ ] `docs/backlog.json` is the single canonical source for all roadmap backlog items
      and localized snapshot/next-step text, with unique IDs and valid dependency refs.
- [ ] `node scripts/backlog.mjs render` deterministically writes both localized roadmap
      docs, and `node scripts/backlog.mjs check` validates schema/content and detects
      stale generated pages without modifying files.
- [ ] Generated roadmap pages keep required headings/content, remain linked/rendered by
      the bilingual docs portal, and include the planned plugin version-contracts and
      lockfile items.
- [ ] Root package scripts, CI, README/docs instructions document and enforce the
      centralized backlog workflow.

## Capabilities

### New Capabilities

- `dadl-backlog`: canonical backlog JSON schema/validation, localized roadmap
  generation, and drift checking tools.

### Modified Capabilities

## Assumptions

- JSON is chosen for zero-dependency Node tooling and deterministic parsing; each
  localized text field carries `en` and `ru` values in the same item.
- Generated roadmap pages remain committed Markdown so the existing static/SPA docs
  bundle and parity harness work unchanged; `check` enforces generated freshness in CI.
- Scattered docs limitation sections remain contextual documentation and link/name
  backlog IDs where relevant; the backlog JSON is authoritative for status/priorities.
- Planned plugin version-contracts and plugin lockfile items are recorded as P-09/P-10
  in the canonical backlog before implementing those changes.
