use crate::ddl::quote_ident;
use dadl_data::{DataError, QueryPolicy};
use dadl_expressions::ast::{BinaryOp, Expr, LiteralValue, UnaryOp};
use dadl_expressions::{ExpressionEngine, ValueType};
use dadl_model::{ApplicationModel, FieldType};

const BASE_ALIAS: &str = "__base";

pub fn translate_policy(
    model: &ApplicationModel,
    schema: &str,
    entity: &str,
    policy: &QueryPolicy,
    params: &mut Vec<Option<String>>,
) -> Result<String, DataError> {
    let environment =
        dadl_data::policy_environment(model, entity).ok_or_else(|| DataError::InvalidQuery {
            message: format!("missing policy expression environment for `{entity}`"),
        })?;
    let compiled =
        ExpressionEngine::compile(&policy.expression, &environment).map_err(|error| {
            DataError::InvalidQuery {
                message: format!("invalid query policy expression: {error}"),
            }
        })?;
    if *compiled.result_type() != ValueType::Boolean {
        return Err(DataError::InvalidQuery {
            message: "query policy expression must evaluate to boolean".to_string(),
        });
    }
    let mut translator = SqlTranslator::new(
        model,
        schema,
        params,
        policy.actor_id.map(|id| id.to_string()),
        policy.actor_role.clone(),
    );
    translator.translate_ast(compiled.ast(), entity, BASE_ALIAS)
}

pub fn translate_computed_field(
    model: &ApplicationModel,
    schema: &str,
    entity: &str,
    field: &str,
    params: &mut Vec<Option<String>>,
) -> Result<String, DataError> {
    let mut translator = SqlTranslator::new(model, schema, params, None, None);
    translator.translate_computed(entity, field, BASE_ALIAS)
}

struct SqlTranslator<'a> {
    model: &'a ApplicationModel,
    schema: &'a str,
    params: &'a mut Vec<Option<String>>,
    actor_id: Option<String>,
    actor_role: Option<String>,
    alias_counter: usize,
    computed_stack: Vec<(String, String)>,
}

impl<'a> SqlTranslator<'a> {
    fn new(
        model: &'a ApplicationModel,
        schema: &'a str,
        params: &'a mut Vec<Option<String>>,
        actor_id: Option<String>,
        actor_role: Option<String>,
    ) -> Self {
        Self {
            model,
            schema,
            params,
            actor_id,
            actor_role,
            alias_counter: 0,
            computed_stack: Vec::new(),
        }
    }

    fn next_alias(&mut self) -> String {
        self.alias_counter += 1;
        format!("d{}", self.alias_counter)
    }

    fn push_text_param(&mut self, value: Option<String>) -> String {
        self.params.push(value);
        format!("${}::text", self.params.len())
    }

    fn invalid(message: impl Into<String>) -> DataError {
        DataError::InvalidQuery {
            message: message.into(),
        }
    }

    fn translate_ast(
        &mut self,
        expr: &Expr,
        entity: &str,
        alias: &str,
    ) -> Result<String, DataError> {
        match expr {
            Expr::Literal { value, .. } => Ok(match value {
                LiteralValue::Null => "NULL".to_string(),
                LiteralValue::Boolean(value) => if *value { "TRUE" } else { "FALSE" }.to_string(),
                LiteralValue::Integer(value) => format!("{value}::bigint"),
                LiteralValue::Decimal(value) => format!("{value}::numeric"),
                LiteralValue::String(value) => self.push_text_param(Some(value.clone())),
            }),
            Expr::Path { segments, .. } => self.translate_path(segments, entity, alias),
            Expr::Unary { op, operand, .. } => {
                let operand = self.translate_ast(operand, entity, alias)?;
                Ok(match op {
                    UnaryOp::Neg => format!("(-({operand}))"),
                    UnaryOp::Not => format!("(NOT ({operand}))"),
                })
            }
            Expr::Binary {
                op, left, right, ..
            } => {
                let left = self.translate_ast(left, entity, alias)?;
                let right = self.translate_ast(right, entity, alias)?;
                Ok(match op {
                    BinaryOp::Add => format!("({left} + {right})"),
                    BinaryOp::Sub => format!("({left} - {right})"),
                    BinaryOp::Mul => format!("({left} * {right})"),
                    BinaryOp::Div => {
                        format!("((({left})::numeric) / (({right})::numeric))")
                    }
                    BinaryOp::Rem => format!("({left} % {right})"),
                    BinaryOp::Eq => format!("({left} IS NOT DISTINCT FROM {right})"),
                    BinaryOp::Ne => format!("({left} IS DISTINCT FROM {right})"),
                    BinaryOp::Lt => format!("({left} < {right})"),
                    BinaryOp::Lte => format!("({left} <= {right})"),
                    BinaryOp::Gt => format!("({left} > {right})"),
                    BinaryOp::Gte => format!("({left} >= {right})"),
                    BinaryOp::And => format!("({left} AND {right})"),
                    BinaryOp::Or => format!("({left} OR {right})"),
                })
            }
            Expr::Conditional {
                condition,
                then_branch,
                else_branch,
                ..
            } => {
                let condition = self.translate_ast(condition, entity, alias)?;
                let then_branch = self.translate_ast(then_branch, entity, alias)?;
                let else_branch = self.translate_ast(else_branch, entity, alias)?;
                Ok(format!(
                    "(CASE WHEN {condition} THEN {then_branch} ELSE {else_branch} END)"
                ))
            }
            Expr::Call { name, args, .. } => {
                if name == "coalesce" {
                    let args = args
                        .iter()
                        .map(|arg| self.translate_ast(arg, entity, alias))
                        .collect::<Result<Vec<_>, _>>()?;
                    return Ok(format!("COALESCE({})", args.join(", ")));
                }
                let args = args
                    .iter()
                    .map(|arg| self.translate_ast(arg, entity, alias))
                    .collect::<Result<Vec<_>, _>>()?;
                match name.as_str() {
                    "lower" => Ok(format!("lower({})", args[0])),
                    "upper" => Ok(format!("upper({})", args[0])),
                    "length" => Ok(format!("(char_length({})::bigint)", args[0])),
                    "concat" => Ok(format!("({})", args.join(" || "))),
                    "contains" => Ok(format!("(strpos({}, {}) > 0)", args[0], args[1])),
                    "startsWith" => Ok(format!("starts_with({}, {})", args[0], args[1])),
                    "endsWith" => Ok(format!(
                        "(right({}, char_length({})) = {})",
                        args[0], args[1], args[1]
                    )),
                    "abs" => Ok(format!("abs({})", args[0])),
                    _ => Err(Self::invalid(format!(
                        "unsupported expression function `{name}` in query pushdown"
                    ))),
                }
            }
        }
    }

