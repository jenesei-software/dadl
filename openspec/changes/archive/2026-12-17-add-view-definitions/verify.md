# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-model/**, crates/dadl-analyzer/**, crates/dadl-data/**, crates/dadl-data-postgres/**, examples/issue-tracker/**, docs/**, README.md

Planning fingerprint: `sha256:9575bbafbc2626b70047da511d063d4ba81bc8dac40111c844f09b030fe7f629`

Implementation fingerprint: `sha256:4048c1f0f3e3a0642fe6e8669574475f0b81141cb6563bc89a8805c128cfaa3c`

## Acceptance criteria

- [x] Root `views` parses, validates, normalizes into canonical JSON, and invalid definitions produce path-scoped `DADL_INVALID_VIEW` diagnostics - evidence: model types + analyzer tests `validates_and_normalizes_views`, `rejects_invalid_view_pages_and_fields`, `rejects_invalid_view_actions_and_conditions`; canonical JSON assertions for `views.default`, page type, display field.
- [x] Models without `views` remain valid and existing tests pass - evidence: workspace suite passes 128 tests; existing models have `views: None`.
- [x] Issue Tracker example declares table/form/card views, navigation, filters, actions, and conditional elements; YAML/JSON canonical models stay identical - evidence: `examples/issue-tracker/dadl.yaml`/`.json` views section; CLI checks pass and `yaml_and_json_print_identical_models`/11 CLI tests pass.
- [x] Documentation and all workspace/SDD checks pass - evidence: `docs/language.md` views reference, `docs/runtime.md` model/views note, `docs/data-engine.md` status, README diagram/status; fmt/clippy/test/openspec/sdd-state pass.

## OpenSpec scenarios

### dadl-view-definitions

- [x] Views pages and field references / Valid table form and card views - evidence: `validates_and_normalizes_views` asserts table columns, form fields/submit/cancel, card fields and labels/order.
- [x] Views pages and field references / Invalid page or field reference - evidence: `rejects_invalid_view_pages_and_fields` asserts unknown page name/entity/field, computed form/filter fields, page types, missing/empty titles, unknown properties.
- [x] Navigation and actions validation / Valid navigation and action targets - evidence: `validates_and_normalizes_views` asserts default/navigation and create/view/edit/delete/back action targets.
- [x] Navigation and actions validation / Invalid navigation or action target - evidence: `rejects_invalid_view_pages_and_fields` navigation/default paths; `rejects_invalid_view_actions_and_conditions` action kind/target wrong type/entity/unknown/delete-target paths.
- [x] Filters and conditional visibility / Valid filters and visible_when conditions - evidence: `validates_and_normalizes_views` asserts default `[eq,ne]`, explicit operators, `in` list and `isnull` bool normalization.
- [x] Filters and conditional visibility / Invalid filter or condition - evidence: invalid view tests assert filter computed field/empty/duplicate/unknown operators and condition unknown field/op/typed literal/in/isnull errors.

### dadl-language

- [x] Document root and versioning / Valid minimal document - evidence: analyzer and CLI valid-document tests pass.
- [x] Document root and versioning / Invalid root structure - evidence: unknown root tests pass; `views` root key accepted through validated section.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 128 tests total
- `cargo test -p dadl-analyzer`: 30 passed
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml` and `.json`: passed; CLI tests 11 passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. `visible_when` is a declarative single typed condition; arbitrary expressions/JS and nested layouts are explicitly out of scope per `clarify.md`.

## Residual gaps

- None for this change. React web runtime implementation, Studio, nested layouts/themes, and field/record permission-aware UI hints remain follow-ups.
