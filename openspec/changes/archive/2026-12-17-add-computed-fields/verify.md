# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-model/src/lib.rs, crates/dadl-analyzer/**, crates/dadl-data/**, crates/dadl-data-postgres/**, crates/dadl-cli/tests/cli.rs, examples/computed-fields/**, docs/language.md, docs/diagnostics.md, docs/data-engine.md

Planning fingerprint: `sha256:e7141e459c47272d76e848b204d5c5743b6777d97054aa300f3c24e9538394f8`

Implementation fingerprint: `sha256:5bc392b8d24123131af3dc070e3fbd9913982320eb85b37606a5be7d417c32b3`

## Acceptance criteria

- [x] Entities accept computed fields with scalar type+computed+optional id; invalid combinations/constraints rejected with path-scoped diagnostics - evidence: analyzer tests `validates_computed_fields_and_chains`, `validates_computed_nested_reference_paths`, `rejects_invalid_computed_field_declarations` (enum/ref types, empty/non-string computed, required/unique on computed) assert `DADL_INVALID_COMPUTED_FIELD` paths.
- [x] Analyzer compiles expressions against entity/reference types and rejects invalid syntax/unknown paths/type mismatch with `DADL_INVALID_EXPRESSION` - evidence: analyzer test `rejects_invalid_computed_expressions_and_type_mismatches` asserts paths for syntax, unknown path, and result type mismatch (`integer` declared vs Decimal expression).
- [x] Analyzer rejects computed dependency cycles with `DADL_DEPENDENCY_CYCLE` - evidence: test `rejects_computed_dependency_cycles` asserts mutual cycle and self-reference at `entities.issue`.
- [x] Valid computed fields normalized with `computed: Some(expression)` and canonical JSON; YAML/JSON equivalent - evidence: tests assert model `computed` expressions and canonical JSON contains `"computed":"price * quantity"`; CLI test `computed_fields_are_printed_and_yaml_json_models_match` asserts identical YAML/JSON model output and printed ids/expressions.
- [x] Schema planner/adapters create no physical column/FK/schema_objects for computed fields; queries reject computed filter/sort; CRUD ignores computed and rejects writes - evidence: `dadl-data` test `planner_and_memory_adapter_enforce_virtual_computed_fields` asserts insert without computed works, writing computed returns `SchemaConflict`, filter/sort computed `InvalidQuery`, computed-only plan empty; PostgreSQL test `postgres_computed_field_policy` asserts no column, no schema_objects mapping, insert/query stored works, computed filter/sort `InvalidQuery`, computed write `SchemaConflict`; DDL unit test checks computed omitted from `CREATE TABLE`.
- [x] Stored<->computed transition handled as drop/add physical column - evidence: test `stored_to_computed_transition_drops_physical_field` asserts planner emits destructive DropField, applies with opt-in removing stored field, and computed->stored emits additive AddField.
- [x] `examples/computed-fields/dadl.yaml`/`.json` validate and print identical models; CLI tests cover computed output - evidence: CLI test passes; manual CLI run printed `OK: computed-fields (1 entities)` for both with `equal=True`.
- [x] Tests cover language/analyzer/planner/adapters/PG; existing workspace tests remain green - evidence: full workspace test suite passed 103 tests including all new computed field tests and existing PostgreSQL integration suites.
- [x] Docs (`docs/language.md`, `docs/diagnostics.md`, `docs/data-engine.md`) reflect computed fields - evidence: language docs have Computed fields rules, diagnostics table has new codes, data-engine §8/§9 updated.
- [x] SDD checks and workspace fmt/clippy/tests pass - evidence: checks section all exit 0.

## OpenSpec scenarios

### dadl-computed-fields

- [x] Computed field syntax and validation / Valid computed field - evidence: test `validates_computed_fields_and_chains` asserts subtotal/doubled/greeting computed expressions and id `field:order_subtotal`.
- [x] Computed field syntax and validation / Invalid computed field declaration - evidence: test `rejects_invalid_computed_field_declarations` asserts enum/reference type, empty/non-string computed, required/unique property diagnostics.
- [x] Expression compilation and type checking / Computed expressions compile and match types - evidence: tests `validates_computed_fields_and_chains` and `validates_computed_nested_reference_paths` (`assignee.name` nested reference) pass.
- [x] Expression compilation and type checking / Invalid expression or type mismatch is rejected - evidence: test `rejects_invalid_computed_expressions_and_type_mismatches` asserts `DADL_INVALID_EXPRESSION` at computed paths.
- [x] Computed dependency cycle detection / Computed cycle is rejected - evidence: test `rejects_computed_dependency_cycles` asserts mutual and self cycles produce `DADL_DEPENDENCY_CYCLE`.
- [x] Computed dependency cycle detection / Acyclic computed dependencies are accepted - evidence: valid chain `doubled -> subtotal` accepted in `validates_computed_fields_and_chains`.
- [x] Computed fields have no physical storage / Initial schema excludes computed fields - evidence: memory test + PostgreSQL test + DDL test show no computed column/schema_objects row.
- [x] Computed fields have no physical storage / Stored-to-computed transition drops physical column - evidence: memory transition test asserts destructive DropField and removal after opt-in; computed->stored AddField.
- [x] CRUD ignores computed fields / Insert succeeds without supplying computed values - evidence: memory and PG tests insert stored-only records and verify record fields omit computed field.
- [x] Computed fields are not queryable in v1 / Computed filter and sort are rejected - evidence: memory and PG tests assert `InvalidQuery` for computed filter and sort.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 103 tests total
- `cargo run -q -p dadl-cli -- check examples/computed-fields/dadl.yaml`: exited 0 (`OK: computed-fields (1 entities)`)
- `cargo run -q -p dadl-cli -- check examples/computed-fields/dadl.json`: exited 0; `--print-model` equals YAML output
- `node scripts/check-change-size.mjs`: passed (`1 change(s) within the budget (4 capabilities, 24 scenarios)`)
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None.

## Residual gaps

- None for this change. Record-level evaluation/attachment of computed fields, cross-entity computed dependencies, and materialization/query pushdown remain follow-ups per `clarify.md`.
