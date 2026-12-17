use dadl_expressions::{
    CompileError, Decimal, EvalError, EvaluationContext, ExprValue, ExpressionEngine,
    TypeEnvironment, ValueType,
};
use std::collections::BTreeMap;
use std::str::FromStr;

type ErrorPredicate = fn(&CompileError) -> bool;

fn object(fields: Vec<(&str, ValueType)>) -> ValueType {
    ValueType::Object(
        fields
            .into_iter()
            .map(|(name, value_type)| (name.to_string(), value_type))
            .collect(),
    )
}

fn expr_object(fields: Vec<(&str, ExprValue)>) -> ExprValue {
    ExprValue::Object(
        fields
            .into_iter()
            .map(|(name, value)| (name.to_string(), value))
            .collect(),
    )
}

fn environment() -> TypeEnvironment {
    TypeEnvironment::new()
        .with_var(
            "issue",
            object(vec![
                ("title", ValueType::String),
                ("priority", ValueType::Integer),
                ("budget", ValueType::Decimal),
                ("done", ValueType::Boolean),
                ("due", ValueType::Date),
                ("created", ValueType::Date),
                ("updated", ValueType::DateTime),
                (
                    "assignee",
                    object(vec![("role", object(vec![("name", ValueType::String)]))]),
                ),
            ]),
        )
        .with_var("count", ValueType::Integer)
}

fn context() -> EvaluationContext {
    EvaluationContext::new()
        .with_var(
            "issue",
            expr_object(vec![
                ("title", ExprValue::String("Fix Bug".to_string())),
                ("priority", ExprValue::Integer(3)),
                (
                    "budget",
                    ExprValue::Decimal(Decimal::from_str("12.50").unwrap()),
                ),
                ("done", ExprValue::Boolean(false)),
                ("due", ExprValue::Date("2026-12-17".to_string())),
                ("created", ExprValue::Date("2026-12-01".to_string())),
                (
                    "updated",
                    ExprValue::DateTime("2026-12-17T12:30:00Z".to_string()),
                ),
                (
                    "assignee",
                    expr_object(vec![(
                        "role",
                        expr_object(vec![("name", ExprValue::String("Editör".to_string()))]),
                    )]),
                ),
            ]),
        )
        .with_var("count", ExprValue::Integer(10))
}

fn compile(source: &str) -> dadl_expressions::CompiledExpression {
    ExpressionEngine::compile(source, &environment()).expect("expression compiles")
}

fn evaluate(source: &str) -> ExprValue {
    compile(source)
        .evaluate(&context())
        .expect("expression evaluates")
}

fn parse_error(source: &str) -> CompileError {
    ExpressionEngine::compile(source, &environment()).expect_err("expression should fail")
}

#[test]
fn valid_compound_expression_parses_and_evaluates() {
    let source = r#"
        issue.priority >= 2 && !issue.done
            ? concat(upper(issue.assignee.role.name), " - ", lower(issue.title))
            : "skip"
    "#;
    let compiled = compile(source);
    assert_eq!(compiled.result_type(), &ValueType::String);
    assert_eq!(
        compiled.evaluate(&context()).unwrap(),
        ExprValue::String("EDITÖR - fix bug".to_string())
    );

    // Precedence: multiplication, addition, comparison, logical, conditional.
    assert_eq!(
        evaluate("1 + 2 * 3 == 7 && 4 / 2 == 2 ? 10 : 0"),
        ExprValue::Integer(10)
    );
}

#[test]
fn invalid_syntax_reports_position() {
    for source in ["\"unterminated", "1 +", "(1 + 2", "1 ? 2", "1 = 2", "1 + @"] {
        let error = parse_error(source);
        match error {
            CompileError::Parse { position, message } => {
                assert!(position <= source.len(), "position {position} out of range");
                assert!(!message.is_empty());
            }
            other => panic!("expected Parse error for `{source}`, got {other:?}"),
        }
    }
}

#[test]
fn typed_compile_exposes_result_type_and_references() {
    let compiled =
        compile("issue.priority + issue.budget > 10 ? issue.assignee.role.name : issue.title");
    assert_eq!(compiled.result_type(), &ValueType::String);
    let expected: BTreeMap<&str, ()> = [
        ("issue.priority", ()),
        ("issue.budget", ()),
        ("issue.assignee.role.name", ()),
        ("issue.title", ()),
    ]
    .into_iter()
    .collect();
    let actual: BTreeMap<&str, ()> = compiled
        .references()
        .iter()
        .map(|reference| (reference.as_str(), ()))
        .collect();
    assert_eq!(actual, expected);

    let comparison = compile("issue.created < issue.due");
    assert_eq!(comparison.result_type(), &ValueType::Boolean);
    assert!(comparison.references().contains("issue.created"));
    assert!(comparison.references().contains("issue.due"));

    let numeric = compile("count + issue.budget");
    assert_eq!(numeric.result_type(), &ValueType::Decimal);
    assert_eq!(compile("count + 1").result_type(), &ValueType::Integer);
    assert_eq!(compile("count / 2").result_type(), &ValueType::Decimal);
}

