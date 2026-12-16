//! Restricted YAML 1.2 and JSON loader for DADL documents.

use dadl_model::Diagnostic;
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use std::collections::HashSet;
use std::fmt;
use yaml_rust2::parser::{Event, MarkedEventReceiver, Parser};
use yaml_rust2::scanner::{Marker, TScalarStyle};

/// Supported input document formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentFormat {
    Yaml,
    Json,
}

impl DocumentFormat {
    /// Determine the document format from a file extension.
    pub fn from_path(path: &std::path::Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        match extension.as_str() {
            "yaml" | "yml" => Some(Self::Yaml),
            "json" => Some(Self::Json),
            _ => None,
        }
    }
}

/// Whether a string scalar was written as a plain or an explicitly quoted value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringStyle {
    Plain,
    Quoted,
}

/// A format-independent raw value tree produced by the loader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawValue {
    Null,
    Bool(bool),
    Integer(i64),
    Decimal(String),
    String { value: String, style: StringStyle },
    Sequence(Vec<RawValue>),
    Mapping(Vec<(String, RawValue)>),
}

impl RawValue {
    /// Return the string value when this node is a string scalar.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String { value, .. } => Some(value),
            _ => None,
        }
    }

    /// Return the string value and its source style.
    pub fn as_str_with_style(&self) -> Option<(&str, StringStyle)> {
        match self {
            Self::String { value, style } => Some((value, *style)),
            _ => None,
        }
    }

    /// Return mapping entries when this node is a mapping.
    pub fn as_mapping(&self) -> Option<&[(String, RawValue)]> {
        match self {
            Self::Mapping(entries) => Some(entries),
            _ => None,
        }
    }

    /// Return sequence items when this node is a sequence.
    pub fn as_sequence(&self) -> Option<&[RawValue]> {
        match self {
            Self::Sequence(items) => Some(items),
            _ => None,
        }
    }

    /// Look up a key in a mapping.
    pub fn get(&self, key: &str) -> Option<&RawValue> {
        self.as_mapping()?
            .iter()
            .find_map(|(entry_key, value)| (entry_key == key).then_some(value))
    }
}

/// Parse a DADL document from a string using the selected format.
pub fn parse_document(source: &str, format: DocumentFormat) -> Result<RawValue, Vec<Diagnostic>> {
    match format {
        DocumentFormat::Yaml => parse_yaml(source),
        DocumentFormat::Json => parse_json(source),
    }
}

fn parse_yaml(source: &str) -> Result<RawValue, Vec<Diagnostic>> {
    let mut builder = YamlBuilder::default();
    let mut parser = Parser::new_from_str(source);
    if let Err(error) = parser.load(&mut builder, false) {
        builder.diagnostics.push(Diagnostic::error(
            "DADL_PARSE_SYNTAX",
            "$",
            format!(
                "invalid YAML at line {}, column {}: {}",
                error.marker().line(),
                error.marker().col(),
                error.info()
            ),
        ));
    }

    if builder.diagnostics.is_empty() {
        builder.root.ok_or_else(|| {
            vec![Diagnostic::error(
                "DADL_PARSE_SYNTAX",
                "$",
                "document is empty",
            )]
        })
    } else {
        dadl_model::sort_diagnostics(&mut builder.diagnostics);
        Err(builder.diagnostics)
    }
}

fn parse_json(source: &str) -> Result<RawValue, Vec<Diagnostic>> {
    let mut deserializer = serde_json::Deserializer::from_str(source);
    match RawValue::deserialize(&mut deserializer) {
        Ok(value) => {
            deserializer.end().map_err(|error| {
                vec![Diagnostic::error(
                    "DADL_PARSE_SYNTAX",
                    "$",
                    format!("invalid JSON: {error}"),
                )]
            })?;
            Ok(value)
        }
        Err(error) => {
            let text = error.to_string();
            let (code, message) = if let Some(rest) = text.strip_prefix("DADL_DUPLICATE_KEY: ") {
                (
                    "DADL_DUPLICATE_KEY",
                    format!("duplicate mapping key at {rest}"),
                )
            } else {
                ("DADL_PARSE_SYNTAX", format!("invalid JSON: {text}"))
            };
            Err(vec![Diagnostic::error(code, "$", message)])
        }
    }
}

