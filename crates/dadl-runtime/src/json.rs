use crate::computed::expr_value_to_json;
use crate::error::ApiError;
use dadl_data::{
    ComparisonOperator, ConstraintKind, DataError, DataValue, Filter, PageRequest, Query, Record,
    Sort, SortDirection,
};
use dadl_expressions::{Decimal, ExprValue};
use dadl_model::{EntityModel, FieldModel, FieldType};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::str::FromStr;
use uuid::Uuid;

pub(crate) fn data_value_to_json(value: &DataValue) -> Value {
    match value {
        DataValue::Null => Value::Null,
        DataValue::Boolean(value) => Value::Bool(*value),
        DataValue::Integer(value) => Value::Number((*value).into()),
        DataValue::Decimal(value)
        | DataValue::String(value)
        | DataValue::Date(value)
        | DataValue::DateTime(value) => Value::String(value.clone()),
        DataValue::Uuid(value) => Value::String(value.to_string()),
    }
}

pub(crate) fn record_to_json_filtered(
    record: &Record,
    computed: &BTreeMap<String, ExprValue>,
    allowed_fields: Option<&[String]>,
) -> Value {
    let allowed = |name: &str| match allowed_fields {
        None => true,
        Some(fields) => fields.iter().any(|field| field == name),
    };
    let fields: Map<String, Value> = record
        .fields
        .iter()
        .filter(|(name, _)| allowed(name))
        .map(|(name, value)| (name.clone(), data_value_to_json(value)))
        .collect();
    let computed: Map<String, Value> = computed
        .iter()
        .filter(|(name, _)| allowed(name))
        .map(|(name, value)| (name.clone(), expr_value_to_json(value)))
        .collect();
    json!({
        "id": record.id.to_string(),
        "version": record.version,
        "extra": record.extra,
        "fields": Value::Object(fields),
        "computed": Value::Object(computed),
    })
}

fn invalid_value(message: impl Into<String>) -> ApiError {
    ApiError::from_data_error(DataError::ConstraintViolation {
        kind: ConstraintKind::Check,
        message: message.into(),
    })
}

fn parse_data_value(field_type: FieldType, value: &Value) -> Result<DataValue, ApiError> {
    if value.is_null() {
        return Ok(DataValue::Null);
    }
    match field_type {
        FieldType::String | FieldType::Email | FieldType::Text | FieldType::Enum => value
            .as_str()
            .map(|value| DataValue::String(value.to_string()))
            .ok_or_else(|| invalid_value("expected a string field value")),
        FieldType::Integer => value
            .as_i64()
            .map(DataValue::Integer)
            .ok_or_else(|| invalid_value("expected an integer field value")),
        FieldType::Decimal => {
            let text = if let Some(text) = value.as_str() {
                text.to_string()
            } else if value.is_number() {
                value.to_string()
            } else {
                return Err(invalid_value("expected a decimal string or number"));
            };
            Decimal::from_str(&text)
                .map_err(|error| invalid_value(format!("invalid decimal `{text}`: {error}")))?;
            Ok(DataValue::Decimal(text))
        }
        FieldType::Boolean => value
            .as_bool()
            .map(DataValue::Boolean)
            .ok_or_else(|| invalid_value("expected a boolean field value")),
        FieldType::Date => value
            .as_str()
            .map(|value| DataValue::Date(value.to_string()))
            .ok_or_else(|| invalid_value("expected a date string field value")),
        FieldType::Datetime => value
            .as_str()
            .map(|value| DataValue::DateTime(value.to_string()))
            .ok_or_else(|| invalid_value("expected a datetime string field value")),
        FieldType::Reference => {
            let text = value
                .as_str()
                .ok_or_else(|| invalid_value("expected a UUID string field value"))?;
            Uuid::parse_str(text)
                .map(DataValue::Uuid)
                .map_err(|error| invalid_value(format!("invalid UUID `{text}`: {error}")))
        }
    }
}

pub(crate) fn parse_fields(
    entity_model: &EntityModel,
    fields: &Value,
) -> Result<BTreeMap<String, DataValue>, ApiError> {
    let Some(entries) = fields.as_object() else {
        return Err(ApiError::bad_request(
            "INVALID_BODY",
            "`fields` must be a JSON object",
        ));
    };
    let mut parsed = BTreeMap::new();
    for (field_name, value) in entries {
        let Some(field_model) = entity_model.fields.get(field_name) else {
            return Err(ApiError::from_data_error(DataError::SchemaConflict {
                message: format!(
                    "unknown field `{field_name}` for entity `{}`",
                    entity_model.id
                ),
            }));
        };
        if field_model.is_computed() {
            return Err(ApiError::from_data_error(DataError::SchemaConflict {
                message: format!("computed field `{field_name}` cannot be written"),
            }));
        }
        parsed.insert(
            field_name.clone(),
            parse_data_value(field_model.field_type, value)?,
        );
    }
    Ok(parsed)
}

