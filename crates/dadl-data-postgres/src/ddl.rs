use dadl_model::{DefaultValue, EntityModel, FieldModel, FieldType};
use sha2::{Digest, Sha256};

/// Quote a PostgreSQL identifier.
pub fn quote_ident(ident: &str) -> String {
    format!("\"{}\"", ident.replace('"', "\"\""))
}

/// Quote a PostgreSQL string literal.
pub fn quote_literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

/// Deterministic, length-safe PostgreSQL schema name for an application id.
pub fn schema_name_for_app(app_id: &str) -> String {
    let sanitized: String = app_id
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let base = format!("dadl_{sanitized}");
    if base.len() <= 63 {
        return base;
    }
    let digest = Sha256::digest(app_id.as_bytes());
    let suffix: String = digest
        .iter()
        .take(4)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let prefix_len = 63 - suffix.len() - 1;
    format!("{}_{}", &base[..prefix_len], suffix)
}

pub fn pg_type(field_type: FieldType) -> &'static str {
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

pub fn default_literal(field_type: FieldType, value: &DefaultValue) -> String {
    match value {
        DefaultValue::Boolean(value) => {
            if *value {
                "TRUE".to_string()
            } else {
                "FALSE".to_string()
            }
        }
        DefaultValue::Integer(value) => value.to_string(),
        DefaultValue::String(value)
        | DefaultValue::Decimal(value)
        | DefaultValue::Date(value)
        | DefaultValue::DateTime(value) => match field_type {
            FieldType::Decimal => value.clone(),
            FieldType::Date => format!("{}::date", quote_literal(value)),
            FieldType::Datetime => format!("{}::timestamptz", quote_literal(value)),
            FieldType::Reference => format!("{}::uuid", quote_literal(value)),
            FieldType::Integer => value.clone(),
            FieldType::Boolean => {
                if value == "true" {
                    "TRUE".to_string()
                } else {
                    "FALSE".to_string()
                }
            }
            _ => quote_literal(value),
        },
    }
}

/// Build the PostgreSQL column definition for one DADL field.
pub fn column_definition(name: &str, field: &FieldModel) -> String {
    let column = quote_ident(name);
    let mut definition = format!("{column} {}", pg_type(field.field_type));
    if field.required {
        definition.push_str(" NOT NULL");
    }
    if field.unique {
        definition.push_str(" UNIQUE");
    }
    if let Some(default) = &field.default {
        definition.push_str(&format!(
            " DEFAULT {}",
            default_literal(field.field_type, default)
        ));
    }
    if field.field_type == FieldType::Enum {
        let values = field.values.clone().unwrap_or_default();
        let list = values
            .iter()
            .map(|value| quote_literal(value))
            .collect::<Vec<_>>()
            .join(", ");
        definition.push_str(&format!(" CHECK ({column} IN ({list}))"));
    }
    definition
}

pub fn reference_index_name(entity_name: &str, field_name: &str) -> String {
    constraint_name("idx", &[entity_name, field_name])
}

pub fn create_reference_index_sql(schema: &str, entity_name: &str, field_name: &str) -> String {
    let name = reference_index_name(entity_name, field_name);
    format!(
        "CREATE INDEX IF NOT EXISTS {} ON {}.{} ({})",
        quote_ident(&name),
        quote_ident(schema),
        quote_ident(entity_name),
        quote_ident(field_name)
    )
}

pub fn create_table_sql(schema: &str, entity_name: &str, entity: &EntityModel) -> String {
    let mut columns = vec![
        format!("{} uuid PRIMARY KEY", quote_ident("_id")),
        format!("{} bigint NOT NULL DEFAULT 1", quote_ident("_version")),
        format!(
            "{} jsonb NOT NULL DEFAULT '{{}}'::jsonb",
            quote_ident("_extra")
        ),
    ];
    let mut indexes = Vec::new();
    for (name, field) in &entity.fields {
        if !field.has_physical_column() {
            continue;
        }
        columns.push(column_definition(name, field));
        if field.field_type == FieldType::Reference && field.target.is_some() {
            indexes.push(create_reference_index_sql(schema, entity_name, name));
        }
    }
    let mut sql = format!(
        "CREATE TABLE {}.{} ({})",
        quote_ident(schema),
        quote_ident(entity_name),
        columns.join(", ")
    );
    for index in indexes {
        sql.push_str("; ");
        sql.push_str(&index);
    }
    sql
}