#[derive(Default)]
struct YamlBuilder {
    diagnostics: Vec<Diagnostic>,
    stack: Vec<Container>,
    root: Option<RawValue>,
    document_started: bool,
}

enum Container {
    Sequence(Vec<RawValue>),
    Mapping(MappingBuilder),
}

struct MappingBuilder {
    entries: Vec<(String, RawValue)>,
    seen: HashSet<String>,
    state: MapState,
}

enum MapState {
    ExpectKey,
    ExpectValue(Option<String>),
}

impl Default for MappingBuilder {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            seen: HashSet::new(),
            state: MapState::ExpectKey,
        }
    }
}

impl YamlBuilder {
    fn location(mark: Marker) -> String {
        format!("line {}, column {}", mark.line(), mark.col())
    }

    fn record(&mut self, code: &str, message: String) {
        self.diagnostics.push(Diagnostic::error(code, "$", message));
    }

    fn deliver(&mut self, value: RawValue, mark: Marker) {
        let mut duplicate_key = None;
        let mut non_string_key = false;

        if let Some(container) = self.stack.last_mut() {
            match container {
                Container::Sequence(items) => items.push(value),
                Container::Mapping(mapping) => match &mut mapping.state {
                    MapState::ExpectKey => match &value {
                        RawValue::String { value: key, .. } => {
                            if mapping.seen.insert(key.clone()) {
                                mapping.state = MapState::ExpectValue(Some(key.clone()));
                            } else {
                                duplicate_key = Some(key.clone());
                                mapping.state = MapState::ExpectValue(None);
                            }
                        }
                        _ => {
                            non_string_key = true;
                            mapping.state = MapState::ExpectValue(None);
                        }
                    },
                    MapState::ExpectValue(pending_key) => {
                        if let Some(key) = pending_key.take() {
                            mapping.entries.push((key, value));
                        }
                        mapping.state = MapState::ExpectKey;
                    }
                },
            }
        } else if self.root.is_none() {
            self.root = Some(value);
        } else {
            self.record(
                "DADL_PARSE_SYNTAX",
                format!(
                    "unexpected additional document value at {}",
                    Self::location(mark)
                ),
            );
        }

        if let Some(key) = duplicate_key {
            self.record(
                "DADL_DUPLICATE_KEY",
                format!("duplicate mapping key `{key}` at {}", Self::location(mark)),
            );
        }
        if non_string_key {
            self.record(
                "DADL_PARSE_NON_STRING_KEY",
                format!("mapping keys must be strings at {}", Self::location(mark)),
            );
        }
    }
}

