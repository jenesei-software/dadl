use crate::ast::{BinaryOp, Expr, LiteralValue, UnaryOp};
use crate::env::EvaluationContext;
use crate::error::EvalError;
use crate::value::ExprValue;
use rust_decimal::Decimal;
use std::cmp::Ordering;

pub(crate) fn evaluate_expr(
    expr: &Expr,
    context: &EvaluationContext,
) -> Result<ExprValue, EvalError> {
    match expr {
        Expr::Literal { value, .. } => Ok(match value {
            LiteralValue::Null => ExprValue::Null,
            LiteralValue::Boolean(value) => ExprValue::Boolean(*value),
            LiteralValue::Integer(value) => ExprValue::Integer(*value),
            LiteralValue::Decimal(value) => ExprValue::Decimal(*value),
            LiteralValue::String(value) => ExprValue::String(value.clone()),
        }),
        Expr::Path { segments, .. } => resolve_path(segments, context),
        Expr::Unary { op, operand, .. } => {
            let value = evaluate_expr(operand, context)?;
            match op {
                UnaryOp::Neg => match value {
                    ExprValue::Null => Err(null_operand("unary `-`")),
                    ExprValue::Integer(value) => value
                        .checked_neg()
                        .map(ExprValue::Integer)
                        .ok_or(EvalError::Overflow),
                    ExprValue::Decimal(value) => Decimal::ZERO
                        .checked_sub(value)
                        .map(ExprValue::Decimal)
                        .ok_or(EvalError::Overflow),
                    other => Err(type_mismatch(format!(
                        "unary `-` cannot apply to {}",
                        other.type_name()
                    ))),
                },
                UnaryOp::Not => match value {
                    ExprValue::Null => Err(null_operand("unary `!`")),
                    ExprValue::Boolean(value) => Ok(ExprValue::Boolean(!value)),
                    other => Err(type_mismatch(format!(
                        "unary `!` cannot apply to {}",
                        other.type_name()
                    ))),
                },
            }
        }
        Expr::Binary {
            op: BinaryOp::And,
            left,
            right,
            ..
        } => {
            let left_value = eval_bool(left, context, "`&&`")?;
            if !left_value {
                return Ok(ExprValue::Boolean(false));
            }
            let right_value = eval_bool(right, context, "`&&`")?;
            Ok(ExprValue::Boolean(right_value))
        }
        Expr::Binary {
            op: BinaryOp::Or,
            left,
            right,
            ..
        } => {
            let left_value = eval_bool(left, context, "`||`")?;
            if left_value {
                return Ok(ExprValue::Boolean(true));
            }
            let right_value = eval_bool(right, context, "`||`")?;
            Ok(ExprValue::Boolean(right_value))
        }
        Expr::Binary {
            op,
            left,
            right,
            position: _,
        } => {
            let left_value = evaluate_expr(left, context)?;
            let right_value = evaluate_expr(right, context)?;
            evaluate_binary(*op, left_value, right_value)
        }
        Expr::Conditional {
            condition,
            then_branch,
            else_branch,
            ..
        } => {
            let condition_value = eval_bool(condition, context, "conditional")?;
            if condition_value {
                evaluate_expr(then_branch, context)
            } else {
                evaluate_expr(else_branch, context)
            }
        }
        Expr::Call { name, args, .. } => evaluate_call(name, args, context),
    }
}

fn null_operand(operation: &str) -> EvalError {
    EvalError::NullOperand {
        message: format!("{operation} does not accept null"),
    }
}

fn type_mismatch(message: impl Into<String>) -> EvalError {
    EvalError::TypeMismatch {
        message: message.into(),
    }
}

fn resolve_path(segments: &[String], context: &EvaluationContext) -> Result<ExprValue, EvalError> {
    let full_path = segments.join(".");
    let root = context
        .get(&segments[0])
        .cloned()
        .ok_or_else(|| EvalError::UnknownPath {
            path: full_path.clone(),
        })?;
    let mut current = root;
    for segment in &segments[1..] {
        match current {
            ExprValue::Object(mut fields) => {
                let Some(next) = fields.remove(segment) else {
                    return Err(EvalError::UnknownPath { path: full_path });
                };
                current = next;
            }
            _ => return Err(EvalError::UnknownPath { path: full_path }),
        }
    }
    Ok(current)
}

fn eval_bool(expr: &Expr, context: &EvaluationContext, operation: &str) -> Result<bool, EvalError> {
    match evaluate_expr(expr, context)? {
        ExprValue::Boolean(value) => Ok(value),
        ExprValue::Null => Err(null_operand(operation)),
        other => Err(type_mismatch(format!(
            "{operation} requires boolean, got {}",
            other.type_name()
        ))),
    }
}

