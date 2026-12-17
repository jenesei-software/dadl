# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-analyzer/**, crates/dadl-cli/tests/cli.rs, examples/stable-ids/**, docs/language.md, docs/diagnostics.md, docs/data-engine.md

Planning fingerprint: `sha256:d3e7d3866be56809bad9c60f9f4ee3216b7b80f63e9d1b557105a97bf9ad796e`

Implementation fingerprint: `sha256:45f11d20be48b218e4cd593967038d2c5270db608bdf0f88f4c374c05dc56e08`

## Acceptance criteria

- [x] Entities and fields accept optional `id` strings matching `^[a-z][a-z0-9_-]*$` - evidence: analyzer allowlists include `id` for entities/fields; `explicit_stable_ids_are_normalized` test accepts `work_item.id=issue-core` and field ids; CLI example `examples/stable-ids/dadl.yaml` validates.
- [x] Normalized model uses `entity:<explicit_id>`/`field:<explicit_id>` and keeps derived ids when absent - evidence: tests `explicit_stable_ids_are_normalized` and `omitted_ids_keep_derived_identity` assert `entity:issue-core`, `field:issue_title`, `field:issue_status`, `entity:user`, `field:user.name`.
- [x] Invalid id type/format fails with path-scoped diagnostics - evidence: test `rejects_invalid_explicit_ids` asserts `DADL_INVALID_ID` at `entities.issue.id` and `entities.issue.fields.body.id`, plus `DADL_INVALID_TYPE` at `entities.issue.fields.title.id`.
- [x] Duplicate normalized entity/field ids rejected path-scoped - evidence: test `rejects_duplicate_stable_ids` asserts `DADL_DUPLICATE_ID` for explicit duplicate entity (`entities.beta.id`), explicit-vs-derived entity collision (`entities.shared`), and explicit duplicate field (`entities.beta.fields.title.id`).
- [x] Rename keeping explicit id preserves normalized model identity - evidence: test `rename_preserves_explicit_identity` compares two models with names `issue`/`work_item` and `title`/`summary` and asserts equal `EntityModel.id` and `FieldModel.id`.
- [x] YAML and JSON with explicit ids normalize identically; CLI exposes explicit ids - evidence: CLI test `explicit_stable_ids_are_printed_and_yaml_json_models_match` asserts byte-identical `--print-model` output for `examples/stable-ids/dadl.yaml`/`.json` and printed ids `entity:issue-core`/`field:issue_title`; manual CLI run confirmed `OK: stable-ids (1 entities)` and `model_equal=True`.
- [x] Existing language/model/CLI tests remain green (documents without ids unchanged) - evidence: full workspace `cargo test --workspace` passed 66 tests including all prior analyzer/CLI/data/postgres/model/parser suites; existing `examples/issue-tracker` tests unchanged and passing.
- [x] Docs and example updated/validated - evidence: `docs/language.md` documents stable identifiers and normalized ids; `docs/diagnostics.md` lists `DADL_INVALID_ID`/`DADL_DUPLICATE_ID`; `docs/data-engine.md` §6/§9 updated; `examples/stable-ids/dadl.yaml`/`.json` validate with exit 0.
- [x] SDD checks and workspace quality gates pass - evidence: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (with PG env), `openspec validate --all --strict`, `check-change-size.mjs`, `sdd-state.mjs check` passed.

## OpenSpec scenarios

### dadl-language

- [x] Entity declarations / Valid entity declaration - evidence: existing analyzer tests (`validates_minimal_document`, `explicit_stable_ids_are_normalized`) pass with entities containing `fields` and optional `id`.
- [x] Entity declarations / Invalid entity declaration - evidence: analyzer test `rejects_invalid_entity_and_field_names` and `rejects_unknown_out_of_scope_properties` still reject invalid names/unknown properties.
- [x] Fields and MVP types / All MVP field types are accepted - evidence: analyzer test `accepts_all_mvp_types` passed unchanged with optional `id` allowed.
- [x] Fields and MVP types / Invalid field type or property - evidence: analyzer test `rejects_unknown_field_type_and_property` still rejects unknown type/property.
- [x] Explicit stable identifiers / Explicit entity and field ids - evidence: `explicit_stable_ids_are_normalized` asserts `entity:issue-core`, `field:issue_title`, `field:issue_status`.
- [x] Explicit stable identifiers / Omitted ids keep derived identity - evidence: `omitted_ids_keep_derived_identity` asserts `entity:user` and `field:user.name`.
- [x] Explicit stable identifiers / Invalid explicit id - evidence: `rejects_invalid_explicit_ids` asserts invalid format/type diagnostics at entity/field `.id` paths.
- [x] Explicit stable identifiers / Duplicate stable id - evidence: `rejects_duplicate_stable_ids` asserts duplicate diagnostics for explicit/explicit, explicit/derived entity, and field collisions.
- [x] Explicit stable identifiers / Rename preserves explicit identity - evidence: `rename_preserves_explicit_identity` asserts equal normalized ids across renamed entities/fields.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 66 tests (analyzer 16, CLI 10, data unit 2, data conformance 17, postgres unit 10, postgres conformance 1, model 2, parser 8)
- `cargo run -q -p dadl-cli -- check examples/stable-ids/dadl.yaml`: exited 0 (`OK: stable-ids (1 entities)`)
- `cargo run -q -p dadl-cli -- check examples/stable-ids/dadl.json`: exited 0, `--print-model` output equal to YAML
- `node scripts/check-change-size.mjs`: passed (`1 change(s) within the budget (4 capabilities, 24 scenarios)`)
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None.

## Residual gaps

- None for this change. Automatic schema-planner rename execution and migration of existing name-derived schemas remain follow-up changes per `docs/data-engine.md` §9 and `clarify.md`.