#[test]
fn type_errors_are_rejected_with_positions() {
    let cases: Vec<(&str, ErrorPredicate)> = vec![
        ("missing + 1", |error| {
            matches!(error, CompileError::UnknownPath { .. })
        }),
        ("issue.ghost == 1", |error| {
            matches!(error, CompileError::UnknownPath { .. })
        }),
        ("issue.title.length", |error| {
            matches!(error, CompileError::UnknownPath { .. })
        }),
        (
            "mystery(1)",
            |error| matches!(error, CompileError::UnknownFunction { name, .. } if name == "mystery"),
        ),
        ("lower(issue.title, issue.title)", |error| {
            matches!(error, CompileError::TypeError { .. })
        }),
        ("count + issue.title", |error| {
            matches!(error, CompileError::TypeError { .. })
        }),
        ("issue.done < true", |error| {
            matches!(error, CompileError::TypeError { .. })
        }),
        ("count > null", |error| {
            matches!(error, CompileError::TypeError { .. })
        }),
        ("issue.updated < issue.due", |error| {
            matches!(error, CompileError::TypeError { .. })
        }),
        ("true ? 1 : \"x\"", |error| {
            matches!(error, CompileError::TypeError { .. })
        }),
        ("coalesce(null, 1, \"x\")", |error| {
            matches!(error, CompileError::TypeError { .. })
        }),
    ];
    for (source, predicate) in cases {
        let error = parse_error(source);
        assert!(
            predicate(&error),
            "unexpected error for `{source}`: {error:?}"
        );
        if let CompileError::UnknownFunction { .. } = error {
            continue;
        }
        let position = match &error {
            CompileError::Parse { position, .. }
            | CompileError::UnknownPath { position, .. }
            | CompileError::TypeError { position, .. } => *position,
            CompileError::UnknownFunction { position, .. } => *position,
        };
        assert!(position <= source.len());
    }
}

#[test]
fn short_circuit_and_lazy_conditional() {
    assert_eq!(evaluate("false && (1 / 0 == 0)"), ExprValue::Boolean(false));
    assert_eq!(evaluate("true || (1 % 0 == 0)"), ExprValue::Boolean(true));
    assert_eq!(evaluate("true ? 1 : (1 % 0)"), ExprValue::Integer(1));
    assert_eq!(evaluate("false ? (1 % 0) : 2"), ExprValue::Integer(2));
}

#[test]
fn arithmetic_errors_and_decimal_precision() {
    assert_eq!(evaluate("0.1 + 0.2 == 0.3"), ExprValue::Boolean(true));
    assert_eq!(
        evaluate("5 / 2"),
        ExprValue::Decimal(Decimal::from_str("2.5").unwrap())
    );
    assert_eq!(evaluate("5 % 2"), ExprValue::Integer(1));
    assert_eq!(evaluate("-count + 3"), ExprValue::Integer(-7));
    assert_eq!(
        evaluate("issue.budget * 2"),
        ExprValue::Decimal(Decimal::from_str("25.00").unwrap())
    );

    let overflow = compile("9223372036854775807 + 1")
        .evaluate(&context())
        .unwrap_err();
    assert_eq!(overflow, EvalError::Overflow);
    let divide_zero = compile("1 / 0").evaluate(&context()).unwrap_err();
    assert_eq!(divide_zero, EvalError::DivisionByZero);
    let modulo_zero = compile("5 % 0").evaluate(&context()).unwrap_err();
    assert_eq!(modulo_zero, EvalError::DivisionByZero);
}