impl MarkedEventReceiver for YamlBuilder {
    fn on_event(&mut self, event: Event, mark: Marker) {
        match event {
            Event::Nothing | Event::StreamStart | Event::StreamEnd | Event::DocumentEnd => {}
            Event::DocumentStart => {
                if self.document_started {
                    self.record(
                        "DADL_PARSE_SYNTAX",
                        format!(
                            "multiple YAML documents are not supported at {}",
                            Self::location(mark)
                        ),
                    );
                }
                self.document_started = true;
            }
            Event::Alias(_) => {
                self.record(
                    "DADL_PARSE_ALIAS",
                    format!("YAML aliases are not supported at {}", Self::location(mark)),
                );
                self.deliver(RawValue::Null, mark);
            }
            Event::Scalar(value, style, anchor, tag) => {
                if anchor != 0 {
                    self.record(
                        "DADL_PARSE_ANCHOR",
                        format!("YAML anchors are not supported at {}", Self::location(mark)),
                    );
                }
                if tag.is_some() {
                    self.record(
                        "DADL_PARSE_TAG",
                        format!("YAML tags are not supported at {}", Self::location(mark)),
                    );
                }
                let raw = yaml_scalar_to_raw(&value, style);
                self.deliver(raw, mark);
            }
            Event::SequenceStart(anchor, tag) => {
                if anchor != 0 {
                    self.record(
                        "DADL_PARSE_ANCHOR",
                        format!("YAML anchors are not supported at {}", Self::location(mark)),
                    );
                }
                if tag.is_some() {
                    self.record(
                        "DADL_PARSE_TAG",
                        format!("YAML tags are not supported at {}", Self::location(mark)),
                    );
                }
                self.stack.push(Container::Sequence(Vec::new()));
            }
            Event::MappingStart(anchor, tag) => {
                if anchor != 0 {
                    self.record(
                        "DADL_PARSE_ANCHOR",
                        format!("YAML anchors are not supported at {}", Self::location(mark)),
                    );
                }
                if tag.is_some() {
                    self.record(
                        "DADL_PARSE_TAG",
                        format!("YAML tags are not supported at {}", Self::location(mark)),
                    );
                }
                self.stack
                    .push(Container::Mapping(MappingBuilder::default()));
            }
            Event::SequenceEnd => match self.stack.pop() {
                Some(Container::Sequence(items)) => self.deliver(RawValue::Sequence(items), mark),
                Some(other) => {
                    self.stack.push(other);
                    self.record(
                        "DADL_PARSE_SYNTAX",
                        format!("mismatched YAML sequence end at {}", Self::location(mark)),
                    );
                }
                None => self.record(
                    "DADL_PARSE_SYNTAX",
                    format!("unexpected YAML sequence end at {}", Self::location(mark)),
                ),
            },
            Event::MappingEnd => match self.stack.pop() {
                Some(Container::Mapping(mapping)) => {
                    self.deliver(RawValue::Mapping(mapping.entries), mark);
                }
                Some(other) => {
                    self.stack.push(other);
                    self.record(
                        "DADL_PARSE_SYNTAX",
                        format!("mismatched YAML mapping end at {}", Self::location(mark)),
                    );
                }
                None => self.record(
                    "DADL_PARSE_SYNTAX",
                    format!("unexpected YAML mapping end at {}", Self::location(mark)),
                ),
            },
        }
    }
}

fn yaml_scalar_to_raw(value: &str, style: TScalarStyle) -> RawValue {
    match style {
        TScalarStyle::Plain => classify_plain_scalar(value),
        _ => RawValue::String {
            value: value.to_string(),
            style: StringStyle::Quoted,
        },
    }
}

fn classify_plain_scalar(value: &str) -> RawValue {
    if value.is_empty() || matches!(value, "~" | "null" | "Null" | "NULL") {
        return RawValue::Null;
    }
    if matches!(value, "true" | "True" | "TRUE") {
        return RawValue::Bool(true);
    }
    if matches!(value, "false" | "False" | "FALSE") {
        return RawValue::Bool(false);
    }
    if is_integer_literal(value)
        && let Ok(number) = value.parse::<i64>()
    {
        return RawValue::Integer(number);
    }
    if let Some(normalized) = normalize_decimal(value) {
        return RawValue::Decimal(normalized);
    }
    RawValue::String {
        value: value.to_string(),
        style: StringStyle::Plain,
    }
}

fn is_integer_literal(value: &str) -> bool {
    let digits = value.strip_prefix(['+', '-']).unwrap_or(value);
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
}

