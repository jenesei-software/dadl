use crate::ast::{BinaryOp, Expr, LiteralValue, UnaryOp};
use crate::env::{EvaluationContext, TypeEnvironment};
use crate::error::{CompileError, EvalError};
use crate::eval::evaluate_expr;
use crate::parser::parse;
use crate::value::{ExprValue, ValueType};
use std::collections::BTreeSet;

/// Typed, compiled expression ready for deterministic evaluation.
#[derive(Debug, Clone)]
pub struct CompiledExpression {
    pub(crate) expr: Expr,
    result_type: ValueType,
    references: BTreeSet<String>,
}

impl CompiledExpression {
    pub fn ast(&self) -> &Expr {
        &self.expr
    }

    pub fn result_type(&self) -> &ValueType {
        &self.result_type
    }

    pub fn references(&self) -> &BTreeSet<String> {
        &self.references
    }

    pub fn evaluate(&self, context: &EvaluationContext) -> Result<ExprValue, EvalError> {
        evaluate_expr(&self.expr, context)
    }
}

/// Entry point for compiling DADL expressions.
pub struct ExpressionEngine;

impl ExpressionEngine {
    pub fn compile(
        source: &str,
        environment: &TypeEnvironment,
    ) -> Result<CompiledExpression, CompileError> {
        let expr = parse(source)?;
        let mut references = BTreeSet::new();
        let result_type = check_expr(&expr, environment, &mut references)?;
        Ok(CompiledExpression {
            expr,
            result_type,
            references,
        })
    }
}

fn type_error(position: usize, message: impl Into<String>) -> CompileError {
    CompileError::TypeError {
        position,
        message: message.into(),
    }
}

fn check_expr(
    expr: &Expr,
    environment: &TypeEnvironment,
    references: &mut BTreeSet<String>,
) -> Result<ValueType, CompileError> {
    match expr {
        Expr::Literal { value, .. } => Ok(match value {
            LiteralValue::Null => ValueType::Null,
            LiteralValue::Boolean(_) => ValueType::Boolean,
            LiteralValue::Integer(_) => ValueType::Integer,
            LiteralValue::Decimal(_) => ValueType::Decimal,
            LiteralValue::String(_) => ValueType::String,
        }),
        Expr::Path { segments, position } => {
            check_path(segments, *position, environment, references)
        }
        Expr::Unary {
            op,
            operand,
            position,
        } => {
            let operand_type = check_expr(operand, environment, references)?;
            match op {
                UnaryOp::Neg => match operand_type {
                    ValueType::Integer => Ok(ValueType::Integer),
                    ValueType::Decimal => Ok(ValueType::Decimal),
                    other => Err(type_error(
                        *position,
                        format!("unary `-` requires numeric operand, got {}", other.name()),
                    )),
                },
                UnaryOp::Not => match operand_type {
                    ValueType::Boolean => Ok(ValueType::Boolean),
                    other => Err(type_error(
                        *position,
                        format!("unary `!` requires boolean operand, got {}", other.name()),
                    )),
                },
            }
        }
        Expr::Binary {
            op,
            left,
            right,
            position,
        } => {
            let left_type = check_expr(left, environment, references)?;
            let right_type = check_expr(right, environment, references)?;
            check_binary(*op, &left_type, &right_type, *position)
        }
        Expr::Conditional {
            condition,
            then_branch,
            else_branch,
            position,
        } => {
            let condition_type = check_expr(condition, environment, references)?;
            if condition_type != ValueType::Boolean {
                return Err(type_error(
                    *position,
                    format!(
                        "conditional condition must be boolean, got {}",
                        condition_type.name()
                    ),
                ));
            }
            let then_type = check_expr(then_branch, environment, references)?;
            let else_type = check_expr(else_branch, environment, references)?;
            unify_types(&then_type, &else_type, *position, "conditional branches")
        }
        Expr::Call {
            name,
            args,
            position,
        } => check_call(name, args, *position, environment, references),
    }
}

fn check_path(
    segments: &[String],
    position: usize,
    environment: &TypeEnvironment,
    references: &mut BTreeSet<String>,
) -> Result<ValueType, CompileError> {
    let full_path = segments.join(".");
    let Some(mut current) = environment.get(&segments[0]) else {
        return Err(CompileError::UnknownPath {
            position,
            path: full_path,
            message: format!("unknown identifier `{}`", segments[0]),
        });
    };
    for segment in &segments[1..] {
        match current {
            ValueType::Object(fields) => match fields.get(segment) {
                Some(field_type) => current = field_type,
                None => {
                    return Err(CompileError::UnknownPath {
                        position,
                        path: full_path,
                        message: format!("unknown field `{segment}`"),
                    });
                }
            },
            other => {
                return Err(CompileError::UnknownPath {
                    position,
                    path: full_path,
                    message: format!("cannot access field `{segment}` on {}", other.name()),
                });
            }
        }
    }
    references.insert(full_path);
    Ok(current.clone())
}