fn to_decimal(value: &ExprValue) -> Option<Decimal> {
    match value {
        ExprValue::Integer(value) => Some(Decimal::from(*value)),
        ExprValue::Decimal(value) => Some(*value),
        _ => None,
    }
}

fn evaluate_binary(
    op: BinaryOp,
    left: ExprValue,
    right: ExprValue,
) -> Result<ExprValue, EvalError> {
    match op {
        BinaryOp::Eq | BinaryOp::Ne => {
            let equal = values_equal(&left, &right)?;
            Ok(ExprValue::Boolean(if op == BinaryOp::Eq {
                equal
            } else {
                !equal
            }))
        }
        BinaryOp::Lt | BinaryOp::Lte | BinaryOp::Gt | BinaryOp::Gte => {
            if matches!(left, ExprValue::Null) || matches!(right, ExprValue::Null) {
                return Err(null_operand("ordering comparison"));
            }
            let ordering = compare_values(&left, &right)?;
            let result = match op {
                BinaryOp::Lt => ordering == Ordering::Less,
                BinaryOp::Lte => ordering != Ordering::Greater,
                BinaryOp::Gt => ordering == Ordering::Greater,
                BinaryOp::Gte => ordering != Ordering::Less,
                _ => unreachable!(),
            };
            Ok(ExprValue::Boolean(result))
        }
        BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => {
            if matches!(left, ExprValue::Null) || matches!(right, ExprValue::Null) {
                return Err(null_operand("arithmetic"));
            }
            evaluate_arithmetic(op, &left, &right)
        }
        BinaryOp::And | BinaryOp::Or => unreachable!("logical operators short-circuit"),
    }
}

fn evaluate_arithmetic(
    op: BinaryOp,
    left: &ExprValue,
    right: &ExprValue,
) -> Result<ExprValue, EvalError> {
    match op {
        BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul => {
            if let (ExprValue::Integer(left), ExprValue::Integer(right)) = (left, right) {
                let result = match op {
                    BinaryOp::Add => left.checked_add(*right),
                    BinaryOp::Sub => left.checked_sub(*right),
                    BinaryOp::Mul => left.checked_mul(*right),
                    _ => unreachable!(),
                };
                return result.map(ExprValue::Integer).ok_or(EvalError::Overflow);
            }
            let (Some(left), Some(right)) = (to_decimal(left), to_decimal(right)) else {
                return Err(type_mismatch(format!(
                    "arithmetic cannot apply to {} and {}",
                    left.type_name(),
                    right.type_name()
                )));
            };
            let result = match op {
                BinaryOp::Add => left.checked_add(right),
                BinaryOp::Sub => left.checked_sub(right),
                BinaryOp::Mul => left.checked_mul(right),
                _ => unreachable!(),
            };
            result.map(ExprValue::Decimal).ok_or(EvalError::Overflow)
        }
        BinaryOp::Div => {
            let (Some(left), Some(right)) = (to_decimal(left), to_decimal(right)) else {
                return Err(type_mismatch(format!(
                    "division cannot apply to {} and {}",
                    left.type_name(),
                    right.type_name()
                )));
            };
            if right.is_zero() {
                return Err(EvalError::DivisionByZero);
            }
            left.checked_div(right)
                .map(ExprValue::Decimal)
                .ok_or(EvalError::Overflow)
        }
        BinaryOp::Rem => match (left, right) {
            (ExprValue::Integer(left), ExprValue::Integer(right)) => {
                if *right == 0 {
                    return Err(EvalError::DivisionByZero);
                }
                left.checked_rem(*right)
                    .map(ExprValue::Integer)
                    .ok_or(EvalError::Overflow)
            }
            _ => Err(type_mismatch(format!(
                "modulo cannot apply to {} and {}",
                left.type_name(),
                right.type_name()
            ))),
        },
        _ => unreachable!(),
    }
}