#[test]
fn path_lookup_and_null_comparisons() {
    assert_eq!(
        evaluate("issue.assignee == null"),
        ExprValue::Boolean(false)
    );
    assert_eq!(evaluate("null == null"), ExprValue::Boolean(true));
    assert_eq!(evaluate("null != 1"), ExprValue::Boolean(true));

    let nullable_env = TypeEnvironment::new().with_var(
        "issue",
        object(vec![
            ("assignee", object(vec![("name", ValueType::String)])),
            ("title", ValueType::String),
            ("priority", ValueType::Integer),
        ]),
    );
    let nullable_context = EvaluationContext::new().with_var(
        "issue",
        ExprValue::Object(BTreeMap::from([
            ("assignee".to_string(), ExprValue::Null),
            ("title".to_string(), ExprValue::String("x".to_string())),
            ("priority".to_string(), ExprValue::Null),
        ])),
    );
    let compiled = ExpressionEngine::compile("issue.assignee == null", &nullable_env).unwrap();
    assert_eq!(
        compiled.evaluate(&nullable_context).unwrap(),
        ExprValue::Boolean(true)
    );

    let missing_runtime_field =
        ExpressionEngine::compile("issue.title == \"x\"", &nullable_env).unwrap();
    let missing_context = EvaluationContext::new().with_var(
        "issue",
        ExprValue::Object(BTreeMap::from([("assignee".to_string(), ExprValue::Null)])),
    );
    assert_eq!(
        missing_runtime_field
            .evaluate(&missing_context)
            .unwrap_err(),
        EvalError::UnknownPath {
            path: "issue.title".to_string()
        }
    );

    let null_operand = ExpressionEngine::compile("issue.priority + 1", &nullable_env).unwrap();
    assert!(matches!(
        null_operand.evaluate(&nullable_context).unwrap_err(),
        EvalError::NullOperand { .. }
    ));
}

#[test]
fn string_builtins_evaluate() {
    assert_eq!(
        evaluate("lower(\"AbC\")"),
        ExprValue::String("abc".to_string())
    );
    assert_eq!(
        evaluate("upper(\"AbC\")"),
        ExprValue::String("ABC".to_string())
    );
    assert_eq!(evaluate("length(\"hello\")"), ExprValue::Integer(5));
    assert_eq!(evaluate("length(\"ёж\")"), ExprValue::Integer(2));
    assert_eq!(
        evaluate("concat(\"a\", \"-\", \"b\")"),
        ExprValue::String("a-b".to_string())
    );
    assert_eq!(
        evaluate("contains(\"hello\", \"ell\")"),
        ExprValue::Boolean(true)
    );
    assert_eq!(
        evaluate("startsWith(\"hello\", \"he\")"),
        ExprValue::Boolean(true)
    );
    assert_eq!(
        evaluate("endsWith(\"hello\", \"lo\")"),
        ExprValue::Boolean(true)
    );
    assert_eq!(
        compile("concat(\"a\", \"b\")").result_type(),
        &ValueType::String
    );
}

#[test]
fn numeric_and_coalesce_builtins_evaluate() {
    assert_eq!(evaluate("abs(-5)"), ExprValue::Integer(5));
    assert_eq!(
        evaluate("abs(-1.50)"),
        ExprValue::Decimal(Decimal::from_str("1.50").unwrap())
    );
    assert_eq!(compile("abs(count)").result_type(), &ValueType::Integer);
    assert_eq!(
        compile("abs(issue.budget)").result_type(),
        &ValueType::Decimal
    );

    assert_eq!(
        evaluate("coalesce(null, \"x\", \"y\")"),
        ExprValue::String("x".to_string())
    );
    assert_eq!(evaluate("coalesce(null, null)"), ExprValue::Null);
    let coalesce_context = EvaluationContext::new()
        .with_var("first", ExprValue::Null)
        .with_var("second", ExprValue::Integer(7));
    let coalesce_env = TypeEnvironment::new()
        .with_var("first", ValueType::Integer)
        .with_var("second", ValueType::Integer);
    let compiled = ExpressionEngine::compile("coalesce(first, second, 9)", &coalesce_env).unwrap();
    assert_eq!(compiled.result_type(), &ValueType::Integer);
    assert_eq!(
        compiled.evaluate(&coalesce_context).unwrap(),
        ExprValue::Integer(7)
    );

    let min_context = EvaluationContext::new().with_var("min_int", ExprValue::Integer(i64::MIN));
    let min_env = TypeEnvironment::new().with_var("min_int", ValueType::Integer);
    let error = ExpressionEngine::compile("abs(min_int)", &min_env)
        .unwrap()
        .evaluate(&min_context)
        .unwrap_err();
    assert_eq!(error, EvalError::Overflow);
}

#[test]
fn repeated_compile_and_evaluate_is_deterministic() {
    let source = "issue.priority >= 2 ? concat(lower(issue.title), \"!\") : issue.title";
    let first = compile(source);
    let second = compile(source);
    assert_eq!(first.result_type(), second.result_type());
    assert_eq!(first.references(), second.references());
    let context = context();
    let first_value = first.evaluate(&context).unwrap();
    let second_value = second.evaluate(&context).unwrap();
    assert_eq!(first_value, second_value);
    assert_eq!(first_value, ExprValue::String("fix bug!".to_string()));
}