    fn column(&self, alias: &str, field: &str) -> String {
        format!("{}.{}", quote_ident(alias), quote_ident(field))
    }

    fn translate_path(
        &mut self,
        segments: &[String],
        entity: &str,
        alias: &str,
    ) -> Result<String, DataError> {
        let Some(root) = segments.first() else {
            return Err(Self::invalid("empty expression path"));
        };
        if root == "actor" {
            return match segments.get(1).map(String::as_str) {
                Some("id") if segments.len() == 2 => {
                    Ok(self.push_text_param(self.actor_id.clone()))
                }
                Some("role") if segments.len() == 2 => {
                    Ok(self.push_text_param(self.actor_role.clone()))
                }
                _ => Err(Self::invalid("unsupported actor path in query expression")),
            };
        }
        if root == "record_id" && segments.len() == 1 {
            return Ok(format!("{}::text", self.column(alias, "_id")));
        }
        let field = self
            .model
            .entities
            .get(entity)
            .and_then(|entity_model| entity_model.fields.get(root))
            .cloned()
            .ok_or_else(|| Self::invalid(format!("unknown query expression path `{root}`")))?;
        if field.is_computed() {
            if segments.len() != 1 {
                return Err(Self::invalid(format!(
                    "cannot access nested field on computed field `{root}`"
                )));
            }
            if field.is_materialized_computed() {
                return Ok(self.column(alias, root));
            }
            return self.translate_computed(entity, root, alias);
        }
        if field.field_type != FieldType::Reference {
            if segments.len() != 1 {
                return Err(Self::invalid(format!(
                    "cannot access field on scalar field `{root}`"
                )));
            }
            return Ok(self.column(alias, root));
        }
        match segments.get(1).map(String::as_str) {
            None => Ok(format!("{}::text", self.column(alias, root))),
            Some("id") if segments.len() == 2 => Ok(format!("{}::text", self.column(alias, root))),
            Some(_) => {
                let target = field.target.as_deref().ok_or_else(|| {
                    Self::invalid(format!("reference field `{root}` has no target"))
                })?;
                let inner_alias = self.next_alias();
                let inner_expr = self.translate_path(&segments[1..], target, &inner_alias)?;
                let table = format!("{}.{}", quote_ident(self.schema), quote_ident(target));
                Ok(format!(
                    "(SELECT {} FROM {table} AS {} WHERE {} = {})",
                    inner_expr,
                    quote_ident(&inner_alias),
                    self.column(&inner_alias, "_id"),
                    self.column(alias, root),
                ))
            }
        }
    }

    fn translate_computed(
        &mut self,
        entity: &str,
        field: &str,
        alias: &str,
    ) -> Result<String, DataError> {
        if self
            .computed_stack
            .iter()
            .any(|(current_entity, current_field)| {
                current_entity == entity && current_field == field
            })
        {
            return Err(Self::invalid(format!(
                "cyclic computed field reference `{entity}.{field}`"
            )));
        }
        let field_model = self
            .model
            .entities
            .get(entity)
            .and_then(|entity_model| entity_model.fields.get(field))
            .cloned()
            .ok_or_else(|| Self::invalid(format!("unknown computed field `{entity}.{field}`")))?;
        if field_model.is_materialized_computed() {
            return Ok(self.column(alias, field));
        }
        let source = field_model
            .computed
            .as_deref()
            .ok_or_else(|| Self::invalid(format!("field `{entity}.{field}` is not computed")))?;
        let environment = dadl_data::computed_environment(self.model, entity)
            .ok_or_else(|| Self::invalid(format!("missing computed environment for `{entity}`")))?;
        let compiled = ExpressionEngine::compile(source, &environment).map_err(|error| {
            Self::invalid(format!(
                "invalid computed expression for `{entity}.{field}`: {error}"
            ))
        })?;
        self.computed_stack
            .push((entity.to_string(), field.to_string()));
        let result = self.translate_ast(compiled.ast(), entity, alias);
        self.computed_stack.pop();
        result
    }
}

pub fn base_alias() -> &'static str {
    BASE_ALIAS
}