pub(crate) fn stored_field_model<'a>(
    entity_model: &'a EntityModel,
    field: &str,
) -> Result<&'a FieldModel, ApiError> {
    match entity_model.fields.get(field) {
        Some(field_model) if field_model.is_computed() => Err(ApiError::invalid_query(format!(
            "computed field `{field}` cannot be filtered or sorted in v1"
        ))),
        Some(field_model) => Ok(field_model),
        None => Err(ApiError::invalid_query(format!(
            "unknown query field `{field}`"
        ))),
    }
}

pub(crate) fn parse_query_body(
    entity_model: &EntityModel,
    body: &Value,
) -> Result<Query, ApiError> {
    let Some(object) = body.as_object() else {
        return Err(ApiError::invalid_query("query body must be a JSON object"));
    };
    let limit = match object.get("limit") {
        Some(value) => value
            .as_u64()
            .and_then(|value| u32::try_from(value).ok())
            .ok_or_else(|| ApiError::invalid_query("`limit` must be a non-negative integer"))?,
        None => 50,
    };
    let offset = match object.get("offset") {
        Some(value) => value
            .as_u64()
            .and_then(|value| u32::try_from(value).ok())
            .ok_or_else(|| ApiError::invalid_query("`offset` must be a non-negative integer"))?,
        None => 0,
    };

    let filters = match object.get("filters") {
        None | Some(Value::Null) => Vec::new(),
        Some(value) => {
            let Some(items) = value.as_array() else {
                return Err(ApiError::invalid_query("`filters` must be an array"));
            };
            let mut parsed = Vec::new();
            for item in items {
                parsed.push(parse_filter(entity_model, item)?);
            }
            parsed
        }
    };

    let sorts = match object.get("sort") {
        None | Some(Value::Null) => Vec::new(),
        Some(value) => {
            let Some(items) = value.as_array() else {
                return Err(ApiError::invalid_query("`sort` must be an array"));
            };
            let mut parsed = Vec::new();
            for item in items {
                let Some(item) = item.as_object() else {
                    return Err(ApiError::invalid_query("sort entry must be an object"));
                };
                let field = item
                    .get("field")
                    .and_then(Value::as_str)
                    .ok_or_else(|| ApiError::invalid_query("sort field must be a string"))?;
                stored_field_model(entity_model, field)?;
                let direction = match item.get("direction").and_then(Value::as_str) {
                    None | Some("asc") => SortDirection::Asc,
                    Some("desc") => SortDirection::Desc,
                    Some(_) => {
                        return Err(ApiError::invalid_query(
                            "sort direction must be `asc` or `desc`",
                        ));
                    }
                };
                parsed.push(Sort {
                    field: field.to_string(),
                    direction,
                });
            }
            parsed
        }
    };

    let mut query = Query::new(PageRequest::new(limit, offset)).with_sort(sorts);
    if !filters.is_empty() {
        query = query.with_filter(Filter::And(filters));
    }
    Ok(query)
}

fn parse_filter(entity_model: &EntityModel, item: &Value) -> Result<Filter, ApiError> {
    let Some(object) = item.as_object() else {
        return Err(ApiError::invalid_query("filter entry must be an object"));
    };
    let field = object
        .get("field")
        .and_then(Value::as_str)
        .ok_or_else(|| ApiError::invalid_query("filter field must be a string"))?;
    let field_model = stored_field_model(entity_model, field)?;
    let op = object
        .get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| ApiError::invalid_query("filter op must be a string"))?;
    let value = object.get("value");
    match op {
        "isnull" => {
            let is_null = match value {
                None | Some(Value::Null) => true,
                Some(value) => value
                    .as_bool()
                    .ok_or_else(|| ApiError::invalid_query("isnull value must be boolean"))?,
            };
            Ok(Filter::IsNull {
                field: field.to_string(),
                is_null,
            })
        }
        "in" => {
            let Some(items) = value.and_then(Value::as_array) else {
                return Err(ApiError::invalid_query(
                    "`in` filter value must be an array",
                ));
            };
            let mut values = Vec::new();
            for item in items {
                values.push(parse_query_value(field_model.field_type, item)?);
            }
            Ok(Filter::In {
                field: field.to_string(),
                values,
            })
        }
        _ => {
            let operator = match op {
                "eq" => ComparisonOperator::Eq,
                "ne" => ComparisonOperator::Ne,
                "lt" => ComparisonOperator::Lt,
                "lte" => ComparisonOperator::Lte,
                "gt" => ComparisonOperator::Gt,
                "gte" => ComparisonOperator::Gte,
                other => {
                    return Err(ApiError::invalid_query(format!(
                        "unsupported filter operator `{other}`"
                    )));
                }
            };
            let Some(value) = value else {
                return Err(ApiError::invalid_query(format!(
                    "filter operator `{op}` requires a value"
                )));
            };
            let value = parse_query_value(field_model.field_type, value)?;
            Ok(Filter::Compare {
                field: field.to_string(),
                operator,
                value,
            })
        }
    }
}

fn parse_query_value(field_type: FieldType, value: &Value) -> Result<DataValue, ApiError> {
    parse_data_value(field_type, value).map_err(|error| ApiError::invalid_query(error.message))
}