fn values_equal(left: &ExprValue, right: &ExprValue) -> Result<bool, EvalError> {
    if matches!(left, ExprValue::Null) || matches!(right, ExprValue::Null) {
        return Ok(matches!(left, ExprValue::Null) && matches!(right, ExprValue::Null));
    }
    match (left, right) {
        (ExprValue::Boolean(left), ExprValue::Boolean(right)) => Ok(left == right),
        (ExprValue::String(left), ExprValue::String(right)) => Ok(left == right),
        (ExprValue::Date(left), ExprValue::Date(right)) => Ok(left == right),
        (ExprValue::DateTime(left), ExprValue::DateTime(right)) => Ok(left == right),
        (ExprValue::Integer(left), ExprValue::Integer(right)) => Ok(left == right),
        (ExprValue::Decimal(left), ExprValue::Decimal(right)) => Ok(left == right),
        (ExprValue::Integer(_), ExprValue::Decimal(_))
        | (ExprValue::Decimal(_), ExprValue::Integer(_)) => {
            Ok(to_decimal(left) == to_decimal(right))
        }
        _ => Err(type_mismatch(format!(
            "cannot compare {} and {}",
            left.type_name(),
            right.type_name()
        ))),
    }
}

fn compare_values(left: &ExprValue, right: &ExprValue) -> Result<Ordering, EvalError> {
    match (left, right) {
        (ExprValue::Integer(left), ExprValue::Integer(right)) => Ok(left.cmp(right)),
        (ExprValue::Decimal(left), ExprValue::Decimal(right)) => Ok(left.cmp(right)),
        (ExprValue::Integer(_), ExprValue::Decimal(_))
        | (ExprValue::Decimal(_), ExprValue::Integer(_)) => Ok(to_decimal(left)
            .expect("checked numeric")
            .cmp(&to_decimal(right).expect("checked numeric"))),
        (ExprValue::String(left), ExprValue::String(right)) => Ok(left.cmp(right)),
        (ExprValue::Date(left), ExprValue::Date(right)) => Ok(left.cmp(right)),
        (ExprValue::DateTime(left), ExprValue::DateTime(right)) => Ok(left.cmp(right)),
        _ => Err(type_mismatch(format!(
            "cannot order {} and {}",
            left.type_name(),
            right.type_name()
        ))),
    }
}

fn evaluate_call(
    name: &str,
    args: &[Expr],
    context: &EvaluationContext,
) -> Result<ExprValue, EvalError> {
    if name == "coalesce" {
        for arg in args {
            let value = evaluate_expr(arg, context)?;
            if !matches!(value, ExprValue::Null) {
                return Ok(value);
            }
        }
        return Ok(ExprValue::Null);
    }

    let mut values = Vec::with_capacity(args.len());
    for arg in args {
        values.push(evaluate_expr(arg, context)?);
    }
    match name {
        "lower" | "upper" => {
            let text = expect_string(&values[0], name)?;
            let result = if name == "lower" {
                text.to_lowercase()
            } else {
                text.to_uppercase()
            };
            Ok(ExprValue::String(result))
        }
        "length" => {
            let text = expect_string(&values[0], name)?;
            let length = text.chars().count() as i64;
            Ok(ExprValue::Integer(length))
        }
        "concat" => {
            let mut result = String::new();
            for value in &values {
                result.push_str(expect_string(value, name)?);
            }
            Ok(ExprValue::String(result))
        }
        "contains" | "startsWith" | "endsWith" => {
            let haystack = expect_string(&values[0], name)?;
            let needle = expect_string(&values[1], name)?;
            let result = match name {
                "contains" => haystack.contains(needle),
                "startsWith" => haystack.starts_with(needle),
                "endsWith" => haystack.ends_with(needle),
                _ => unreachable!(),
            };
            Ok(ExprValue::Boolean(result))
        }
        "abs" => match &values[0] {
            ExprValue::Null => Err(null_operand("`abs`")),
            ExprValue::Integer(value) => value
                .checked_abs()
                .map(ExprValue::Integer)
                .ok_or(EvalError::Overflow),
            ExprValue::Decimal(value) => {
                if value.is_sign_negative() {
                    Decimal::ZERO
                        .checked_sub(*value)
                        .map(ExprValue::Decimal)
                        .ok_or(EvalError::Overflow)
                } else {
                    Ok(ExprValue::Decimal(*value))
                }
            }
            other => Err(type_mismatch(format!(
                "`abs` requires a number, got {}",
                other.type_name()
            ))),
        },
        _ => Err(type_mismatch(format!(
            "unknown function `{name}` reached evaluation"
        ))),
    }
}

fn expect_string<'a>(value: &'a ExprValue, name: &str) -> Result<&'a str, EvalError> {
    match value {
        ExprValue::Null => Err(null_operand(name)),
        ExprValue::String(value) => Ok(value),
        other => Err(type_mismatch(format!(
            "`{name}` requires strings, got {}",
            other.type_name()
        ))),
    }
}
