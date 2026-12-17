## Goal

Implement the first Expression Engine slice as a new provider-neutral Rust crate
`dadl-expressions`: a safe, typed, deterministic expression language with parsing,
type checking against an explicit type environment, evaluation against an explicit
context, decimal/integer arithmetic, comparisons, logical operators, conditional
expressions, built-in functions, and structured compile/evaluation errors.

## Context

`docs/concept.md` (Stage 4) defines the Expression Engine as a core DADL component for
safe declarative expressions with typed evaluation context and built-in functions.
Data Engine port/adapters, stable identifiers, and schema planner are implemented;
computed-field evaluation and dependency graph remain pending.

This change implements the standalone expression engine only. DADL computed-field
syntax and Expression Engine integration into the Application Model, Dependency Engine
graph/invalidation, and storage materialization are separate follow-ups.

## In scope / out of scope

### In scope

- New workspace crate `crates/dadl-expressions` (pure Rust, only `rust_decimal` for
  exact decimals; no storage/provider/runtime dependencies).
- Expression syntax:
  - literals: `null`, `true`/`false`, integer, decimal, double-quoted strings with
    escapes;
  - identifiers and dot paths (`issue.priority`, `assignee.role.name`);
  - parentheses, unary `-`/`!`, arithmetic `+ - * / %`, comparisons
    `== != < <= > >=`, logical `&& ||`, conditional `cond ? then : else`, function
    calls `name(arg, ...)`;
  - standard deterministic precedence and associativity.
- Type system:
  - `ValueType` (`Null`, `Boolean`, `Integer`, `Decimal`, `String`, `Date`,
    `DateTime`, `Object(...)`) and `TypeEnvironment` mapping root variables to types;
  - type checker validates paths/fields, operators, function names/arities/arguments,
    numeric promotion (`Integer` + `Decimal` -> `Decimal`), conditionals/coalesce
    unification, and null-literal rules;
  - compiled expression exposes `result_type()` and `references()` (ordered set of
    referenced paths).
- Evaluation:
  - `ExprValue` (`Null`, `Boolean`, `Integer`, `Decimal`, `String`, `Date`,
    `DateTime`, `Object(...)`) and `EvaluationContext`;
  - short-circuit `&&`/`||`, lazy conditional branches, null handling, checked
    arithmetic (`DivisionByZero`, `Overflow`), comparison/equality semantics, path
    resolution into object values;
  - structured `CompileError` (with byte position) and `EvalError` categories.
- Built-in functions: `lower`, `upper`, `length`, `concat`, `coalesce`, `abs`,
  `contains`, `startsWith`, `endsWith`.
- Documentation `docs/expressions.md` and README link.
- Thorough parser/typechecker/evaluator tests.

### Out of scope

- DADL language syntax for computed fields and Application Model integration.
- Dependency Engine graph/cycle detection/invalidation.
- Storage materialization/query pushdown of computed fields.
- Date/datetime arithmetic, timezones, formatting/parsing functions beyond lexical
  typed values and comparisons.
- Regex/custom functions, user-defined functions, lambdas, or imperative blocks.
- Permissions, workflows, HTTP API, UI Runtime.
- PostgreSQL adapter changes.

## Acceptance criteria

- [ ] Workspace includes `dadl-expressions`; `cargo metadata --no-deps` lists it and tests pass.
- [ ] Parser accepts all specified literals, paths, operators, precedence/associativity, conditional expressions, and function calls, rejecting invalid syntax with a byte-positioned `CompileError`.
- [ ] Type checker resolves identifiers/object paths through `TypeEnvironment`, collects `references()`, computes `result_type()`, applies numeric promotion/null rules, and rejects unknown paths/functions, wrong arity/argument types, and invalid operators with positioned errors.
- [ ] Evaluation computes exact integer/decimal arithmetic with overflow/division-by-zero errors, comparisons (including null equality), logical short-circuit, lazy conditional, object path lookup, and built-in function results.
- [ ] All built-in functions (`lower`, `upper`, `length`, `concat`, `coalesce`, `abs`, `contains`, `startsWith`, `endsWith`) type-check and evaluate per spec.
- [ ] `CompiledExpression` exposes `result_type()` and `references()`; repeated compilation/evaluation is deterministic.
- [ ] Unit/integration tests cover grammar, typing, evaluation, errors, and all built-ins; existing workspace tests remain green.
- [ ] `docs/expressions.md` documents syntax, types, semantics, errors, and built-ins; README links it.
- [ ] `docs/data-engine.md` notes expression engine status and deferred materialization/Dependency Engine.
- [ ] SDD checks and workspace fmt/clippy/tests pass.

## Capabilities

### New Capabilities

- `dadl-expressions`: Expression grammar/parser, typed compilation against type
  environment, reference extraction, evaluation semantics, errors, and built-in
  functions.

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- Expression strings use a C-like syntax (`&&`, `||`, `!`, ternary `?:`) and double-quoted
  string literals.
- Context/type environments are explicit; nested paths traverse `Object` values/types
  built by callers (DADL Application Model integration is a follow-up).
- Date and DateTime values are compared lexicographically as canonical ISO strings in
  this slice; arithmetic/functions on dates are not included.
- Exact decimal arithmetic uses `rust_decimal`; integer operations are checked 64-bit.
