# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Syntax** -> decision: C-like expression syntax with double-quoted strings, escapes `\" \\ \n \r \t`, `&&`/`||`/`!`, ternary `?:`; precedence: conditional < `||` < `&&` < equality < comparison < additive < multiplicative < unary.
- **Type model** -> decision: `ValueType` = Null, Boolean, Integer, Decimal, String, Date, DateTime, Object(BTreeMap); nullable runtime values allowed but env types non-null; Null literal compatible with any type only for `==`/`!=`, coalesce, and conditional/coalesce unification; ordering on Null/Boolean/Object rejected.
- **Numeric semantics** -> decision: `+ - *` keep Integer when both Integer else Decimal; `/` always returns Decimal; `%` requires Integer; integer ops checked i64; decimal ops `rust_decimal` checked; arithmetic overflow -> `Overflow`, div/mod by zero -> `DivisionByZero`.
- **Dates/datetimes** -> decision: values are typed lexical strings compared lexicographically (canonical ISO/RFC3339); no date arithmetic/parsing functions in this slice.
- **Environment/context** -> decision: explicit `TypeEnvironment` and `EvaluationContext` maps of root variables; dotted paths traverse `Object` types/values; compiled expression exposes `result_type()` and `references()`.
- **Errors** -> decision: `CompileError` variants `Parse`, `UnknownPath`, `UnknownFunction`, `TypeError` all with byte position; `EvalError` variants `UnknownPath`, `NullOperand`, `DivisionByZero`, `Overflow`, `TypeMismatch`.
- **Built-ins** -> decision: `lower`, `upper`, `length`, `concat` (variadic >=1), `contains`, `startsWith`, `endsWith`, `abs`, `coalesce` (>=2 args, all-null -> Null).
- **Scope** -> decision: standalone `dadl-expressions` crate only; DADL computed-field syntax, Dependency Engine, and materialization remain follow-ups.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Computed field syntax in DADL/Application Model | Declaring computed fields | Deferred follow-up | architect |
| Dependency Engine graph/cycle/invalidation | Recompute/materialization | Deferred follow-up | architect |
| Storage materialization/query pushdown | Filtering/sorting computed fields | Deferred; Data Engine v1 rejects computed predicates | architect |
| Date/time parsing/arithmetic/timezones | Rich temporal expressions | Deferred | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
