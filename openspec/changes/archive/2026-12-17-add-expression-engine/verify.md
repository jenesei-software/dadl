# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-expressions/**, docs/expressions.md, docs/data-engine.md, README.md

Planning fingerprint: `sha256:45868451f8cd97e919a56089e02fa359e688bc95487553e635896ab15b7b4ec2`

Implementation fingerprint: `sha256:ab87ff7db0b4ebbd2dbd8f12a58117bbae5ea524cfde6f3a9939c6e43d9403a9`

## Acceptance criteria

- [x] Workspace includes `dadl-expressions`; metadata lists it and tests pass - evidence: `cargo metadata --no-deps` packages include `dadl-expressions`; `cargo test -p dadl-expressions` passed 10 integration tests.
- [x] Parser accepts all specified syntax and rejects invalid syntax with positioned `CompileError` - evidence: tests `valid_compound_expression_parses_and_evaluates` (paths, calls, arithmetic, comparison, logical, conditional, precedence) and `invalid_syntax_reports_position` (unterminated string, missing operand, unbalanced paren, missing colon, bad operator, unexpected char; asserts `CompileError::Parse` with position/message).
- [x] Type checker resolves paths, exposes `references()`/`result_type()`, applies numeric promotion/null rules, rejects invalid paths/functions/arity/types/operators - evidence: tests `typed_compile_exposes_result_type_and_references` and `type_errors_are_rejected_with_positions` cover unknown root/field, non-object access, unknown function, wrong arity, invalid binary/ordering/conditional/coalesce types with positions.
- [x] Evaluation computes exact arithmetic with overflow/div-by-zero errors, comparisons/null equality, short-circuit logical, lazy conditional, path lookup, and built-ins - evidence: tests `short_circuit_and_lazy_conditional`, `arithmetic_errors_and_decimal_precision`, `path_lookup_and_null_comparisons` pass.
- [x] Built-in functions type-check and evaluate - evidence: tests `string_builtins_evaluate` (`lower`, `upper`, `length`, `concat`, `contains`, `startsWith`, `endsWith`) and `numeric_and_coalesce_builtins_evaluate` (`abs`, `coalesce`, overflow on `abs(i64::MIN)`) pass.
- [x] `CompiledExpression` exposes deterministic `result_type()`/`references()` and evaluation - evidence: test `repeated_compile_and_evaluate_is_deterministic` asserts equal types, references, and values across repeated compilations/evaluations.
- [x] Unit/integration tests cover grammar/typing/eval/errors/built-ins and existing workspace tests remain green - evidence: `cargo test --workspace` with PostgreSQL env passed 85 tests; workspace suites unchanged/passing.
- [x] `docs/expressions.md` documents syntax/types/semantics/errors/built-ins and README links it - evidence: new `docs/expressions.md`; `README.md` Documentation links `docs/expressions.md`.
- [x] `docs/data-engine.md` notes expression engine status and deferred materialization/Dependency Engine - evidence: §8.1 and §9.4 updated to reference `crates/dadl-expressions` and deferred Dependency Engine/syntax/materialization.
- [x] SDD checks and workspace fmt/clippy/tests pass - evidence: commands in Checks section all exit 0.

## OpenSpec scenarios

### dadl-expressions

- [x] Expression grammar and parsing / Valid compound expression parses - evidence: test `valid_compound_expression_parses_and_evaluates` evaluates `issue.priority >= 2 && !issue.done ? concat(upper(issue.assignee.role.name), " - ", lower(issue.title)) : "skip"` to `EDITÖR - fix bug` and verifies precedence `1 + 2 * 3 == 7 && 4 / 2 == 2 ? 10 : 0`.
- [x] Expression grammar and parsing / Invalid syntax reports position - evidence: test `invalid_syntax_reports_position` asserts `CompileError::Parse` position/message for six malformed inputs.
- [x] Typed compilation and reference extraction / Typed compile exposes type and references - evidence: test `typed_compile_exposes_result_type_and_references` asserts String/Boolean/Decimal/Integer result types and exact reference set including nested `issue.assignee.role.name`.
- [x] Typed compilation and reference extraction / Type errors are rejected - evidence: test `type_errors_are_rejected_with_positions` asserts `UnknownPath`, `UnknownFunction`, and `TypeError` cases with positions.
- [x] Evaluation semantics / Short-circuit and lazy conditional - evidence: test `short_circuit_and_lazy_conditional` evaluates `false && (1 / 0 == 0)`, `true || (1 % 0 == 0)`, `true ? 1 : (1 % 0)`, `false ? (1 % 0) : 2` without errors.
- [x] Evaluation semantics / Arithmetic errors are structured - evidence: test `arithmetic_errors_and_decimal_precision` asserts `Overflow` for `i64::MAX + 1`, `DivisionByZero` for `1 / 0` and `5 % 0`, and exact decimal equality/addition/multiplication.
- [x] Evaluation semantics / Path lookup and null comparisons - evidence: test `path_lookup_and_null_comparisons` asserts null equality, nullable field comparison, `UnknownPath` for missing context field, and `NullOperand` for null arithmetic.
- [x] Built-in functions / String built-ins evaluate - evidence: test `string_builtins_evaluate` asserts lower/upper/length (including Unicode `ёж` = 2), concat, contains, startsWith, endsWith.
- [x] Built-in functions / Numeric and coalesce built-ins evaluate - evidence: test `numeric_and_coalesce_builtins_evaluate` asserts `abs` integer/decimal and overflow, `coalesce` first non-null/all-null/typed result.
- [x] Deterministic compiled API / Repeated compile and evaluate is deterministic - evidence: test `repeated_compile_and_evaluate_is_deterministic` asserts identical result type, references, and evaluated values.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test -p dadl-expressions`: passed (10 integration tests)
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 85 tests total
- `cargo metadata --no-deps`: lists `dadl-expressions`
- `node scripts/check-change-size.mjs`: passed (`1 change(s) within the budget (4 capabilities, 24 scenarios)`)
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None.

## Residual gaps

- None for this change. DADL computed-field syntax, Dependency Engine, materialization/query pushdown, temporal functions, and richer date/time semantics remain follow-ups per `clarify.md` and `docs/expressions.md`.