fn check_binary(
    op: BinaryOp,
    left: &ValueType,
    right: &ValueType,
    position: usize,
) -> Result<ValueType, CompileError> {
    match op {
        BinaryOp::And | BinaryOp::Or => {
            if *left == ValueType::Boolean && *right == ValueType::Boolean {
                Ok(ValueType::Boolean)
            } else {
                Err(type_error(
                    position,
                    format!(
                        "logical operator requires booleans, got {} and {}",
                        left.name(),
                        right.name()
                    ),
                ))
            }
        }
        BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul => {
            if left.is_numeric() && right.is_numeric() {
                if *left == ValueType::Integer && *right == ValueType::Integer {
                    Ok(ValueType::Integer)
                } else {
                    Ok(ValueType::Decimal)
                }
            } else {
                Err(type_error(
                    position,
                    format!(
                        "arithmetic operator requires numbers, got {} and {}",
                        left.name(),
                        right.name()
                    ),
                ))
            }
        }
        BinaryOp::Div => {
            if left.is_numeric() && right.is_numeric() {
                Ok(ValueType::Decimal)
            } else {
                Err(type_error(
                    position,
                    format!(
                        "division requires numbers, got {} and {}",
                        left.name(),
                        right.name()
                    ),
                ))
            }
        }
        BinaryOp::Rem => {
            if *left == ValueType::Integer && *right == ValueType::Integer {
                Ok(ValueType::Integer)
            } else {
                Err(type_error(
                    position,
                    format!(
                        "modulo requires integers, got {} and {}",
                        left.name(),
                        right.name()
                    ),
                ))
            }
        }
        BinaryOp::Eq | BinaryOp::Ne => {
            if is_comparable(left, right) {
                Ok(ValueType::Boolean)
            } else {
                Err(type_error(
                    position,
                    format!("cannot compare {} and {}", left.name(), right.name()),
                ))
            }
        }
        BinaryOp::Lt | BinaryOp::Lte | BinaryOp::Gt | BinaryOp::Gte => {
            if left.is_ordered()
                && right.is_ordered()
                && (left == right || (left.is_numeric() && right.is_numeric()))
            {
                Ok(ValueType::Boolean)
            } else {
                Err(type_error(
                    position,
                    format!(
                        "ordering comparison requires compatible ordered types, got {} and {}",
                        left.name(),
                        right.name()
                    ),
                ))
            }
        }
    }
}

fn is_comparable(left: &ValueType, right: &ValueType) -> bool {
    if matches!(left, ValueType::Null) || matches!(right, ValueType::Null) {
        return true;
    }
    if matches!(left, ValueType::Object(_)) || matches!(right, ValueType::Object(_)) {
        return false;
    }
    left == right || (left.is_numeric() && right.is_numeric())
}

fn unify_types(
    left: &ValueType,
    right: &ValueType,
    position: usize,
    context: &str,
) -> Result<ValueType, CompileError> {
    if left == right {
        return Ok(left.clone());
    }
    if matches!(left, ValueType::Null) {
        return Ok(right.clone());
    }
    if matches!(right, ValueType::Null) {
        return Ok(left.clone());
    }
    Err(type_error(
        position,
        format!(
            "incompatible types in {context}: {} and {}",
            left.name(),
            right.name()
        ),
    ))
}

fn check_call(
    name: &str,
    args: &[Expr],
    position: usize,
    environment: &TypeEnvironment,
    references: &mut BTreeSet<String>,
) -> Result<ValueType, CompileError> {
    let mut argument_types = Vec::with_capacity(args.len());
    for arg in args {
        argument_types.push(check_expr(arg, environment, references)?);
    }
    match name {
        "lower" | "upper" => {
            expect_arity(name, &argument_types, 1, position)?;
            expect_string_arg(name, &argument_types[0], position)?;
            Ok(ValueType::String)
        }
        "length" => {
            expect_arity(name, &argument_types, 1, position)?;
            expect_string_arg(name, &argument_types[0], position)?;
            Ok(ValueType::Integer)
        }
        "concat" => {
            if argument_types.is_empty() {
                return Err(type_error(
                    position,
                    "`concat` requires at least one argument",
                ));
            }
            for (index, argument) in argument_types.iter().enumerate() {
                expect_string_arg(name, argument, position).map_err(|_| {
                    type_error(
                        position,
                        format!(
                            "`concat` argument {} must be string, got {}",
                            index + 1,
                            argument.name()
                        ),
                    )
                })?;
            }
            Ok(ValueType::String)
        }
        "contains" | "startsWith" | "endsWith" => {
            expect_arity(name, &argument_types, 2, position)?;
            expect_string_arg(name, &argument_types[0], position)?;
            expect_string_arg(name, &argument_types[1], position)?;
            Ok(ValueType::Boolean)
        }
        "abs" => {
            expect_arity(name, &argument_types, 1, position)?;
            match &argument_types[0] {
                ValueType::Integer => Ok(ValueType::Integer),
                ValueType::Decimal => Ok(ValueType::Decimal),
                other => Err(type_error(
                    position,
                    format!("`abs` requires a number, got {}", other.name()),
                )),
            }
        }
        "coalesce" => {
            if argument_types.len() < 2 {
                return Err(type_error(
                    position,
                    "`coalesce` requires at least two arguments",
                ));
            }
            let mut unified = ValueType::Null;
            for argument in &argument_types {
                if matches!(argument, ValueType::Null) {
                    continue;
                }
                unified = if matches!(unified, ValueType::Null) {
                    argument.clone()
                } else {
                    unify_types(&unified, argument, position, "coalesce arguments")?
                };
            }
            Ok(unified)
        }
        _ => Err(CompileError::UnknownFunction {
            position,
            name: name.to_string(),
        }),
    }
}

fn expect_arity(
    name: &str,
    arguments: &[ValueType],
    expected: usize,
    position: usize,
) -> Result<(), CompileError> {
    if arguments.len() == expected {
        Ok(())
    } else {
        Err(type_error(
            position,
            format!(
                "`{name}` expects {expected} argument(s), got {}",
                arguments.len()
            ),
        ))
    }
}

fn expect_string_arg(
    name: &str,
    argument: &ValueType,
    position: usize,
) -> Result<(), CompileError> {
    if *argument == ValueType::String {
        Ok(())
    } else {
        Err(type_error(
            position,
            format!(
                "`{name}` requires string arguments, got {}",
                argument.name()
            ),
        ))
    }
}
