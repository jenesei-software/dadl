use rust_decimal::Decimal;
use std::collections::BTreeMap;

/// Logical type of an expression or value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueType {
    Null,
    Boolean,
    Integer,
    Decimal,
    String,
    Date,
    DateTime,
    Object(BTreeMap<String, ValueType>),
}

impl ValueType {
    pub(crate) fn is_numeric(&self) -> bool {
        matches!(self, Self::Integer | Self::Decimal)
    }

    pub(crate) fn is_ordered(&self) -> bool {
        matches!(
            self,
            Self::Integer | Self::Decimal | Self::String | Self::Date | Self::DateTime
        )
    }

    pub(crate) fn name(&self) -> String {
        match self {
            Self::Null => "null".to_string(),
            Self::Boolean => "boolean".to_string(),
            Self::Integer => "integer".to_string(),
            Self::Decimal => "decimal".to_string(),
            Self::String => "string".to_string(),
            Self::Date => "date".to_string(),
            Self::DateTime => "datetime".to_string(),
            Self::Object(fields) => {
                let names: Vec<String> = fields
                    .iter()
                    .map(|(name, field_type)| format!("{name}: {}", field_type.name()))
                    .collect();
                format!("object{{{}}}", names.join(", "))
            }
        }
    }
}

/// Runtime value of an expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprValue {
    Null,
    Boolean(bool),
    Integer(i64),
    Decimal(Decimal),
    String(String),
    Date(String),
    DateTime(String),
    Object(BTreeMap<String, ExprValue>),
}

impl ExprValue {
    pub(crate) fn type_name(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Boolean(_) => "boolean",
            Self::Integer(_) => "integer",
            Self::Decimal(_) => "decimal",
            Self::String(_) => "string",
            Self::Date(_) => "date",
            Self::DateTime(_) => "datetime",
            Self::Object(_) => "object",
        }
    }
}
