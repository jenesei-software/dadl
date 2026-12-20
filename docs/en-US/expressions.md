---
navTitle: "Expression engine"
---

# DADL Expression Engine

Status: standalone expression engine (`crates/dadl-expressions`) and dependency engine
(`crates/dadl-dependencies`) implemented. DADL computed-field syntax and storage
materialization remain follow-ups.

The expression engine is pure and deterministic: compile an expression string against
an explicit `TypeEnvironment`, then evaluate the `CompiledExpression` against an
`EvaluationContext`.

```rust
use dadl_expressions::{EvaluationContext, ExprValue, ExpressionEngine, TypeEnvironment, ValueType};

let environment = TypeEnvironment::new().with_var(
    "issue",
    ValueType::Object(
        [
            ("title".to_string(), ValueType::String),
            ("priority".to_string(), ValueType::Integer),
        ]
        .into_iter()
        .collect(),
    ),
);
let compiled = ExpressionEngine::compile(
    r#"issue.priority >= 2 ? upper(issue.title) : "low""#,
    &environment,
)?;
let context = EvaluationContext::new().with_var(
    "issue",
    ExprValue::Object(
        [
            ("title".to_string(), ExprValue::String("Fix bug".to_string())),
            ("priority".to_string(), ExprValue::Integer(3)),
        ]
        .into_iter()
        .collect(),
    ),
);
assert_eq!(compiled.evaluate(&context)?, ExprValue::String("FIX BUG".to_string()));
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Syntax

- Literals: `null`, `true`, `false`, decimal integers (`42`), decimal numbers
  (`12.5`), double-quoted strings with escapes `\"`, `\\`, `\n`, `\r`, `\t`.
- References: identifiers and dotted object paths, e.g. `issue.priority`,
  `issue.assignee.role.name`.
- Parentheses: `(expr)`.
- Unary: `-expr`, `!expr`.
- Multiplicative: `*`, `/`, `%`.
- Additive: `+`, `-`.
- Comparison: `<`, `<=`, `>`, `>=`.
- Equality: `==`, `!=`.
- Logical: `&&`, `||` (short-circuit).
- Conditional: `condition ? then_expr : else_expr` (lazy branch).
- Calls: `name(arg, ...)`.

Precedence from lowest to highest: conditional, `||`, `&&`, equality, comparison,
additive, multiplicative, unary, primary. Binary operators are left-associative;
conditional is right-associative.

## Types

`ValueType` covers `Null`, `Boolean`, `Integer`, `Decimal`, `String`, `Date`,
`DateTime`, and `Object(BTreeMap<String, ValueType>)`. `TypeEnvironment` maps root
variable names to types; dotted paths traverse `Object` types.

- `CompiledExpression::result_type()` returns the inferred result type.
- `CompiledExpression::references()` returns the ordered set of referenced paths for
  Dependency Engine integration later.

Numeric rules:

- `+`, `-`, `*` on two `Integer` values return `Integer`; mixed/Decimal operands return
  `Decimal`.
- `/` always returns `Decimal`.
- `%` requires two `Integer` values and returns `Integer`.
- Comparisons allow numeric cross-type (`Integer` vs `Decimal`).
- Equality also allows `null` with any type; ordering rejects `Null`, `Boolean`, and
  `Object`.
- Conditional branches and `coalesce` require compatible non-null types (`Null`
  literal is compatible with any type).

## Evaluation

`ExprValue` covers `Null`, `Boolean`, `Integer`, `Decimal`, `String`, `Date`,
`DateTime`, and `Object(BTreeMap<String, ExprValue>)`. `EvaluationContext` maps root
variable names to values.

- `&&`/`||` short-circuit; the unselected side is not evaluated.
- `condition ? then : else` evaluates only the selected branch.
- Dotted paths traverse `Object` values; missing roots/fields return
  `EvalError::UnknownPath`.
- Integer arithmetic is checked 64-bit; overflow returns `EvalError::Overflow`.
- Division/modulo by zero returns `EvalError::DivisionByZero`.
- Null in arithmetic, logical operators, ordering, or functions that do not accept
  null returns `EvalError::NullOperand`.
- Equality with null follows `null == null` true, `null != value` true; ordering
  comparisons with a null operand return `NullOperand`.
- `Date` and `DateTime` values are compared lexicographically as canonical strings;
  no date arithmetic or parsing functions are provided in this slice.
- Decimal arithmetic uses `rust_decimal` (exact decimal, no float conversion).

## Errors

Compile errors (`CompileError`) include a source byte position:

- `Parse { position, message }` — invalid token/syntax/unterminated string;
- `UnknownPath { position, path, message }` — unknown root/field or field access on a
  non-object;
- `UnknownFunction { position, name }`;
- `TypeError { position, message }` — invalid operator/operand types, arity, or
  incompatible conditional/coalesce types.

Evaluation errors (`EvalError`):

- `UnknownPath { path }`;
- `NullOperand { message }`;
- `DivisionByZero`;
- `Overflow`;
- `TypeMismatch { message }`.

## Built-in functions

| Function | Signature | Behavior |
|---|---|---|
| `lower` | `(String) -> String` | Lowercase string |
| `upper` | `(String) -> String` | Uppercase string |
| `length` | `(String) -> Integer` | Unicode scalar value count |
| `concat` | `(String, ...) -> String` | Concatenates one or more strings |
| `contains` | `(String, String) -> Boolean` | Substring test |
| `startsWith` | `(String, String) -> Boolean` | Prefix test |
| `endsWith` | `(String, String) -> Boolean` | Suffix test |
| `abs` | `(Integer) -> Integer`, `(Decimal) -> Decimal` | Absolute value (checked) |
| `coalesce` | `(T, T, ...) -> T` | First non-null argument; all null -> null |

## Non-goals in this slice

- Computed-field syntax in `dadl.yaml` and Application Model integration.
- Dependency graph/cycle detection/invalidation.
- Materialization/query pushdown of computed values in the Data Engine.
- Regex/custom/user-defined functions, lambdas, date arithmetic, timezones.
