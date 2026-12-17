use dadl_dependencies::{ComputationState, DependencyError, DependencyGraph};
use dadl_expressions::{
    Decimal, EvalError, EvaluationContext, ExprValue, ExpressionEngine, TypeEnvironment, ValueType,
};
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

fn issue_type() -> ValueType {
    ValueType::Object(BTreeMap::from([
        ("price".to_string(), ValueType::Integer),
        ("quantity".to_string(), ValueType::Integer),
        ("discount".to_string(), ValueType::Integer),
        ("divisor".to_string(), ValueType::Integer),
        ("subtotal".to_string(), ValueType::Integer),
        ("total".to_string(), ValueType::Integer),
        ("doubled".to_string(), ValueType::Integer),
        ("ratio".to_string(), ValueType::Decimal),
    ]))
}

fn environment() -> TypeEnvironment {
    TypeEnvironment::new().with_var("issue", issue_type())
}

fn compile(source: &str) -> dadl_expressions::CompiledExpression {
    ExpressionEngine::compile(source, &environment()).expect("expression compiles")
}

fn full_graph() -> DependencyGraph {
    DependencyGraph::build(vec![
        (
            "issue.subtotal".to_string(),
            compile("issue.price * issue.quantity"),
        ),
        (
            "issue.total".to_string(),
            compile("issue.subtotal - issue.discount"),
        ),
        ("issue.doubled".to_string(), compile("issue.total * 2")),
        (
            "issue.ratio".to_string(),
            compile("issue.price / issue.divisor"),
        ),
    ])
    .expect("graph builds")
}

fn base_context(price: i64, quantity: i64, discount: i64, divisor: i64) -> EvaluationContext {
    EvaluationContext::new().with_var(
        "issue",
        ExprValue::Object(BTreeMap::from([
            ("price".to_string(), ExprValue::Integer(price)),
            ("quantity".to_string(), ExprValue::Integer(quantity)),
            ("discount".to_string(), ExprValue::Integer(discount)),
            ("divisor".to_string(), ExprValue::Integer(divisor)),
        ])),
    )
}

fn issue_value(context: &EvaluationContext, field: &str) -> ExprValue {
    match context.get("issue") {
        Some(ExprValue::Object(map)) => map.get(field).cloned().expect("field exists"),
        other => panic!("issue object missing: {other:?}"),
    }
}

#[test]
fn graph_classifies_dependencies_and_order_deterministically() {
    let graph = full_graph();
    let dependencies: BTreeSet<String> = graph.dependencies("issue.total").unwrap().clone();
    assert_eq!(dependencies, BTreeSet::from(["issue.subtotal".to_string()]));
    let dependents: BTreeSet<String> = graph.dependents("issue.subtotal").unwrap().clone();
    assert_eq!(dependents, BTreeSet::from(["issue.total".to_string()]));
    assert_eq!(
        graph.dependents("issue.total").unwrap(),
        &BTreeSet::from(["issue.doubled".to_string()])
    );
    assert_eq!(
        graph.external_inputs(),
        &BTreeSet::from([
            "issue.discount".to_string(),
            "issue.divisor".to_string(),
            "issue.price".to_string(),
            "issue.quantity".to_string(),
        ])
    );
    assert!(graph.contains_node("issue.subtotal"));
    assert!(!graph.contains_node("issue.missing"));
    assert_eq!(
        graph.evaluation_order(),
        &[
            "issue.ratio".to_string(),
            "issue.subtotal".to_string(),
            "issue.total".to_string(),
            "issue.doubled".to_string(),
        ]
    );

    let second = full_graph();
    assert_eq!(graph.evaluation_order(), second.evaluation_order());
    for node in graph.evaluation_order() {
        assert_eq!(graph.dependencies(node), second.dependencies(node));
        assert_eq!(graph.dependents(node), second.dependents(node));
    }
    assert_eq!(graph.external_inputs(), second.external_inputs());
}

#[test]
fn duplicate_node_is_rejected() {
    let env = TypeEnvironment::new().with_var("value", ValueType::Integer);
    let expression = ExpressionEngine::compile("value + 1", &env).unwrap();
    let error = DependencyGraph::build(vec![
        ("node".to_string(), expression.clone()),
        ("node".to_string(), expression),
    ])
    .unwrap_err();
    assert_eq!(
        error,
        DependencyError::DuplicateNode {
            node: "node".to_string()
        }
    );
}

#[test]
fn mutual_and_self_cycles_are_reported() {
    let env = TypeEnvironment::new()
        .with_var("a", ValueType::Integer)
        .with_var("b", ValueType::Integer);
    let error = DependencyGraph::build(vec![
        (
            "a".to_string(),
            ExpressionEngine::compile("b + 1", &env).unwrap(),
        ),
        (
            "b".to_string(),
            ExpressionEngine::compile("a + 1", &env).unwrap(),
        ),
    ])
    .unwrap_err();
    assert_eq!(
        error,
        DependencyError::Cycle {
            cycle: vec!["a".to_string(), "b".to_string(), "a".to_string()]
        }
    );

    let self_expression = ExpressionEngine::compile("a + 1", &env).unwrap();
    let error = DependencyGraph::build(vec![("a".to_string(), self_expression)]).unwrap_err();
    assert_eq!(
        error,
        DependencyError::Cycle {
            cycle: vec!["a".to_string(), "a".to_string()]
        }
    );
}

