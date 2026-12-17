use serde_json::Value;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use uuid::Uuid;

/// Logical identifier of a record.
pub type RecordId = Uuid;

/// Typed logical field value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataValue {
    Null,
    Boolean(bool),
    Integer(i64),
    Decimal(String),
    String(String),
    Date(String),
    DateTime(String),
    Uuid(Uuid),
}

impl DataValue {
    pub(crate) fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    pub(crate) fn kind_name(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Boolean(_) => "boolean",
            Self::Integer(_) => "integer",
            Self::Decimal(_) => "decimal",
            Self::String(_) => "string",
            Self::Date(_) => "date",
            Self::DateTime(_) => "datetime",
            Self::Uuid(_) => "uuid",
        }
    }

    fn kind_rank(&self) -> u8 {
        match self {
            Self::Null => 0,
            Self::Boolean(_) => 1,
            Self::Integer(_) => 2,
            Self::Decimal(_) => 3,
            Self::String(_) => 4,
            Self::Date(_) => 5,
            Self::DateTime(_) => 6,
            Self::Uuid(_) => 7,
        }
    }
}

/// Stored logical record.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    pub id: RecordId,
    pub version: i64,
    pub extra: Value,
    pub fields: BTreeMap<String, DataValue>,
}

/// Input for inserting a new record.
#[derive(Debug, Clone, PartialEq)]
pub struct NewRecord {
    pub fields: BTreeMap<String, DataValue>,
    pub extra: Value,
}

impl NewRecord {
    pub fn new(fields: BTreeMap<String, DataValue>) -> Self {
        Self {
            fields,
            extra: Value::Object(serde_json::Map::new()),
        }
    }

    pub fn with_extra(mut self, extra: Value) -> Self {
        self.extra = extra;
        self
    }
}

/// Partial update for an existing record; `None` extra keeps the existing value.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RecordPatch {
    pub fields: BTreeMap<String, DataValue>,
    pub extra: Option<Value>,
}

impl RecordPatch {
    pub fn new(fields: BTreeMap<String, DataValue>) -> Self {
        Self {
            fields,
            extra: None,
        }
    }

    pub fn with_extra(mut self, extra: Value) -> Self {
        self.extra = Some(extra);
        self
    }
}

pub(crate) fn is_valid_decimal_literal(value: &str) -> bool {
    let rest = value.strip_prefix(['+', '-']).unwrap_or(value);
    if rest.is_empty() {
        return false;
    }
    let mut parts = rest.split('.');
    let integer = parts.next().unwrap_or("");
    let fraction = parts.next();
    if parts.next().is_some() {
        return false;
    }
    if integer.is_empty() && fraction.is_none() {
        return false;
    }
    if !integer.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    match fraction {
        Some(fraction) => {
            !fraction.is_empty() && fraction.bytes().all(|byte| byte.is_ascii_digit())
        }
        None => !integer.is_empty(),
    }
}

pub(crate) fn compare_values(left: &DataValue, right: &DataValue) -> Ordering {
    match (left, right) {
        (DataValue::Null, DataValue::Null) => Ordering::Equal,
        (DataValue::Null, _) => Ordering::Less,
        (_, DataValue::Null) => Ordering::Greater,
        (DataValue::Boolean(left), DataValue::Boolean(right)) => left.cmp(right),
        (DataValue::Integer(left), DataValue::Integer(right)) => left.cmp(right),
        (DataValue::Decimal(left), DataValue::Decimal(right)) => {
            compare_decimal_strings(left, right)
        }
        (DataValue::String(left), DataValue::String(right)) => left.cmp(right),
        (DataValue::Date(left), DataValue::Date(right)) => left.cmp(right),
        (DataValue::DateTime(left), DataValue::DateTime(right)) => left.cmp(right),
        (DataValue::Uuid(left), DataValue::Uuid(right)) => left.cmp(right),
        _ => left.kind_rank().cmp(&right.kind_rank()),
    }
}

fn compare_decimal_strings(left: &str, right: &str) -> Ordering {
    let (left_negative, left_body) = decimal_parts(left);
    let (right_negative, right_body) = decimal_parts(right);
    if left_negative != right_negative {
        return if left_negative {
            Ordering::Less
        } else {
            Ordering::Greater
        };
    }
    if left_body == right_body {
        return Ordering::Equal;
    }
    let magnitude = compare_decimal_magnitude(&left_body, &right_body);
    if left_negative {
        magnitude.reverse()
    } else {
        magnitude
    }
}

fn decimal_parts(value: &str) -> (bool, String) {
    let value = value.trim();
    let (negative, rest) = if let Some(rest) = value.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = value.strip_prefix('+') {
        (false, rest)
    } else {
        (false, value)
    };
    let (integer, fraction) = match rest.split_once('.') {
        Some((integer, fraction)) => (integer, fraction),
        None => (rest, ""),
    };
    let integer = integer.trim_start_matches('0');
    let fraction = fraction.trim_end_matches('0');
    let integer = if integer.is_empty() { "0" } else { integer };
    let normalized = if fraction.is_empty() {
        integer.to_string()
    } else {
        format!("{integer}.{fraction}")
    };
    let normalized = if normalized == "0" || normalized == "0." {
        "0".to_string()
    } else {
        normalized
    };
    let negative = negative && normalized != "0";
    (negative, normalized)
}

fn compare_decimal_magnitude(left: &str, right: &str) -> Ordering {
    let (left_integer, left_fraction) = split_decimal(left);
    let (right_integer, right_fraction) = split_decimal(right);
    let magnitude = left_integer
        .len()
        .cmp(&right_integer.len())
        .then_with(|| left_integer.cmp(right_integer));
    if magnitude != Ordering::Equal {
        return magnitude;
    }
    let max_fraction = left_fraction.len().max(right_fraction.len());
    let left_fraction = left_fraction
        .bytes()
        .chain(std::iter::repeat(b'0'))
        .take(max_fraction);
    let right_fraction = right_fraction
        .bytes()
        .chain(std::iter::repeat(b'0'))
        .take(max_fraction);
    left_fraction.cmp(right_fraction)
}

fn split_decimal(value: &str) -> (&str, &str) {
    match value.split_once('.') {
        Some((integer, fraction)) => (integer, fraction),
        None => (value, ""),
    }
}
