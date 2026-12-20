# Plan

## Approach

Create `docs/backlog.json` containing schema metadata, localized snapshot/next-step
prose, ordered sections with localized titles/priorities, and items with IDs, status,
priority, localized title/notes, and dependency IDs. Migrate existing P/D/R/X/Q items
from the current English/Russian roadmap tables (plus planned P-09/P-10 versioning and
lockfile items), then add a zero-dependency Node script `scripts/backlog.mjs` with
`render` and `check` commands. The script validates schema/content/localization/unique
IDs/statuses/dependency references and renders deterministic Markdown pages for both
locales. Add package scripts and CI check step, update README/docs/AGENTS references,
and verify docs portal/parity still renders generated roadmap pages.

## Affected files and modules

- `docs/backlog.json`: canonical localized backlog source.
- `scripts/backlog.mjs`: validation, render, and drift-check CLI.
- `docs/en-US/roadmap.md`, `docs/ru-RU/roadmap.md`: generated roadmap pages.
- `package.json`: `backlog:check`/`backlog:render` scripts.
- `.github/workflows/ci.yml`: run backlog check in CI.
- `README.md`, `docs/en-US/README.md`, `docs/ru-RU/README.md`, `AGENTS.md` (and relevant
  docs links): document canonical backlog source/generation/check workflow.
- `apps/website/src/parity.test.tsx` / docs tests: confirm generated roadmap content is
  rendered/parity-checked.

## Documentation impact

- Update `README.md` (and locale README mirrors) Documentation/SDD sections to name
  `docs/backlog.json` as canonical, generated roadmap pages, and
  `node scripts/backlog.mjs check|render` / `pnpm backlog:*` commands.
- Update `AGENTS.md` or `.agents/rules/sdd.md` if needed with the backlog source rule and
  how to add/update backlog items (no hand edits to generated roadmap pages).
- Regenerate `docs/en-US/roadmap.md` and `docs/ru-RU/roadmap.md` with P-09/P-10 planned
  entries and centralized snapshot/next-step text.

## Decisions and alternatives

- JSON avoids adding a YAML parser dependency just for repository tooling.
- Generated Markdown stays committed so static/SPA docs builds, links, and parity tests
  do not need runtime backlog loading; `check` prevents drift in CI.
- Bilingual fields in one canonical file keep EN/RU roadmap content synchronized by
  construction and allow validation to require both locales.

## Compatibility, risks, and rollback

- Generated roadmap headings/route/URL remain `roadmap`; README/website links stay
  valid. Risk of losing free-form historical landing section is mitigated by preserving
  its completed status through P-06 and snapshot text. Rollback consists of reverting
  script/CI/docs updates and restoring previous roadmap files.
- Node script must remain dependency-free on Windows/Linux and use UTF-8/LF deterministic
  output.

## Open assumptions

- See `clarify.md`: JSON canonical source, bilingual fields, committed generated pages,
  historical landing checklist replaced by backlog/snapshot, P-09/P-10 planned entries.

## Verification

- `node scripts/backlog.mjs check`, `node scripts/backlog.mjs render` (idempotent).
- Negative tests for duplicate ID, invalid status, missing localization, unknown
  dependency, stale page via temporary mutation or script tests.
- `pnpm --dir apps/website test`, `pnpm website:parity`, `cargo test --workspace`.
- OpenSpec strict validate/archive, `sdd-state check`, `check-change-size`.
