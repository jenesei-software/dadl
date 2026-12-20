use crate::ddl::quote_ident;
use crate::sql_expr::{base_alias, translate_computed_field, translate_policy};
use dadl_data::{ComparisonOperator, DataError, DataValue, Filter, Query, SortDirection};
use dadl_model::{ApplicationModel, EntityModel, FieldType};

pub fn pg_cast(field_type: FieldType) -> &'static str {
    match field_type {
        FieldType::String | FieldType::Email | FieldType::Text | FieldType::Enum => "text",
        FieldType::Integer => "bigint",
        FieldType::Decimal => "numeric",
        FieldType::Boolean => "boolean",
        FieldType::Date => "date",
        FieldType::Datetime => "timestamptz",
        FieldType::Reference => "uuid",
    }
}

pub fn encode_parameter(value: &DataValue) -> Option<String> {
    match value {
        DataValue::Null => None,
        DataValue::Boolean(value) => Some(if *value { "true" } else { "false" }.to_string()),
        DataValue::Integer(value) => Some(value.to_string()),
        DataValue::Decimal(value)
        | DataValue::String(value)
        | DataValue::Date(value)
        | DataValue::DateTime(value) => Some(value.clone()),
        DataValue::Uuid(value) => Some(value.to_string()),
    }
}

pub fn decode_value(field_type: FieldType, text: Option<String>) -> Result<DataValue, DataError> {
    let Some(text) = text else {
        return Ok(DataValue::Null);
    };
    match field_type {
        FieldType::String | FieldType::Email | FieldType::Text | FieldType::Enum => {
            Ok(DataValue::String(text))
        }
        FieldType::Integer => text
            .parse::<i64>()
            .map(DataValue::Integer)
            .map_err(|error| DataError::AdapterFailure {
                message: format!("invalid bigint value `{text}`: {error}"),
            }),
        FieldType::Decimal => Ok(DataValue::Decimal(text)),
        FieldType::Boolean => match text.as_str() {
            "true" | "t" => Ok(DataValue::Boolean(true)),
            "false" | "f" => Ok(DataValue::Boolean(false)),
            _ => Err(DataError::AdapterFailure {
                message: format!("invalid boolean value `{text}`"),
            }),
        },
        FieldType::Date => Ok(DataValue::Date(text)),
        FieldType::Datetime => Ok(DataValue::DateTime(normalize_timestamptz(&text))),
        FieldType::Reference => text
            .parse::<uuid::Uuid>()
            .map(DataValue::Uuid)
            .map_err(|error| DataError::AdapterFailure {
                message: format!("invalid uuid value `{text}`: {error}"),
            }),
    }
}

fn normalize_timestamptz(text: &str) -> String {
    let mut normalized = text.replace(' ', "T");
    if normalized.ends_with("+00") {
        normalized.truncate(normalized.len() - 3);
        normalized.push('Z');
    } else if normalized.ends_with("+00:00") {
        normalized.truncate(normalized.len() - 6);
        normalized.push('Z');
    }
    normalized
}

fn comparison_sql(operator: ComparisonOperator) -> &'static str {
    match operator {
        ComparisonOperator::Eq => "=",
        ComparisonOperator::Ne => "<>",
        ComparisonOperator::Lt => "<",
        ComparisonOperator::Lte => "<=",
        ComparisonOperator::Gt => ">",
        ComparisonOperator::Gte => ">=",
    }
}

pub struct BuiltQuery {
    pub count_sql: String,
    pub page_sql: String,
    pub count_params: Vec<Option<String>>,
    pub params: Vec<Option<String>>,
}

pub fn select_columns(entity_model: &EntityModel) -> String {
    let mut columns = vec![
        format!("{}::text", quote_ident("_id")),
        format!("{}::text", quote_ident("_version")),
        format!("{}::text", quote_ident("_extra")),
    ];
    for (name, field) in &entity_model.fields {
        if !field.has_physical_column() {
            continue;
        }
        columns.push(format!("{}::text", quote_ident(name)));
    }
    columns.join(", ")
}

pub fn select_columns_projected(
    entity_model: &EntityModel,
    projection: Option<&[String]>,
) -> Result<String, DataError> {
    let Some(projection) = projection else {
        return Ok(select_columns(entity_model));
    };
    let mut selected = std::collections::BTreeSet::new();
    for field in projection {
        let Some(field_model) = entity_model.fields.get(field) else {
            return Err(DataError::InvalidQuery {
                message: format!("unknown projection field `{field}`"),
            });
        };
        if !field_model.has_physical_column() {
            return Err(DataError::InvalidQuery {
                message: format!("projection field `{field}` is computed and has no stored column"),
            });
        }
        selected.insert(field.as_str());
    }
    let mut columns = vec![
        format!("{}::text", quote_ident("_id")),
        format!("{}::text", quote_ident("_version")),
        format!("{}::text", quote_ident("_extra")),
    ];
    for (name, field) in &entity_model.fields {
        if !field.has_physical_column() || !selected.contains(name.as_str()) {
            continue;
        }
        columns.push(format!("{}::text", quote_ident(name)));
    }
    Ok(columns.join(", "))
}