fn looks_like_decimal(value: &str) -> bool {
    let rest = value.strip_prefix(['+', '-']).unwrap_or(value);
    if rest.is_empty()
        || !rest
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_digit() || byte == b'.')
    {
        return false;
    }
    let (mantissa, exponent) = match rest.find(['e', 'E']) {
        Some(index) => (&rest[..index], Some(&rest[index + 1..])),
        None => (rest, None),
    };
    let (integer, fractional) = match mantissa.find('.') {
        Some(index) => (&mantissa[..index], Some(&mantissa[index + 1..])),
        None => (mantissa, None),
    };
    let mantissa_ok = !integer.is_empty() || fractional.is_some_and(|part| !part.is_empty());
    let digits_ok = integer.bytes().all(|byte| byte.is_ascii_digit())
        && fractional.is_none_or(|part| part.bytes().all(|byte| byte.is_ascii_digit()));
    if !mantissa_ok || !digits_ok {
        return false;
    }
    if fractional.is_none() && exponent.is_none() {
        return false;
    }
    match exponent {
        Some(exponent) => {
            let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
            !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
        }
        None => true,
    }
}

fn normalize_decimal(value: &str) -> Option<String> {
    if !looks_like_decimal(value) {
        return None;
    }
    let (negative, rest) = if let Some(rest) = value.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = value.strip_prefix('+') {
        (false, rest)
    } else {
        (false, value)
    };
    let (mantissa, exponent_text) = match rest.find(['e', 'E']) {
        Some(index) => (&rest[..index], Some(&rest[index + 1..])),
        None => (rest, None),
    };
    let exponent = match exponent_text {
        Some(text) => text.parse::<i32>().ok()?,
        None => 0,
    };
    if exponent.abs() > 1000 {
        return None;
    }
    let (integer, fractional) = match mantissa.find('.') {
        Some(index) => (&mantissa[..index], &mantissa[index + 1..]),
        None => (mantissa, ""),
    };
    let full_digits = format!("{integer}{fractional}");
    let trimmed = full_digits.trim_start_matches('0');
    if trimmed.is_empty() {
        return Some("0".to_string());
    }
    let leading_zeros = full_digits.len() - trimmed.len();
    let position = integer.len() as i32 + exponent - leading_zeros as i32;
    let mut canonical = if position <= 0 {
        format!("0.{}{}", "0".repeat((-position) as usize), trimmed)
    } else if position as usize >= trimmed.len() {
        format!(
            "{}{}",
            trimmed,
            "0".repeat(position as usize - trimmed.len())
        )
    } else {
        let split = position as usize;
        format!("{}.{}", &trimmed[..split], &trimmed[split..])
    };
    if canonical.contains('.') {
        canonical = canonical
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string();
    }
    if canonical.is_empty() {
        canonical = "0".to_string();
    }
    if negative && canonical != "0" {
        canonical.insert(0, '-');
    }
    Some(canonical)
}

fn parse_json_number(raw: &str) -> Option<RawValue> {
    if is_integer_literal(raw)
        && let Ok(number) = raw.parse::<i64>()
    {
        return Some(RawValue::Integer(number));
    }
    normalize_decimal(raw).map(RawValue::Decimal)
}

impl<'de> Deserialize<'de> for RawValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(RawValueVisitor)
    }
}

struct RawValueVisitor;

