# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, .gitignore, README.md, crates/**, docs/**, examples/**

Planning fingerprint: `sha256:5735b0eaee26446671dcdd4e28cb5a19e762564371f0c752b9c3b6a182626a97`

Implementation fingerprint: `sha256:7660b08432558577b299e47b9abc4d5c561ef4285ed80b70f08d76fb77caf057`

## Acceptance criteria

- [x] A Rust workspace builds and exposes a `dadl` CLI binary - evidence: `cargo metadata --no-deps` lists `dadl-model,dadl-parser,dadl-analyzer,dadl-cli`; `cargo test --workspace` builds the workspace and `target/debug/dadl.exe check ...` runs; committed in `ae0ef23`.
- [x] `dadl check ./dadl.yaml` exits `0` for every valid example and prints a concise success result - evidence: `target/debug/dadl.exe check examples/issue-tracker/dadl.yaml` printed `OK: issue-tracker (3 entities)` and exited `0`; same for `dadl.json`; CLI tests `valid_yaml_exits_zero` and `valid_json_exits_zero` passed.
- [x] `dadl check <invalid-path>` exits non-zero and prints path-scoped diagnostics with human-readable reasons - evidence: `examples/invalid/unknown-reference.yaml` exited `1` with `entities.issue.fields.assignee.target: unknown reference target \`user\` (DADL_UNKNOWN_REFERENCE)`; CLI test `invalid_fixtures_exit_one_with_expected_diagnostics` passed for 18 fixture/path/code cases across all invalid examples.
- [x] Equivalent YAML and JSON produce the same normalized Application Model and byte-identical `--print-model` output - evidence: CLI outputs for `issue-tracker/dadl.yaml` and `issue-tracker/dadl.json` compared equal (`print_model_equal=True`); analyzer test `equivalent_yaml_and_json_produce_same_model` and CLI test `yaml_and_json_print_identical_models` passed.
- [x] Unknown entities, fields, types, references, duplicate entity/field names, invalid enum values, and missing required properties are rejected before runtime - evidence: analyzer tests `rejects_invalid_root`, `rejects_unknown_field_type_and_property`, `rejects_invalid_enum_and_reference_constraints`, `rejects_unknown_reference_target`, `rejects_invalid_defaults`; parser tests `rejects_duplicate_yaml_key`, `parses_valid_json_and_rejects_duplicates`; CLI invalid fixture checks passed.
- [x] Diagnostics are deterministic and machine-readable under `--format json` - evidence: analyzer test `collects_multiple_semantic_errors_and_sorts` verified deterministic path/code ordering; CLI test `json_output_contract_for_valid_and_invalid` verified `valid` and diagnostic `severity`/`code`/`path`/`message`; command printed `{"valid":true,"diagnostics":[]}` with exit `0`.
- [x] The minimal example from `docs/concept.md` validates successfully - evidence: `examples/issue-tracker/dadl.yaml` mirrors the concept example (`user`, `role`, `issue`); `target/debug/dadl.exe check examples/issue-tracker/dadl.yaml` exited `0`.
- [x] Out-of-scope concepts are rejected as unknown or documented as unsupported, not silently ignored - evidence: analyzer test `rejects_unknown_out_of_scope_properties` rejects `application.computed`; unknown root/entity/field properties are rejected in `rejects_invalid_root` and fixture tests; `docs/language.md` documents out-of-scope rejection.
- [x] The language specification, YAML profile, diagnostics format, and examples are committed under specs/docs - evidence: committed in `ae0ef23` under `openspec/changes/define-dadl-mvp-language/specs/`, `docs/language.md`, `docs/diagnostics.md`, `examples/issue-tracker/`, `examples/invalid/`; archive step merges capability specs into `openspec/specs/`.

## OpenSpec scenarios

### dadl-language

- [x] Document root and versioning / Valid minimal document - evidence: parser test `parses_valid_yaml`; analyzer test `validates_minimal_document`; CLI test `valid_yaml_exits_zero`.
- [x] Document root and versioning / Invalid root structure - evidence: analyzer test `rejects_invalid_root`; fixture `invalid-root.yaml` reported `version`/`unknownRoot` paths with expected codes in CLI integration test.
- [x] Entity declarations / Valid entity declaration - evidence: analyzer test `validates_minimal_document` accepted `user` entity with `fields`.
- [x] Entity declarations / Invalid entity declaration - evidence: analyzer test `rejects_invalid_entity_and_field_names`; fixture `invalid-entity.yaml` reported `entities._bad` `DADL_INVALID_NAME` and unknown `extra`.
- [x] Fields and MVP types / All MVP field types are accepted - evidence: analyzer test `accepts_all_mvp_types` covers `string`, `email`, `text`, `integer`, `decimal`, `boolean`, `date`, `datetime`, `enum`, `reference`.
- [x] Fields and MVP types / Invalid field type or property - evidence: analyzer test `rejects_unknown_field_type_and_property`; fixture `invalid-field.yaml` reported `DADL_INVALID_FIELD_TYPE` and `DADL_UNKNOWN_PROPERTY`.
- [x] Field constraints and references / Enum and reference requirements - evidence: analyzer test `rejects_invalid_enum_and_reference_constraints`; fixture `invalid-constraints.yaml` CLI assertions passed.
- [x] Field constraints and references / Default and constraint validation - evidence: analyzer test `rejects_invalid_defaults`; fixture `invalid-defaults.yaml` reported invalid enum/integer/date defaults and non-boolean `required`.
- [x] Restricted YAML and JSON profile / Rejected YAML constructs - evidence: parser tests `rejects_yaml_anchor_and_alias`, `rejects_custom_yaml_tag`, `rejects_non_string_yaml_key`, `rejects_duplicate_yaml_key`; fixtures `yaml-anchor.yaml`, `yaml-alias.yaml`, `yaml-tag.yaml`, `yaml-non-string-key.yaml`, `yaml-duplicate-key.yaml` CLI assertions passed.
- [x] Restricted YAML and JSON profile / JSON input is accepted - evidence: parser test `parses_valid_json_and_rejects_duplicates`; analyzer test `equivalent_yaml_and_json_produce_same_model`; CLI test `valid_json_exits_zero`.

