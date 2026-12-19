## MODIFIED Requirements

### Requirement: Docs configuration and source validation

The docs plugin MUST validate `docs` sections (`title`, `brand`, `base_path`, optional
model-relative `source_root` allowing `..`, `sources`, `overview`, `stylesheets`,
`scripts`) with `DADL_INVALID_DOCS` path-scoped diagnostics, required non-empty safe
source patterns, and existing path checks. Sources resolve relative to `source_root`
(or model dir); missing roots/matches, duplicate slugs, unmatched overview, or
unreadable Markdown MUST fail `DADL_INVALID_DOCS` before writes.

#### Scenario: Valid docs declaration accepted

- **WHEN** a model declares safe sources/overview/base path/title/brand plus optional source root/stylesheet/script lists
- **THEN** validation accepts the docs section without diagnostics

#### Scenario: Sources resolve from explicit source_root

- **WHEN** docs sets a model-relative `source_root` (for example `../..`) and sources `README.md` + `docs/*.md`
- **THEN** build resolves those sources/patterns against that root and emits the overview and slug pages

#### Scenario: Invalid docs configuration or sources rejected

- **WHEN** docs config has unknown keys, unsafe/absolute/traversal sources, invalid/missing `source_root`, empty sources, or build resolution finds no files/duplicates/unmatched overview
- **THEN** validation/build fails with `DADL_INVALID_DOCS` at the offending docs/source path and writes no docs page