impl<'de> Visitor<'de> for RawValueVisitor {
    type Value = RawValue;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E> {
        Ok(RawValue::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
        Ok(RawValue::Integer(value))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E> {
        i64::try_from(value)
            .map(RawValue::Integer)
            .or_else(|_| Ok(RawValue::Decimal(value.to_string())))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        parse_json_number(&value.to_string())
            .ok_or_else(|| de::Error::custom("unsupported JSON number"))
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(RawValue::Null)
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(RawValue::Null)
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E> {
        Ok(RawValue::String {
            value: value.to_string(),
            style: StringStyle::Quoted,
        })
    }

    fn visit_string<E>(self, value: String) -> Result<Self::Value, E> {
        Ok(RawValue::String {
            value,
            style: StringStyle::Quoted,
        })
    }

    fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut items = Vec::new();
        while let Some(item) = sequence.next_element::<RawValue>()? {
            items.push(item);
        }
        Ok(RawValue::Sequence(items))
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let Some(first_key) = map.next_key::<String>()? else {
            return Ok(RawValue::Mapping(Vec::new()));
        };
        if first_key == "$serde_json::private::Number" {
            let raw: String = map.next_value()?;
            return parse_json_number(&raw)
                .ok_or_else(|| de::Error::custom("unsupported JSON number"));
        }

        let mut entries = Vec::new();
        let mut seen = HashSet::new();
        let mut key = first_key;
        loop {
            if !seen.insert(key.clone()) {
                return Err(de::Error::custom(format!(
                    "DADL_DUPLICATE_KEY: duplicate mapping key `{key}`"
                )));
            }
            let value = map.next_value::<RawValue>()?;
            entries.push((key, value));
            match map.next_key::<String>()? {
                Some(next_key) => key = next_key,
                None => break,
            }
        }
        Ok(RawValue::Mapping(entries))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_yaml_error(source: &str, code: &str) {
        let result = parse_document(source, DocumentFormat::Yaml);
        let diagnostics = result.expect_err("document should fail");
        assert!(
            diagnostics.iter().any(|diagnostic| diagnostic.code == code),
            "expected {code}, got {diagnostics:?}"
        );
    }

    #[test]
    fn parses_valid_yaml() {
        let source = "version: 1\napplication:\n  id: demo\n  name: Demo\nentities: {}\n";
        let root = parse_document(source, DocumentFormat::Yaml).unwrap();
        assert_eq!(root.get("version"), Some(&RawValue::Integer(1)));
        assert_eq!(
            root.get("application").and_then(|app| app.get("id")),
            Some(&RawValue::String {
                value: "demo".to_string(),
                style: StringStyle::Plain,
            })
        );
    }

    #[test]
    fn rejects_yaml_anchor_and_alias() {
        let anchor = "version: &v 1\napplication:\n  id: demo\n  name: Demo\nentities: {}\n";
        parse_yaml_error(anchor, "DADL_PARSE_ANCHOR");

        let alias = "version: &v 1\napplication:\n  id: demo\n  name: Demo\nentities: *v\n";
        parse_yaml_error(alias, "DADL_PARSE_ALIAS");
    }

    #[test]
    fn rejects_custom_yaml_tag() {
        let source = "version: !!int 1\napplication:\n  id: demo\n  name: Demo\nentities: {}\n";
        parse_yaml_error(source, "DADL_PARSE_TAG");
    }

    #[test]
    fn rejects_non_string_yaml_key() {
        let source = "version: 1\napplication:\n  id: demo\n  name: Demo\nentities:\n  123:\n    fields: {}\n";
        parse_yaml_error(source, "DADL_PARSE_NON_STRING_KEY");
    }

    #[test]
    fn rejects_duplicate_yaml_key() {
        let source =
            "version: 1\nversion: 1\napplication:\n  id: demo\n  name: Demo\nentities: {}\n";
        parse_yaml_error(source, "DADL_DUPLICATE_KEY");
    }

    #[test]
    fn does_not_convert_yaml_dates() {
        let source = "default: 2026-12-17\n";
        let root = parse_document(source, DocumentFormat::Yaml).unwrap();
        assert_eq!(
            root.get("default"),
            Some(&RawValue::String {
                value: "2026-12-17".to_string(),
                style: StringStyle::Plain,
            })
        );
    }

    #[test]
    fn parses_valid_json_and_rejects_duplicates() {
        let source =
            r#"{"version": 1, "application": {"id": "demo", "name": "Demo"}, "entities": {}}"#;
        let root = parse_document(source, DocumentFormat::Json).unwrap();
        assert_eq!(root.get("version"), Some(&RawValue::Integer(1)));

        let duplicate = r#"{"version": 1, "version": 2}"#;
        let diagnostics = parse_document(duplicate, DocumentFormat::Json).unwrap_err();
        assert_eq!(diagnostics[0].code, "DADL_DUPLICATE_KEY");
    }

    #[test]
    fn preserves_json_decimal_precision() {
        let root = parse_document(r#"{"price": 12.50}"#, DocumentFormat::Json).unwrap();
        assert_eq!(
            root.get("price"),
            Some(&RawValue::Decimal("12.5".to_string()))
        );
    }
}