### dadl-model-analysis

- [x] Typed normalized Application Model / Defaults are materialized - evidence: model test `new_field_materializes_defaults`; analyzer test `validates_minimal_document` asserts `required`/`unique`; CLI model output asserts `required`/`unique` fields materialized.
- [x] Typed normalized Application Model / Equivalent inputs produce the same model - evidence: analyzer test `equivalent_yaml_and_json_produce_same_model`; CLI test `yaml_and_json_print_identical_models` compared byte-identical output.
- [x] Reference resolution and semantic validation / Unknown reference target - evidence: analyzer test `rejects_unknown_reference_target`; fixture `unknown-reference.yaml` exits `1` with path `entities.issue.fields.assignee.target` and code `DADL_UNKNOWN_REFERENCE`.
- [x] Reference resolution and semantic validation / Multiple semantic errors are collected - evidence: analyzer test `collects_multiple_semantic_errors_and_sorts`; fixture `invalid-root.yaml` reports multiple independent diagnostics in one CLI run.
- [x] Path-scoped diagnostic contract / Diagnostic shape and ordering - evidence: analyzer test `collects_multiple_semantic_errors_and_sorts`; CLI test `json_output_contract_for_valid_and_invalid` verified `severity`, `code`, `path`, `message` and sorted output.

### dadl-check-cli

- [x] Check command and input selection / Valid document exits successfully - evidence: CLI test `valid_yaml_exits_zero` and actual `dadl check examples/issue-tracker/dadl.yaml` exit `0`.
- [x] Check command and input selection / Invalid or unreadable document fails - evidence: CLI tests `invalid_fixtures_exit_one_with_expected_diagnostics` and `missing_file_and_unsupported_extension_exit_one` passed.
- [x] Check command and input selection / Usage error - evidence: CLI test `usage_errors_exit_two` passed for missing path and unknown flag.
- [x] Human-readable output / Human output for valid and invalid documents - evidence: CLI test `valid_yaml_exits_zero` asserts `OK: issue-tracker (3 entities)`; invalid fixture test asserts stderr contains diagnostic paths and codes/messages.
- [x] Machine-readable JSON output / JSON output contract - evidence: CLI test `json_output_contract_for_valid_and_invalid` and `json_output_with_print_model_includes_model` passed; actual command output `{"valid":true,"diagnostics":[]}`.
- [x] Model inspection output / Print normalized model - evidence: CLI tests `yaml_and_json_print_identical_models` and `invalid_document_print_model_emits_no_model` passed.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace`: passed (2 model, 8 parser, 11 analyzer, 9 CLI integration tests; 30 total)
- `target/debug/dadl.exe check examples/issue-tracker/dadl.yaml`: passed (`OK: issue-tracker (3 entities)`, exit 0)
- `target/debug/dadl.exe check examples/issue-tracker/dadl.json`: passed (`OK: issue-tracker (3 entities)`, exit 0)
- YAML vs JSON `--print-model` output comparison: passed (byte-identical)
- `target/debug/dadl.exe check examples/issue-tracker/dadl.yaml --print-model --format json`: passed (model present)
- Invalid fixtures exit `1` with expected path/code: passed
- `node scripts/check-change-size.mjs`: passed (`1 change(s) within the budget`)
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed (`Schema 'sdd-loop' is valid`)
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed (`1 passed, 0 failed`)
- `npx --yes @fission-ai/openspec@1.15.0 validate --archived --strict --no-interactive`: passed (`No archived changes found.`)
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. The plan/tasks formatting command was corrected from `cargo fmt --workspace -- --check` to `cargo fmt --all -- --check` because `cargo fmt` has no `--workspace` flag; this did not change specified behavior.

## Residual gaps

- None for this change. Data Engine/storage, Expression Engine, permissions, workflows, and UI Runtime are explicitly out of scope and tracked as future changes in `clarify.md`.
