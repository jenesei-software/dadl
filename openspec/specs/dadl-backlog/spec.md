# dadl-backlog Specification

## Purpose
Define the repository's centralized canonical backlog source, validation rules, and
deterministic generation/check workflow for localized roadmap documentation pages.

## Requirements

### Requirement: Canonical backlog source and validation

The repository SHALL store the canonical backlog in `docs/backlog.json` with schema
metadata, localized `en`/`ru` snapshot and next-step text, ordered sections, and items
with unique IDs, allowed statuses, localized titles/notes, and valid dependencies.
Validation MUST reject missing localization, duplicate IDs, unknown statuses, and
unknown dependencies with actionable errors.

#### Scenario: Valid canonical backlog accepted

- **WHEN** `docs/backlog.json` contains all existing P/D/R/X/Q items plus planned plugin versioning/lockfile items with bilingual fields, allowed statuses, and valid dependencies
- **THEN** the backlog validator accepts the source and reports no errors

#### Scenario: Invalid backlog rejected

- **WHEN** the canonical backlog contains a duplicate ID, unsupported status, empty `en`/`ru` field, or dependency on a missing item
- **THEN** the backlog check fails with an error naming the offending item/field and does not write generated files

### Requirement: Deterministic localized roadmap generation and drift check

`node scripts/backlog.mjs render` SHALL deterministically write
`docs/en-US/roadmap.md` and `docs/ru-RU/roadmap.md` from `docs/backlog.json` with the
localized snapshot, backlog area tables (ID/task/notes), status/priority documentation,
and next-step section. `node scripts/backlog.mjs check` MUST validate the source and
fail when either generated roadmap page is missing or differs from fresh output, without
modifying files.

#### Scenario: Render generates both localized roadmap pages

- **WHEN** `node scripts/backlog.mjs render` runs on a valid backlog
- **THEN** both English and Russian roadmap Markdown files are written with matching
  item IDs/status data, localized titles/notes/tables, and the next-step section

#### Scenario: Stale or missing generated roadmap detected

- **WHEN** a roadmap page is edited manually or deleted and `node scripts/backlog.mjs check` runs
- **THEN** the check exits non-zero naming the stale/missing generated page without changing files

### Requirement: Workspace and CI integration for centralized backlog

The root workspace SHALL expose `backlog:check`/`backlog:render` scripts and CI MUST run
the backlog drift check, while README/docs describe `docs/backlog.json` as the canonical
source and generated roadmap pages as derived outputs; existing bilingual docs portal
and parity tests MUST continue rendering the roadmap pages.

#### Scenario: CI and docs use centralized backlog workflow

- **WHEN** the workspace CI and docs checks run
- **THEN** `node scripts/backlog.mjs check` is executed, README documents the canonical source/commands, and website docs parity passes for generated EN/RU roadmap pages