#[test]
fn compute_all_evaluates_nested_computed_paths() {
    let graph = full_graph();
    let context = base_context(10, 3, 5, 2);
    let state = graph.compute_all(&context).unwrap();
    assert_eq!(state.value("issue.subtotal"), Some(&ExprValue::Integer(30)));
    assert_eq!(state.value("issue.total"), Some(&ExprValue::Integer(25)));
    assert_eq!(state.value("issue.doubled"), Some(&ExprValue::Integer(50)));
    assert_eq!(
        state.value("issue.ratio"),
        Some(&ExprValue::Decimal(Decimal::from_str("5").unwrap()))
    );
    assert_eq!(state.computed_values().len(), 4);
    assert_eq!(state.base_context(), &context);

    let repeated = graph.compute_all(&context).unwrap();
    assert_eq!(state, repeated);
}

#[test]
fn compute_all_identifies_failing_node() {
    let graph = DependencyGraph::build(vec![(
        "issue.ratio".to_string(),
        compile("issue.price / issue.divisor"),
    )])
    .unwrap();
    let error = graph.compute_all(&base_context(10, 3, 5, 0)).unwrap_err();
    assert_eq!(
        error,
        DependencyError::Evaluation {
            node: "issue.ratio".to_string(),
            error: EvalError::DivisionByZero,
        }
    );
}

#[test]
fn recompute_updates_only_transitive_dependents() {
    let graph = full_graph();
    let mut state = graph.compute_all(&base_context(10, 3, 5, 2)).unwrap();
    let report = graph
        .recompute(
            &mut state,
            &[("issue.discount".to_string(), ExprValue::Integer(7))],
        )
        .unwrap();
    assert_eq!(
        report.recomputed,
        vec!["issue.total".to_string(), "issue.doubled".to_string()]
    );
    assert_eq!(
        report.skipped,
        vec!["issue.ratio".to_string(), "issue.subtotal".to_string()]
    );
    assert_eq!(state.value("issue.subtotal"), Some(&ExprValue::Integer(30)));
    assert_eq!(state.value("issue.total"), Some(&ExprValue::Integer(23)));
    assert_eq!(state.value("issue.doubled"), Some(&ExprValue::Integer(46)));
    assert_eq!(
        issue_value(state.base_context(), "discount"),
        ExprValue::Integer(7)
    );

    let report = graph
        .recompute(
            &mut state,
            &[("issue.price".to_string(), ExprValue::Integer(20))],
        )
        .unwrap();
    assert_eq!(
        report.recomputed,
        vec![
            "issue.ratio".to_string(),
            "issue.subtotal".to_string(),
            "issue.total".to_string(),
            "issue.doubled".to_string(),
        ]
    );
    assert!(report.skipped.is_empty());
    assert_eq!(
        state.value("issue.ratio"),
        Some(&ExprValue::Decimal(Decimal::from_str("10").unwrap()))
    );
    assert_eq!(state.value("issue.subtotal"), Some(&ExprValue::Integer(60)));
    assert_eq!(state.value("issue.total"), Some(&ExprValue::Integer(53)));
    assert_eq!(state.value("issue.doubled"), Some(&ExprValue::Integer(106)));
}

#[test]
fn prefix_update_invalidates_all_matching_inputs() {
    let graph = full_graph();
    let mut state = graph.compute_all(&base_context(10, 3, 5, 2)).unwrap();
    let new_issue = ExprValue::Object(BTreeMap::from([
        ("price".to_string(), ExprValue::Integer(20)),
        ("quantity".to_string(), ExprValue::Integer(5)),
        ("discount".to_string(), ExprValue::Integer(2)),
        ("divisor".to_string(), ExprValue::Integer(4)),
    ]));
    let report = graph
        .recompute(&mut state, &[("issue".to_string(), new_issue)])
        .unwrap();
    assert_eq!(
        report.recomputed,
        vec![
            "issue.ratio".to_string(),
            "issue.subtotal".to_string(),
            "issue.total".to_string(),
            "issue.doubled".to_string(),
        ]
    );
    assert!(report.skipped.is_empty());
    assert_eq!(
        state.value("issue.subtotal"),
        Some(&ExprValue::Integer(100))
    );
    assert_eq!(state.value("issue.total"), Some(&ExprValue::Integer(98)));
    assert_eq!(state.value("issue.doubled"), Some(&ExprValue::Integer(196)));
    assert_eq!(
        state.value("issue.ratio"),
        Some(&ExprValue::Decimal(Decimal::from_str("5").unwrap()))
    );
    assert_eq!(
        issue_value(state.base_context(), "quantity"),
        ExprValue::Integer(5)
    );
}

#[test]
fn unknown_input_preserves_state() {
    let graph = full_graph();
    let mut state: ComputationState = graph.compute_all(&base_context(10, 3, 5, 2)).unwrap();
    let snapshot = state.clone();
    let error = graph
        .recompute(
            &mut state,
            &[("issue.ghost".to_string(), ExprValue::Integer(1))],
        )
        .unwrap_err();
    assert_eq!(
        error,
        DependencyError::UnknownInput {
            input: "issue.ghost".to_string()
        }
    );
    assert_eq!(state, snapshot);
}

#[test]
fn failed_recompute_preserves_state() {
    let graph = full_graph();
    let mut state = graph.compute_all(&base_context(10, 3, 5, 2)).unwrap();
    let snapshot = state.clone();
    let error = graph
        .recompute(
            &mut state,
            &[("issue.divisor".to_string(), ExprValue::Integer(0))],
        )
        .unwrap_err();
    assert_eq!(
        error,
        DependencyError::Evaluation {
            node: "issue.ratio".to_string(),
            error: EvalError::DivisionByZero,
        }
    );
    assert_eq!(state, snapshot);
}