pub fn add_column_sql(
    schema: &str,
    entity_name: &str,
    field_name: &str,
    field: &FieldModel,
) -> String {
    let mut sql = format!(
        "ALTER TABLE {}.{} ADD COLUMN {}",
        quote_ident(schema),
        quote_ident(entity_name),
        column_definition(field_name, field)
    );
    if field.field_type == FieldType::Reference && field.target.is_some() {
        sql.push_str("; ");
        sql.push_str(&create_reference_index_sql(schema, entity_name, field_name));
    }
    sql
}

pub fn add_foreign_key_sql(
    schema: &str,
    entity_name: &str,
    field_name: &str,
    field: &FieldModel,
) -> Option<String> {
    let target = field.target.as_deref()?;
    let constraint = constraint_name("fk", &[entity_name, field_name]);
    Some(format!(
        "ALTER TABLE {}.{} ADD CONSTRAINT {} FOREIGN KEY ({}) REFERENCES {}.{}({}) ON DELETE RESTRICT",
        quote_ident(schema),
        quote_ident(entity_name),
        quote_ident(&constraint),
        quote_ident(field_name),
        quote_ident(schema),
        quote_ident(target),
        quote_ident("_id")
    ))
}

pub fn drop_column_sql(schema: &str, entity_name: &str, field_name: &str) -> String {
    format!(
        "ALTER TABLE {}.{} DROP COLUMN {}",
        quote_ident(schema),
        quote_ident(entity_name),
        quote_ident(field_name)
    )
}

pub fn drop_table_sql(schema: &str, entity_name: &str) -> String {
    format!(
        "DROP TABLE {}.{}",
        quote_ident(schema),
        quote_ident(entity_name)
    )
}

pub fn add_unique_constraint_sql(schema: &str, entity_name: &str, field_name: &str) -> String {
    let constraint = constraint_name("uniq", &[entity_name, field_name]);
    format!(
        "ALTER TABLE {}.{} ADD CONSTRAINT {} UNIQUE ({})",
        quote_ident(schema),
        quote_ident(entity_name),
        quote_ident(&constraint),
        quote_ident(field_name)
    )
}

pub fn add_enum_check_sql(
    schema: &str,
    entity_name: &str,
    field_name: &str,
    field: &FieldModel,
) -> Option<String> {
    let values = field.values.as_ref()?;
    let constraint = constraint_name("chk", &[entity_name, field_name]);
    let list = values
        .iter()
        .map(|value| quote_literal(value))
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!(
        "ALTER TABLE {}.{} ADD CONSTRAINT {} CHECK ({} IN ({}))",
        quote_ident(schema),
        quote_ident(entity_name),
        quote_ident(&constraint),
        quote_ident(field_name),
        list
    ))
}

pub fn drop_constraint_sql(schema: &str, entity_name: &str, constraint: &str) -> String {
    format!(
        "ALTER TABLE {}.{} DROP CONSTRAINT {}",
        quote_ident(schema),
        quote_ident(entity_name),
        quote_ident(constraint)
    )
}

