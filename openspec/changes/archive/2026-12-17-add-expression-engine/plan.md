# Plan

## Approach

Add a new pure-Rust workspace library `crates/dadl-expressions` depending only on
`rust_decimal`, organized into:

1. `value.rs` — `ValueType` and `ExprValue` (`Null`, `Boolean`, `Integer`, `Decimal`,
   `String`, `Date`, `DateTime`, `Object`).
2. `env.rs` — `TypeEnvironment` and `EvaluationContext` maps for root variables.
3. `error.rs` — positioned `CompileError` and `EvalError` enums + Display/Error.
4. `ast.rs` — expression AST: literals, path, unary/binary ops, conditional, call;
   AST nodes carry byte positions; operator precedence structure.
5. `parser.rs` — hand-written lexer (numbers, decimal, strings with escapes,
   identifiers, keywords `null/true/false`, operators/punctuation) and recursive-descent
   parser with standard precedence/associativity and parse error positions.
6. `compiler.rs` — type checker over AST + `TypeEnvironment`: path/object resolution,
   operator typing/numeric promotion/null rules, conditional/coalesce unification,
   built-in signature checks, `references()` collection; returns `CompiledExpression`
   with `result_type()`, `references()`, and `evaluate()`.
7. `eval.rs` — deterministic evaluator over `EvaluationContext`: short-circuit logical,
   lazy conditional, path traversal, checked integer/decimal arithmetic, comparisons,
   built-ins, structured `EvalError`.
8. `lib.rs` — `ExpressionEngine::compile(source, &TypeEnvironment)` and public exports.

Tests in `crates/dadl-expressions/tests/expressions.rs` plus module unit tests cover
all grammar/type/evaluation/built-in/error scenarios. Documentation in
`docs/expressions.md`; README Documentation link; `docs/data-engine.md` status note
that Expression Engine exists while computed-field syntax/materialization/Dependency
Engine remain follow-ups.

## Affected files and modules

- `Cargo.toml`: add `crates/dadl-expressions` member and `rust_decimal` dependency.
- `crates/dadl-expressions/Cargo.toml`, `src/{lib,value,env,error,ast,parser,compiler,eval}.rs`.
- `crates/dadl-expressions/tests/expressions.rs`.
- `docs/expressions.md` (new), `README.md`, `docs/data-engine.md`.

## Documentation impact

- `docs/expressions.md` (new): syntax, precedence, types, null/numeric/comparison
  semantics, errors, built-in functions, examples.
- `README.md`: link `docs/expressions.md` under Documentation.
- `docs/data-engine.md`: §8/§9 status note that standalone expression engine crate is
  implemented; computed-field syntax, Dependency Engine, and materialization remain
  follow-ups.

## Decisions and alternatives

- **Hand-written lexer/parser** -> no parser dependency, full control over positions
  and grammar; small deterministic codebase.
- **Explicit TypeEnvironment/EvaluationContext** -> keeps engine pure and independent
  from storage/model/runtime; DADL integration later maps environments.
- **`rust_decimal` for Decimal** -> exact decimal arithmetic without float drift.
- **Typed compile before evaluate** -> errors caught statically with positions;
  compiled expression returns `references()` ready for future Dependency Engine.
- **Checked arithmetic and structured errors** -> no panics, deterministic failures.
- **Lexical date/datetime values** -> keeps temporal scope small; rich temporal
  functions deferred.

## Compatibility, risks, and rollback

- **Risk: parser precedence/associativity bugs** -> explicit recursive-descent levels
  with precedence tests and evaluation cross-checks.
- **Risk: numeric promotion/precision drift** -> shared numeric coercion helper used by
  type checker and evaluator; tests cover integer/decimal mixed ops and overflow.
- **Risk: null semantics inconsistency** -> centralized null compatibility rules and
  tests for equality/order/coalesce/conditional/short-circuit.
- **Rollback:** remove new crate/workspace member/docs link; no existing crate behavior
  changes.

## Open assumptions

- References `clarify.md`: computed-field language syntax, Dependency Engine, storage
  materialization, and temporal functions are deferred follow-ups.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` (includes new expression tests; PG env set for adapter tests)
- `cargo test -p dadl-expressions`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