pub fn build_query(
    schema: &str,
    entity: &str,
    model: &ApplicationModel,
    query: &Query,
) -> Result<BuiltQuery, DataError> {
    let entity_model = model
        .entities
        .get(entity)
        .ok_or_else(|| DataError::InvalidQuery {
            message: format!("unknown entity `{entity}`"),
        })?;
    let mut params = Vec::new();
    let mut conditions = Vec::new();
    if let Some(policy) = &query.policy {
        let policy_sql = translate_policy(model, schema, entity, policy, &mut params)?;
        conditions.push(format!("COALESCE(({policy_sql}), FALSE)"));
    }
    if let Some(filter) = &query.filter {
        conditions.push(build_filter_sql(
            filter,
            entity,
            entity_model,
            model,
            schema,
            &mut params,
        )?);
    }
    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", conditions.join(" AND "))
    };
    let table = format!(
        "{}.{} AS {}",
        quote_ident(schema),
        quote_ident(entity),
        quote_ident(base_alias())
    );
    let columns = select_columns_projected(entity_model, query.projection.as_deref())?;
    let count_sql = format!("SELECT COUNT(*)::text FROM {table}{where_clause}");
    let count_params = params.clone();
    let mut page_params = params;
    let mut order = Vec::new();
    for sort in &query.sort {
        let field_model =
            entity_model
                .fields
                .get(&sort.field)
                .ok_or_else(|| DataError::InvalidQuery {
                    message: format!("unknown query field `{}`", sort.field),
                })?;
        let direction = match sort.direction {
            SortDirection::Asc => "ASC NULLS FIRST",
            SortDirection::Desc => "DESC NULLS LAST",
        };
        if field_model.is_computed() && !field_model.is_materialized_computed() {
            let expression =
                translate_computed_field(model, schema, entity, &sort.field, &mut page_params)?;
            order.push(format!("({expression}) {direction}"));
        } else {
            order.push(format!(
                "{}.{} {direction}",
                quote_ident(base_alias()),
                quote_ident(&sort.field)
            ));
        }
    }
    order.push(format!(
        "{}.{} ASC",
        quote_ident(base_alias()),
        quote_ident("_id")
    ));
    let page_sql = format!(
        "SELECT {columns} FROM {table}{where_clause} ORDER BY {} LIMIT {} OFFSET {}",
        order.join(", "),
        query.page.limit,
        query.page.offset
    );
    Ok(BuiltQuery {
        count_sql,
        page_sql,
        count_params,
        params: page_params,
    })
}

fn field_sql(
    field: &str,
    entity: &str,
    entity_model: &EntityModel,
    model: &ApplicationModel,
    schema: &str,
    params: &mut Vec<Option<String>>,
) -> Result<(String, FieldType), DataError> {
    let field_model = entity_model
        .fields
        .get(field)
        .ok_or_else(|| DataError::InvalidQuery {
            message: format!("unknown query field `{field}`"),
        })?;
    if field_model.is_computed() && !field_model.is_materialized_computed() {
        let expression = translate_computed_field(model, schema, entity, field, params)?;
        Ok((format!("({expression})"), field_model.field_type))
    } else {
        Ok((
            format!("{}.{}", quote_ident(base_alias()), quote_ident(field)),
            field_model.field_type,
        ))
    }
}

fn build_filter_sql(
    filter: &Filter,
    entity: &str,
    entity_model: &EntityModel,
    model: &ApplicationModel,
    schema: &str,
    params: &mut Vec<Option<String>>,
) -> Result<String, DataError> {
    match filter {
        Filter::Compare {
            field,
            operator,
            value,
        } => {
            let (expression, field_type) =
                field_sql(field, entity, entity_model, model, schema, params)?;
            let index = push_param(params, value);
            let cast = pg_cast(field_type);
            Ok(format!(
                "{expression} {} ${index}::text::{cast}",
                comparison_sql(*operator)
            ))
        }
        Filter::In { field, values } => {
            let (expression, field_type) =
                field_sql(field, entity, entity_model, model, schema, params)?;
            let cast = pg_cast(field_type);
            if values.is_empty() {
                return Ok("FALSE".to_string());
            }
            let mut placeholders = Vec::new();
            for value in values {
                let index = push_param(params, value);
                placeholders.push(format!("${index}::text::{cast}"));
            }
            Ok(format!("{expression} IN ({})", placeholders.join(", ")))
        }
        Filter::IsNull { field, is_null } => {
            let (expression, _) = field_sql(field, entity, entity_model, model, schema, params)?;
            Ok(format!(
                "{expression} IS {}NULL",
                if *is_null { "" } else { "NOT " }
            ))
        }
        Filter::And(filters) => {
            if filters.is_empty() {
                return Ok("TRUE".to_string());
            }
            let parts = filters
                .iter()
                .map(|filter| build_filter_sql(filter, entity, entity_model, model, schema, params))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(format!("({})", parts.join(" AND ")))
        }
        Filter::Or(filters) => {
            if filters.is_empty() {
                return Ok("FALSE".to_string());
            }
            let parts = filters
                .iter()
                .map(|filter| build_filter_sql(filter, entity, entity_model, model, schema, params))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(format!("({})", parts.join(" OR ")))
        }
        Filter::Not(filter) => Ok(format!(
            "(NOT {})",
            build_filter_sql(filter, entity, entity_model, model, schema, params)?
        )),
    }
}

