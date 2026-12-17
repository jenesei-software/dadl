# Tasks

## 1. Implementation

- [x] 1.1 Add `crates/dadl-expressions` to the workspace with `rust_decimal` dependency and implement `value.rs`/`env.rs`/`error.rs`; verification: `cargo check -p dadl-expressions` succeeds.
- [x] 1.2 Implement lexer/parser/AST with literal/path/operator/conditional/call grammar, precedence/associativity, string escapes, and positioned parse errors; verification: parser tests cover valid/invalid expressions.
- [x] 1.3 Implement typed compiler with `ExpressionEngine::compile`, environment path resolution, references collection, numeric promotion/null rules, conditional/coalesce unification, and built-in signature checks; verification: compiler tests cover result types, references, and all compile error variants.
- [x] 1.4 Implement evaluator with context path lookup, short-circuit logical/lazy conditional, checked integer/decimal arithmetic, comparisons/null equality, built-ins, and `EvalError` variants; verification: evaluator tests cover all semantics and errors.
- [x] 1.5 Add integration tests in `crates/dadl-expressions/tests/expressions.rs` covering all capability scenarios and deterministic repeated compile/evaluate; verification: `cargo test -p dadl-expressions` passes.

## 2. Documentation

- [x] 2.1 Create `docs/expressions.md` with syntax, precedence, types, semantics, null rules, errors, built-ins, and examples; verification: doc matches implemented parser/type/eval behavior.
- [x] 2.2 Add `docs/expressions.md` link in `README.md` and update `docs/data-engine.md` §8/§9 expression-engine status; verification: docs link exists and no longer say expression engine is absent.

## 3. Verification

- [x] 3.1 Run code quality gate: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; verification: all exit `0`.
- [x] 3.2 Run crate tests: `cargo test -p dadl-expressions` and verify `cargo metadata --no-deps` lists `dadl-expressions`; verification: all tests pass and crate listed.
- [x] 3.3 Run SDD checks: `node scripts/check-change-size.mjs`, `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`, `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
