# dadl-expressions Specification

## Purpose

Define the standalone typed DADL Expression Engine: grammar and parsing, typed
compilation against an explicit environment, reference extraction, evaluation
semantics, structured errors, and built-in functions.

## Requirements

### Requirement: Expression grammar and parsing

The parser SHALL support `null`, boolean, integer, decimal, and double-quoted string
literals with escapes; identifiers and dotted object paths; parentheses; unary `-` and
`!`; multiplicative `* / %`; additive `+ -`; comparison `== != < <= > >=`; logical
`&& ||`; conditional `cond ? then : else`; and function calls `name(args...)` with
standard precedence and left associativity for binary operators. Invalid syntax MUST
return `CompileError::Parse` with a byte position and message.

#### Scenario: Valid compound expression parses

- **WHEN** an expression combines literals, dotted paths, function calls, arithmetic, comparisons, logical operators, and a conditional
- **THEN** parsing succeeds and preserves precedence and associativity

#### Scenario: Invalid syntax reports position

- **WHEN** an expression contains an unterminated string, missing operand, or unbalanced parenthesis
- **THEN** compilation fails with a parse error containing a byte position and message

### Requirement: Typed compilation and reference extraction

`ExpressionEngine::compile` SHALL resolve identifiers and dotted paths against
`TypeEnvironment` (traversing `Object` types), collect referenced paths into
`references()`, compute `result_type()`, and apply numeric promotion
(`Integer`+`Decimal` -> `Decimal`), null-literal compatibility, and conditional/coalesce
unification. Unknown identifiers/fields/functions, wrong arity/argument types, and
invalid operators MUST fail with positioned `CompileError` variants.

#### Scenario: Typed compile exposes type and references

- **WHEN** an expression over typed object variables is compiled
- **THEN** `result_type()` matches the inferred type and `references()` contains the unique referenced paths

#### Scenario: Type errors are rejected

- **WHEN** an expression references an unknown root/field/function, calls with wrong arity, or applies an invalid operator to operand types
- **THEN** compilation fails with a positioned compile error identifying the problem

### Requirement: Evaluation semantics

`CompiledExpression::evaluate` SHALL resolve dotted paths in `EvaluationContext`,
short-circuit `&&`/`||`, evaluate only the chosen conditional branch, perform checked
integer/decimal arithmetic (`Overflow`, `DivisionByZero`), comparisons including null
equality, and return `EvalError` for missing paths, disallowed null operands, and
runtime type/arithmetic failures.

#### Scenario: Short-circuit and lazy conditional

- **WHEN** `false && (1 / 0 == 0)` or `true ? 1 : (1 / 0)` is evaluated
- **THEN** the unselected operand/branch is not evaluated and no division error occurs

#### Scenario: Arithmetic errors are structured

- **WHEN** integer overflow occurs or division/modulo by zero is evaluated
- **THEN** evaluation returns `Overflow` or `DivisionByZero` respectively

#### Scenario: Path lookup and null comparisons

- **WHEN** an expression compares nullable object fields with `null` or accesses a missing path value
- **THEN** null equality works as specified and missing paths return an evaluation error identifying the path

### Requirement: Built-in functions

Compiled expressions SHALL support built-ins with type-checked signatures and runtime
behavior: `lower(String)->String`, `upper(String)->String`, `length(String)->Integer`,
`concat(String...)->String`, `contains(String,String)->Boolean`,
`startsWith(String,String)->Boolean`, `endsWith(String,String)->Boolean`,
`abs(Integer|Decimal)->same`, and `coalesce(T...)` returning the first non-null argument
with unified non-null type (all-null returns null).

#### Scenario: String built-ins evaluate

- **WHEN** `lower`, `upper`, `length`, `concat`, `contains`, `startsWith`, or `endsWith` are evaluated on valid strings
- **THEN** they return the specified transformed strings, length integer, or booleans

#### Scenario: Numeric and coalesce built-ins evaluate

- **WHEN** `abs` is evaluated on integer/decimal values and `coalesce` on mixed nullable arguments
- **THEN** `abs` preserves the numeric type and `coalesce` returns the first non-null value or null when all are null

### Requirement: Deterministic compiled API

Repeated compilation of the same source/environment MUST produce identical result
type, references, and evaluation results, and compilation/evaluation MUST NOT depend on
ambient state or external services.

#### Scenario: Repeated compile and evaluate is deterministic

- **WHEN** the same expression is compiled and evaluated twice with equal environments/contexts
- **THEN** both compilations expose identical result type/references and both evaluations return equal values