fn push_param(params: &mut Vec<Option<String>>, value: &DataValue) -> usize {
    params.push(encode_parameter(value));
    params.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dadl_data::{ComparisonOperator, Filter, PageRequest, Query, Sort};
    use dadl_model::{EntityModel, FieldModel};
    use std::collections::BTreeMap;

    fn model() -> ApplicationModel {
        let mut fields = BTreeMap::new();
        fields.insert(
            "title".to_string(),
            FieldModel::new("field:x.title", FieldType::String),
        );
        fields.insert(
            "priority".to_string(),
            FieldModel::new("field:x.priority", FieldType::Integer),
        );
        fields.insert(
            "status".to_string(),
            FieldModel::new("field:x.status", FieldType::Enum),
        );
        fields.insert(
            "assignee".to_string(),
            FieldModel::new("field:x.assignee", FieldType::Reference),
        );
        let entity = EntityModel {
            id: "entity:issue".to_string(),
            fields,
        };
        ApplicationModel {
            version: 1,
            application: dadl_model::ApplicationMeta {
                id: "x".to_string(),
                name: "X".to_string(),
            },
            entities: BTreeMap::from([("issue".to_string(), entity)]),
            permissions: None,
            workflows: BTreeMap::new(),
            views: None,

            plugins: Vec::new(),
            plugin_lock: None,
        }
    }

    #[test]
    fn encodes_and_decodes_values() {
        assert_eq!(encode_parameter(&DataValue::Null), None);
        assert_eq!(
            encode_parameter(&DataValue::Boolean(true)),
            Some("true".to_string())
        );
        assert_eq!(
            encode_parameter(&DataValue::Integer(7)),
            Some("7".to_string())
        );
        let id = uuid::Uuid::new_v4();
        assert_eq!(
            decode_value(FieldType::Reference, Some(id.to_string())).unwrap(),
            DataValue::Uuid(id)
        );
        assert_eq!(
            decode_value(FieldType::Integer, Some("42".to_string())).unwrap(),
            DataValue::Integer(42)
        );
        assert_eq!(
            decode_value(FieldType::Boolean, Some("t".to_string())).unwrap(),
            DataValue::Boolean(true)
        );
        assert_eq!(
            decode_value(
                FieldType::Datetime,
                Some("2026-12-17 12:30:00+00".to_string())
            )
            .unwrap(),
            DataValue::DateTime("2026-12-17T12:30:00Z".to_string())
        );
    }

    #[test]
    fn builds_parameterized_filters_and_sorts() {
        let model = model();
        let query = Query::new(PageRequest::new(10, 20))
            .with_filter(Filter::And(vec![
                Filter::Compare {
                    field: "priority".to_string(),
                    operator: ComparisonOperator::Gte,
                    value: DataValue::Integer(2),
                },
                Filter::In {
                    field: "status".to_string(),
                    values: vec![
                        DataValue::String("open".to_string()),
                        DataValue::String("done".to_string()),
                    ],
                },
                Filter::IsNull {
                    field: "assignee".to_string(),
                    is_null: true,
                },
            ]))
            .with_sort(vec![Sort::desc("priority"), Sort::asc("title")]);
        let built = build_query("dadl_demo", "issue", &model, &query).unwrap();
        assert_eq!(
            built.params,
            vec![
                Some("2".to_string()),
                Some("open".to_string()),
                Some("done".to_string())
            ]
        );
        assert!(
            built
                .count_sql
                .contains("SELECT COUNT(*)::text FROM \"dadl_demo\".\"issue\" AS \"__base\"")
        );
        assert!(
            built
                .count_sql
                .contains("\"__base\".\"priority\" >= $1::text::bigint")
        );
        assert!(
            built
                .count_sql
                .contains("\"__base\".\"status\" IN ($2::text::text, $3::text::text)")
        );
        assert!(built.count_sql.contains("\"__base\".\"assignee\" IS NULL"));
        assert!(built.page_sql.contains(
            "ORDER BY \"__base\".\"priority\" DESC NULLS LAST, \"__base\".\"title\" ASC NULLS FIRST, \"__base\".\"_id\" ASC"
        ));
        assert!(built.page_sql.contains("LIMIT 10 OFFSET 20"));
        assert!(
            built
                .page_sql
                .starts_with("SELECT \"_id\"::text, \"_version\"::text, \"_extra\"::text")
        );
    }

    #[test]
    fn unknown_filter_field_is_invalid_query() {
        let model = model();
        let query = Query::new(PageRequest::new(1, 0)).with_filter(Filter::Compare {
            field: "ghost".to_string(),
            operator: ComparisonOperator::Eq,
            value: DataValue::String("x".to_string()),
        });
        assert!(matches!(
            build_query("s", "issue", &model, &query),
            Err(DataError::InvalidQuery { .. })
        ));
    }
}