fn constraint_name(prefix: &str, parts: &[&str]) -> String {
    let raw = format!("{prefix}_{}", parts.join("_"));
    if raw.len() <= 63 {
        return raw;
    }
    let digest = Sha256::digest(raw.as_bytes());
    let suffix: String = digest
        .iter()
        .take(4)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let prefix_len = 63 - suffix.len() - 1;
    format!("{}_{}", &raw[..prefix_len], suffix)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dadl_model::DefaultValue;
    use std::collections::BTreeMap;

    fn field(field_type: FieldType) -> FieldModel {
        FieldModel::new("field:x", field_type)
    }

    #[test]
    fn quotes_identifiers_and_literals() {
        assert_eq!(quote_ident("a\"b"), "\"a\"\"b\"");
        assert_eq!(quote_literal("it's"), "'it''s'");
    }

    #[test]
    fn schema_name_is_safe_and_bounded() {
        assert_eq!(schema_name_for_app("issue-tracker"), "dadl_issue_tracker");
        let long = schema_name_for_app(&"a".repeat(100));
        assert!(long.len() <= 63);
        assert!(long.chars().all(|character| character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || character == '_'));
    }

    #[test]
    fn maps_all_mvp_types() {
        assert_eq!(pg_type(FieldType::String), "text");
        assert_eq!(pg_type(FieldType::Email), "text");
        assert_eq!(pg_type(FieldType::Text), "text");
        assert_eq!(pg_type(FieldType::Integer), "bigint");
        assert_eq!(pg_type(FieldType::Decimal), "numeric");
        assert_eq!(pg_type(FieldType::Boolean), "boolean");
        assert_eq!(pg_type(FieldType::Date), "date");
        assert_eq!(pg_type(FieldType::Datetime), "timestamptz");
        assert_eq!(pg_type(FieldType::Enum), "text");
        assert_eq!(pg_type(FieldType::Reference), "uuid");
    }

    #[test]
    fn builds_column_constraints() {
        let mut title = field(FieldType::String);
        title.required = true;
        assert_eq!(
            column_definition("title", &title),
            "\"title\" text NOT NULL"
        );

        let mut email = field(FieldType::Email);
        email.unique = true;
        assert_eq!(column_definition("email", &email), "\"email\" text UNIQUE");

        let mut priority = field(FieldType::Integer);
        priority.default = Some(DefaultValue::Integer(1));
        assert_eq!(
            column_definition("priority", &priority),
            "\"priority\" bigint DEFAULT 1"
        );

        let mut status = field(FieldType::Enum);
        status.values = Some(vec!["open".to_string(), "done".to_string()]);
        assert_eq!(
            column_definition("status", &status),
            "\"status\" text CHECK (\"status\" IN ('open', 'done'))"
        );

        let mut due = field(FieldType::Date);
        due.default = Some(DefaultValue::Date("2026-12-17".to_string()));
        assert_eq!(
            column_definition("due", &due),
            "\"due\" date DEFAULT '2026-12-17'::date"
        );

        let mut amount = field(FieldType::Decimal);
        amount.default = Some(DefaultValue::Decimal("12.5".to_string()));
        assert_eq!(
            column_definition("amount", &amount),
            "\"amount\" numeric DEFAULT 12.5"
        );
    }

    #[test]
    fn creates_table_with_platform_columns() {
        let mut fields = BTreeMap::new();
        let mut title = field(FieldType::String);
        title.required = true;
        fields.insert("title".to_string(), title);
        let mut computed = field(FieldType::String);
        computed.computed = Some("title".to_string());
        fields.insert("title_copy".to_string(), computed);
        let entity = EntityModel {
            id: "entity:issue".to_string(),
            fields,
        };
        let sql = create_table_sql("dadl_demo", "issue", &entity);
        assert!(sql.contains("\"_id\" uuid PRIMARY KEY"));
        assert!(sql.contains("\"_version\" bigint NOT NULL DEFAULT 1"));
        assert!(sql.contains("\"_extra\" jsonb NOT NULL DEFAULT '{}'::jsonb"));
        assert!(sql.contains("\"title\" text NOT NULL"));
        assert!(!sql.contains("title_copy"));
    }

    #[test]
    fn builds_foreign_key_with_restrict() {
        let mut assignee = field(FieldType::Reference);
        assignee.target = Some("user".to_string());
        let sql = add_foreign_key_sql("dadl_demo", "issue", "assignee", &assignee).unwrap();
        assert!(sql.contains("FOREIGN KEY (\"assignee\")"));
        assert!(sql.contains("REFERENCES \"dadl_demo\".\"user\"(\"_id\")"));
        assert!(sql.contains("ON DELETE RESTRICT"));
    }

    #[test]
    fn builds_add_and_drop_ddl() {
        let title = field(FieldType::String);
        assert_eq!(
            add_column_sql("s", "issue", "title", &title),
            "ALTER TABLE \"s\".\"issue\" ADD COLUMN \"title\" text"
        );
        assert_eq!(
            drop_column_sql("s", "issue", "title"),
            "ALTER TABLE \"s\".\"issue\" DROP COLUMN \"title\""
        );
        assert_eq!(drop_table_sql("s", "issue"), "DROP TABLE \"s\".\"issue\"");
    }

    #[test]
    fn creates_reference_indexes() {
        let mut assignee = field(FieldType::Reference);
        assignee.target = Some("user".to_string());
        let sql = add_column_sql("s", "issue", "assignee", &assignee);
        assert!(sql.contains("CREATE INDEX IF NOT EXISTS \"idx_issue_assignee\""));
        assert!(sql.contains("ON \"s\".\"issue\" (\"assignee\")"));
        let title = field(FieldType::String);
        assert!(!add_column_sql("s", "issue", "title", &title).contains("CREATE INDEX"));
    }
}
