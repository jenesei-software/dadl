## MODIFIED Requirements

### Requirement: Declarative site model validation

The site plugin SHALL validate `site` sections with path-scoped
`DADL_INVALID_SITE` diagnostics: unknown properties, invalid title/lang/head
meta/fonts/stylesheets/scripts, optional `base_path` URL prefix, non-empty pages with
valid ids and element node trees (valid lowercase tags, scalar attributes/text, valid
children), unique static routes starting with `/` referencing declared pages, and
assets with safe relative paths exactly one of inline `content` or relative `file`.

#### Scenario: Valid site model accepted

- **WHEN** a model declares pages with nested HTML elements, head meta/fonts/stylesheets/scripts, static routes, and inline/file assets
- **THEN** validation accepts the site section and its plugin diagnostics are empty

#### Scenario: Invalid site model rejected

- **WHEN** site declarations contain unknown keys, invalid node/tag types, duplicate or malformed routes, unknown page references, unsafe asset paths, or missing asset content/file
- **THEN** validation fails with `DADL_INVALID_SITE` diagnostics at the offending site paths

#### Scenario: Site base_path validation

- **WHEN** `site.base_path` is a safe absolute prefix such as `/dadl`, `/dadl/`, `/`, or empty versus a relative, traversal, query/wildcard, or backslash value
- **THEN** valid values normalize to `/dadl` or no prefix and invalid values fail with `DADL_INVALID_SITE` at `site.base_path`

### Requirement: Static site build and CLI

`dadl build <model> --out <dir> [--format human|json] [--base-path <path>]` SHALL
validate with plugin gating and render route pages to static HTML (`/` -> `index.html`,
`/x` -> `x/index.html`). A `site.not_found` page MUST also render to `<dir>/404.html`
and appear in the report. Build emits head tags, escapes text/attributes, writes
inline/file assets, rejects unsafe paths/missing files, applies the effective
`site.base_path`/CLI override to root-relative `href`/`src` URLs (including component
head/body markup) without changing output paths, and returns a deterministic
pages/assets report.

#### Scenario: Build renders pages and assets

- **WHEN** a valid site model with routes, HTML nodes, head tags, and inline/file assets is built
- **THEN** expected HTML files/assets exist with escaped attributes/text, deterministic content, and report lists generated pages/assets

#### Scenario: Build rejects invalid or unsafe input

- **WHEN** the model is invalid, lacks a site section/capability, references an unsafe asset path or missing asset file
- **THEN** the command exits non-zero with diagnostics and writes no files outside the output directory

#### Scenario: Not-found page builds to 404.html

- **WHEN** a valid site model declares `not_found: <page>` referencing a declared page
- **THEN** build emits `<dir>/404.html` with that page's head/body/component output and lists `404.html` in the build report

#### Scenario: Invalid not-found reference rejected

- **WHEN** `site.not_found` is not a non-empty string or references an undeclared page
- **THEN** validation fails with `DADL_INVALID_SITE` at `site.not_found`

#### Scenario: Site base path prefixes output URLs

- **WHEN** a site model sets `site.base_path: /dadl` and includes root-relative head stylesheet/script URLs, element `href`/`src` links, component head/body links, and external URLs
- **THEN** output files remain `index.html`/route/asset paths relative to `<out>`, root-relative URLs become `/dadl/...` (including components/not-found), and external/protocol-relative/relative URLs stay unchanged

#### Scenario: CLI base path override applies to build

- **WHEN** `dadl build ... --base-path /override` runs against a model with no base path or a different `site.base_path`, or receives an invalid base path
- **THEN** the override prefixes all root-relative site/docs URLs, and an invalid value fails before writing any output files

### Requirement: Site component nodes and renderer dispatch

`site.pages.*.body` nodes SHALL accept either `element` nodes or `component` nodes
(`component` name + optional `props` mapping); invalid/combined properties fail
`DADL_INVALID_SITE`. Site build MUST dispatch components to enabled plugin renderers,
inject markup/head, validate/write/dedupe returned assets, and fail `DADL_INVALID_SITE`
for unknown components or unsafe asset paths before writes.

#### Scenario: Component node renders through plugin

- **WHEN** a site page contains a component node whose plugin renderer returns markup/head/assets
- **THEN** built page HTML includes rendered markup/head, reported/written assets include component assets, and repeated use dedupes identical assets

#### Scenario: Unknown component or unsafe component asset rejected

- **WHEN** a site page references an unregistered component or a renderer returns an unsafe asset path
- **THEN** build fails with `DADL_INVALID_SITE` before writing pages/assets
