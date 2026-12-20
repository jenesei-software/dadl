use dadl_kernel::{ComponentAsset, PluginRegistry};
use dadl_model::Diagnostic;
use dadl_parser::{DocumentFormat, RawValue, parse_document};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

/// Deterministic report returned by static site builds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SiteBuildReport {
    pub pages: Vec<String>,
    pub assets: Vec<String>,
}

#[derive(Debug, Clone)]
struct SiteSpec {
    title: Option<String>,
    lang: String,
    base_path: String,
    head: HeadSpec,
    pages: BTreeMap<String, PageSpec>,
    routes: Vec<RouteSpec>,
    not_found: Option<String>,
    assets: Vec<AssetSpec>,
}

#[derive(Debug, Clone, Default)]
struct HeadSpec {
    meta: Vec<MetaSpec>,
    fonts: Vec<FontSpec>,
    stylesheets: Vec<String>,
    scripts: Vec<String>,
}

#[derive(Debug, Clone)]
struct MetaSpec {
    name: Option<String>,
    property: Option<String>,
    content: String,
}

#[derive(Debug, Clone)]
struct FontSpec {
    family: String,
    weights: Vec<i64>,
    query: Option<String>,
}

#[derive(Debug, Clone)]
struct PageSpec {
    title: Option<String>,
    body: Vec<Node>,
}

#[derive(Debug, Clone)]
enum Node {
    Element {
        tag: String,
        id: Option<String>,
        class: Option<String>,
        attributes: BTreeMap<String, String>,
        text: Option<String>,
        children: Vec<Node>,
    },
    Component {
        path: String,
        name: String,
        props: Option<RawValue>,
    },
}

#[derive(Debug, Clone)]
struct RouteSpec {
    output: String,
    page: String,
}

#[derive(Debug, Clone)]
struct AssetSpec {
    index: usize,
    path: String,
    content: AssetContent,
}

#[derive(Debug, Clone)]
enum AssetContent {
    Inline(String),
    File(String),
}

fn error(diagnostics: &mut Vec<Diagnostic>, path: impl Into<String>, message: impl Into<String>) {
    diagnostics.push(Diagnostic::error("DADL_INVALID_SITE", path, message));
}

fn child_path(path: &str, key: &str) -> String {
    format!("{path}.{key}")
}

fn index_path(path: &str, index: usize) -> String {
    format!("{path}.{index}")
}

fn matches_page_id(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-')
}

fn matches_tag(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
}

fn scalar_string(value: &RawValue) -> Option<String> {
    match value {
        RawValue::String { value, .. } => Some(value.clone()),
        RawValue::Integer(value) => Some(value.to_string()),
        RawValue::Decimal(value) => Some(value.clone()),
        RawValue::Bool(value) => Some(value.to_string()),
        _ => None,
    }
}

fn non_empty_string(
    value: Option<&RawValue>,
    path: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    let Some(value) = value else {
        error(diagnostics, path, "missing required string");
        return None;
    };
    match value.as_str() {
        Some(text) if !text.trim().is_empty() => Some(text.to_string()),
        _ => {
            error(diagnostics, path, "must be a non-empty string");
            None
        }
    }
}

pub(crate) fn validate_site_section(root: &RawValue, diagnostics: &mut Vec<Diagnostic>) {
    let _ = parse_site_section(root, diagnostics);
}

fn parse_site_section(root: &RawValue, diagnostics: &mut Vec<Diagnostic>) -> Option<SiteSpec> {
    let Some(site_value) = root.get("site") else {
        error(diagnostics, "site", "missing required section `site`");
        return None;
    };
    let Some(entries) = site_value.as_mapping() else {
        error(diagnostics, "site", "`site` must be a mapping");
        return None;
    };
    for (key, _) in entries {
        if !matches!(
            key.as_str(),
            "title" | "lang" | "base_path" | "head" | "pages" | "routes" | "not_found" | "assets"
        ) {
            error(
                diagnostics,
                child_path("site", key),
                format!("unknown site property `{key}`"),
            );
        }
    }

    let title = match site_value.get("title") {
        None => None,
        Some(_) => non_empty_string(site_value.get("title"), "site.title", diagnostics),
    };
    let lang = match site_value.get("lang") {
        None => "en".to_string(),
        Some(_) => non_empty_string(site_value.get("lang"), "site.lang", diagnostics)
            .unwrap_or_else(|| "en".to_string()),
    };
    let base_path = match site_value.get("base_path") {
        None => String::new(),
        Some(raw) => match raw.as_str() {
            Some(value) => match normalize_base_path(value) {
                Some(path) => path,
                None => {
                    error(
                        diagnostics,
                        "site.base_path",
                        "site `base_path` must be a safe absolute URL prefix such as `/dadl` or `/`",
                    );
                    String::new()
                }
            },
            None => {
                error(
                    diagnostics,
                    "site.base_path",
                    "`base_path` must be a string",
                );
                String::new()
            }
        },
    };
    let head = parse_head(site_value.get("head"), diagnostics);
    let pages = parse_pages(site_value.get("pages"), diagnostics);
    let routes = parse_routes(site_value.get("routes"), &pages, diagnostics);
    let not_found = match site_value.get("not_found") {
        None => None,
        Some(_) => {
            let page = non_empty_string(site_value.get("not_found"), "site.not_found", diagnostics);
            if let Some(page) = &page
                && !pages.contains_key(page)
            {
                error(
                    diagnostics,
                    "site.not_found",
                    format!("not_found references unknown page `{page}`"),
                );
            }
            page
        }
    };
    let assets = parse_assets(site_value.get("assets"), diagnostics);

    Some(SiteSpec {
        title,
        lang,
        base_path,
        head,
        pages,
        routes,
        not_found,
        assets,
    })
}

fn normalize_base_path(raw: &str) -> Option<String> {
    if raw.is_empty() || raw == "/" {
        return Some(String::new());
    }
    let trimmed = raw.trim_end_matches('/');
    if !trimmed.starts_with('/')
        || trimmed.contains('\\')
        || trimmed.contains('?')
        || trimmed.contains('#')
        || trimmed.contains('*')
        || trimmed.contains("//")
    {
        return None;
    }
    let body = trimmed.strip_prefix('/')?;
    if body.is_empty() {
        return Some(String::new());
    }
    for segment in body.split('/') {
        if segment.is_empty()
            || segment == "."
            || segment == ".."
            || !segment
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
        {
            return None;
        }
    }
    Some(format!("/{body}"))
}

fn parse_head(value: Option<&RawValue>, diagnostics: &mut Vec<Diagnostic>) -> HeadSpec {
    let Some(value) = value else {
        return HeadSpec::default();
    };
    let Some(entries) = value.as_mapping() else {
        error(diagnostics, "site.head", "`head` must be a mapping");
        return HeadSpec::default();
    };
    for (key, _) in entries {
        if !matches!(key.as_str(), "meta" | "fonts" | "stylesheets" | "scripts") {
            error(
                diagnostics,
                child_path("site.head", key),
                format!("unknown site head property `{key}`"),
            );
        }
    }
    let mut head = HeadSpec::default();
    if let Some(meta) = value.get("meta") {
        if let Some(items) = meta.as_sequence() {
            for (index, item) in items.iter().enumerate() {
                let path = index_path("site.head.meta", index);
                let Some(entries) = item.as_mapping() else {
                    error(diagnostics, &path, "meta entry must be a mapping");
                    continue;
                };
                for (key, _) in entries {
                    if !matches!(key.as_str(), "name" | "property" | "content") {
                        error(
                            diagnostics,
                            child_path(&path, key),
                            format!("unknown meta property `{key}`"),
                        );
                    }
                }
                let name = match item.get("name") {
                    None => None,
                    Some(_) => {
                        non_empty_string(item.get("name"), &child_path(&path, "name"), diagnostics)
                    }
                };
                let property = match item.get("property") {
                    None => None,
                    Some(_) => non_empty_string(
                        item.get("property"),
                        &child_path(&path, "property"),
                        diagnostics,
                    ),
                };
                if name.is_none() && property.is_none() {
                    error(
                        diagnostics,
                        &path,
                        "meta entry requires `name` or `property`",
                    );
                }
                let content = item
                    .get("content")
                    .and_then(scalar_string)
                    .unwrap_or_else(|| {
                        error(
                            diagnostics,
                            child_path(&path, "content"),
                            "meta `content` must be a scalar value",
                        );
                        String::new()
                    });
                head.meta.push(MetaSpec {
                    name,
                    property,
                    content,
                });
            }
        } else {
            error(diagnostics, "site.head.meta", "`meta` must be a sequence");
        }
    }
    if let Some(fonts) = value.get("fonts") {
        if let Some(items) = fonts.as_sequence() {
            for (index, item) in items.iter().enumerate() {
                let path = index_path("site.head.fonts", index);
                let Some(entries) = item.as_mapping() else {
                    error(diagnostics, &path, "font entry must be a mapping");
                    continue;
                };
                for (key, _) in entries {
                    if !matches!(key.as_str(), "family" | "weights" | "query") {
                        error(
                            diagnostics,
                            child_path(&path, key),
                            format!("unknown font property `{key}`"),
                        );
                    }
                }
                let family = non_empty_string(
                    item.get("family"),
                    &child_path(&path, "family"),
                    diagnostics,
                );
                let mut weights = Vec::new();
                if let Some(raw_weights) = item.get("weights") {
                    if let Some(items) = raw_weights.as_sequence() {
                        for (weight_index, weight) in items.iter().enumerate() {
                            match weight {
                                RawValue::Integer(value) if *value > 0 => weights.push(*value),
                                _ => error(
                                    diagnostics,
                                    index_path(&child_path(&path, "weights"), weight_index),
                                    "font weight must be a positive integer",
                                ),
                            }
                        }
                    } else {
                        error(
                            diagnostics,
                            child_path(&path, "weights"),
                            "font `weights` must be a sequence of integers",
                        );
                    }
                }
                let query = match item.get("query") {
                    None => None,
                    Some(_) => non_empty_string(
                        item.get("query"),
                        &child_path(&path, "query"),
                        diagnostics,
                    ),
                };
                if let Some(family) = family {
                    head.fonts.push(FontSpec {
                        family,
                        weights,
                        query,
                    });
                }
            }
        } else {
            error(diagnostics, "site.head.fonts", "`fonts` must be a sequence");
        }
    }
    for (key, target) in [
        ("stylesheets", &mut head.stylesheets),
        ("scripts", &mut head.scripts),
    ] {
        let path = child_path("site.head", key);
        let Some(value) = value.get(key) else {
            continue;
        };
        let Some(items) = value.as_sequence() else {
            error(diagnostics, &path, format!("`{key}` must be a sequence"));
            continue;
        };
        for (index, item) in items.iter().enumerate() {
            match item.as_str() {
                Some(text) if !text.trim().is_empty() => target.push(text.to_string()),
                _ => error(
                    diagnostics,
                    index_path(&path, index),
                    format!("{key} entry must be a non-empty string"),
                ),
            }
        }
    }
    head
}

fn parse_pages(
    value: Option<&RawValue>,
    diagnostics: &mut Vec<Diagnostic>,
) -> BTreeMap<String, PageSpec> {
    let Some(value) = value else {
        error(
            diagnostics,
            "site.pages",
            "missing required section `pages`",
        );
        return BTreeMap::new();
    };
    let Some(entries) = value.as_mapping() else {
        error(diagnostics, "site.pages", "`pages` must be a mapping");
        return BTreeMap::new();
    };
    if entries.is_empty() {
        error(
            diagnostics,
            "site.pages",
            "`pages` must declare at least one page",
        );
        return BTreeMap::new();
    }
    let mut pages = BTreeMap::new();
    for (page_id, page_value) in entries {
        let path = child_path("site.pages", page_id);
        if !matches_page_id(page_id) {
            error(
                diagnostics,
                &path,
                format!("page id `{page_id}` must match ^[a-z][a-z0-9_-]*$"),
            );
        }
        let Some(page_entries) = page_value.as_mapping() else {
            error(diagnostics, &path, "page must be a mapping");
            continue;
        };
        for (key, _) in page_entries {
            if !matches!(key.as_str(), "title" | "body") {
                error(
                    diagnostics,
                    child_path(&path, key),
                    format!("unknown page property `{key}`"),
                );
            }
        }
        let title = match page_value.get("title") {
            None => None,
            Some(_) => non_empty_string(
                page_value.get("title"),
                &child_path(&path, "title"),
                diagnostics,
            ),
        };
        let body_path = child_path(&path, "body");
        let body = match page_value.get("body") {
            None => {
                error(diagnostics, &body_path, "missing required `body` sequence");
                Vec::new()
            }
            Some(body_value) => match body_value.as_sequence() {
                Some(items) => items
                    .iter()
                    .enumerate()
                    .filter_map(|(index, item)| {
                        parse_node(item, &index_path(&body_path, index), 0, diagnostics)
                    })
                    .collect(),
                None => {
                    error(diagnostics, &body_path, "`body` must be a sequence");
                    Vec::new()
                }
            },
        };
        pages.insert(page_id.clone(), PageSpec { title, body });
    }
    pages
}

fn parse_node(
    value: &RawValue,
    path: &str,
    depth: usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<Node> {
    if depth >= 64 {
        error(
            diagnostics,
            path,
            "site node nesting exceeds maximum depth 64",
        );
        return None;
    }
    let Some(entries) = value.as_mapping() else {
        error(diagnostics, path, "site node must be a mapping");
        return None;
    };
    if value.get("element").is_some() && value.get("component").is_some() {
        error(
            diagnostics,
            path,
            "site node must declare either `element` or `component`, not both",
        );
        return None;
    }
    if let Some(raw_component) = value.get("component") {
        for (key, _) in entries {
            if !matches!(key.as_str(), "component" | "props") {
                error(
                    diagnostics,
                    child_path(path, key),
                    format!("unknown component node property `{key}`"),
                );
            }
        }
        let name = match raw_component.as_str() {
            Some(name)
                if !name.is_empty()
                    && name
                        .chars()
                        .next()
                        .is_some_and(|ch| ch.is_ascii_lowercase())
                    && name.chars().all(|ch| {
                        ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-'
                    }) =>
            {
                name.to_string()
            }
            Some(name) => {
                error(
                    diagnostics,
                    child_path(path, "component"),
                    format!("component name `{name}` must match ^[a-z][a-z0-9_-]*$"),
                );
                return None;
            }
            None => {
                error(
                    diagnostics,
                    child_path(path, "component"),
                    "`component` must be a non-empty string",
                );
                return None;
            }
        };
        let props = match value.get("props") {
            None => None,
            Some(raw) if raw.as_mapping().is_some() => Some(raw.clone()),
            Some(_) => {
                error(
                    diagnostics,
                    child_path(path, "props"),
                    "component `props` must be a mapping",
                );
                None
            }
        };
        return Some(Node::Component {
            path: path.to_string(),
            name,
            props,
        });
    }
    for (key, _) in entries {
        if !matches!(
            key.as_str(),
            "element" | "id" | "class" | "attributes" | "text" | "children"
        ) {
            error(
                diagnostics,
                child_path(path, key),
                format!("unknown site node property `{key}`"),
            );
        }
    }
    let tag = match value.get("element").and_then(RawValue::as_str) {
        Some(tag) if matches_tag(tag) => tag.to_string(),
        Some(tag) => {
            error(
                diagnostics,
                child_path(path, "element"),
                format!("element tag `{tag}` must match ^[a-z][a-z0-9-]*$"),
            );
            return None;
        }
        None => {
            error(
                diagnostics,
                child_path(path, "element"),
                "site node requires a lowercase `element` tag",
            );
            return None;
        }
    };
    let id = match value.get("id") {
        None => None,
        Some(_) => non_empty_string(value.get("id"), &child_path(path, "id"), diagnostics),
    };
    let class = match value.get("class") {
        None => None,
        Some(_) => non_empty_string(value.get("class"), &child_path(path, "class"), diagnostics),
    };
    let mut attributes = BTreeMap::new();
    if let Some(raw_attrs) = value.get("attributes") {
        let attrs_path = child_path(path, "attributes");
        if let Some(attr_entries) = raw_attrs.as_mapping() {
            for (key, attr_value) in attr_entries {
                if key.trim().is_empty() {
                    error(
                        diagnostics,
                        child_path(&attrs_path, key),
                        "attribute name must not be empty",
                    );
                    continue;
                }
                match scalar_string(attr_value) {
                    Some(text) => {
                        attributes.insert(key.clone(), text);
                    }
                    None => error(
                        diagnostics,
                        child_path(&attrs_path, key),
                        "attribute value must be a scalar",
                    ),
                }
            }
        } else {
            error(diagnostics, &attrs_path, "`attributes` must be a mapping");
        }
    }
    let text = match value.get("text") {
        None => None,
        Some(raw) => match scalar_string(raw) {
            Some(text) => Some(text),
            None => {
                error(
                    diagnostics,
                    child_path(path, "text"),
                    "node `text` must be a scalar",
                );
                None
            }
        },
    };
    let children = match value.get("children") {
        None => Vec::new(),
        Some(raw) => match raw.as_sequence() {
            Some(items) => items
                .iter()
                .enumerate()
                .filter_map(|(index, item)| {
                    parse_node(
                        item,
                        &index_path(&child_path(path, "children"), index),
                        depth + 1,
                        diagnostics,
                    )
                })
                .collect(),
            None => {
                error(
                    diagnostics,
                    child_path(path, "children"),
                    "`children` must be a sequence",
                );
                Vec::new()
            }
        },
    };
    Some(Node::Element {
        tag,
        id,
        class,
        attributes,
        text,
        children,
    })
}

fn parse_routes(
    value: Option<&RawValue>,
    pages: &BTreeMap<String, PageSpec>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<RouteSpec> {
    let Some(value) = value else {
        error(
            diagnostics,
            "site.routes",
            "missing required section `routes`",
        );
        return Vec::new();
    };
    let Some(items) = value.as_sequence() else {
        error(diagnostics, "site.routes", "`routes` must be a sequence");
        return Vec::new();
    };
    if items.is_empty() {
        error(
            diagnostics,
            "site.routes",
            "`routes` must declare at least one route",
        );
    }
    let mut routes = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, item) in items.iter().enumerate() {
        let path = index_path("site.routes", index);
        let Some(entries) = item.as_mapping() else {
            error(diagnostics, &path, "route must be a mapping");
            continue;
        };
        for (key, _) in entries {
            if !matches!(key.as_str(), "path" | "page") {
                error(
                    diagnostics,
                    child_path(&path, key),
                    format!("unknown route property `{key}`"),
                );
            }
        }
        let raw_path = non_empty_string(item.get("path"), &child_path(&path, "path"), diagnostics);
        let page = non_empty_string(item.get("page"), &child_path(&path, "page"), diagnostics);
        let normalized = raw_path.as_deref().and_then(|raw| {
            match normalize_route_path(raw) {
                Some(value) => Some(value),
                None => {
                    error(
                        diagnostics,
                        child_path(&path, "path"),
                        format!(
                            "route path `{raw}` must be a safe absolute path without `..`, queries, or wildcards"
                        ),
                    );
                    None
                }
            }
        });
        if let Some(page) = &page
            && !pages.contains_key(page)
        {
            error(
                diagnostics,
                child_path(&path, "page"),
                format!("route references unknown page `{page}`"),
            );
        }
        if let Some((normalized, output)) = normalized {
            if !seen.insert(normalized.clone()) {
                error(
                    diagnostics,
                    child_path(&path, "path"),
                    format!("duplicate route path `{normalized}`"),
                );
                continue;
            }
            if let Some(page) = page {
                routes.push(RouteSpec { output, page });
            }
        }
    }
    routes
}

fn normalize_route_path(path: &str) -> Option<(String, String)> {
    if !path.starts_with('/')
        || path.contains('\\')
        || path.contains('?')
        || path.contains('#')
        || path.contains('*')
        || path.contains("//")
    {
        return None;
    }
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return Some(("/".to_string(), "index.html".to_string()));
    }
    let body = trimmed.strip_prefix('/')?;
    if body.is_empty() {
        return Some(("/".to_string(), "index.html".to_string()));
    }
    for segment in body.split('/') {
        if segment.is_empty()
            || segment == "."
            || segment == ".."
            || !segment
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
        {
            return None;
        }
    }
    Some((format!("/{body}"), format!("{body}/index.html")))
}

fn is_safe_relative_path(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.contains('\\') || path.ends_with('/') {
        return false;
    }
    path.split('/').all(|segment| {
        !segment.is_empty()
            && segment != "."
            && segment != ".."
            && segment
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
    })
}

fn parse_assets(value: Option<&RawValue>, diagnostics: &mut Vec<Diagnostic>) -> Vec<AssetSpec> {
    let Some(value) = value else {
        return Vec::new();
    };
    let Some(items) = value.as_sequence() else {
        error(diagnostics, "site.assets", "`assets` must be a sequence");
        return Vec::new();
    };
    let mut assets = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, item) in items.iter().enumerate() {
        let item_path = index_path("site.assets", index);
        let Some(entries) = item.as_mapping() else {
            error(diagnostics, &item_path, "asset must be a mapping");
            continue;
        };
        for (key, _) in entries {
            if !matches!(key.as_str(), "path" | "content" | "file") {
                error(
                    diagnostics,
                    child_path(&item_path, key),
                    format!("unknown asset property `{key}`"),
                );
            }
        }
        let asset_path = match non_empty_string(
            item.get("path"),
            &child_path(&item_path, "path"),
            diagnostics,
        ) {
            Some(value) if is_safe_relative_path(&value) => Some(value),
            Some(value) => {
                error(
                    diagnostics,
                    child_path(&item_path, "path"),
                    format!("asset path `{value}` must be a safe relative path"),
                );
                None
            }
            None => None,
        };
        let content_value = item.get("content");
        let file_value = item.get("file");
        let content = match (content_value, file_value) {
            (Some(RawValue::String { value: content, .. }), None) => {
                Some(AssetContent::Inline(content.clone()))
            }
            (None, Some(RawValue::String { value: file, .. })) if is_safe_relative_path(file) => {
                Some(AssetContent::File(file.clone()))
            }
            (None, Some(RawValue::String { value: file, .. })) => {
                error(
                    diagnostics,
                    child_path(&item_path, "file"),
                    format!("asset source `{file}` must be a safe relative path"),
                );
                None
            }
            (Some(_), Some(_)) => {
                error(
                    diagnostics,
                    &item_path,
                    "asset must declare exactly one of `content` or `file`",
                );
                None
            }
            (None, None) => {
                error(
                    diagnostics,
                    &item_path,
                    "asset must declare `content` or `file`",
                );
                None
            }
            (Some(_), None) => {
                error(
                    diagnostics,
                    child_path(&item_path, "content"),
                    "asset `content` must be a string",
                );
                None
            }
            (None, Some(_)) => {
                error(
                    diagnostics,
                    child_path(&item_path, "file"),
                    "asset `file` must be a string",
                );
                None
            }
        };
        if let Some(asset_path) = asset_path {
            if !seen.insert(asset_path.clone()) {
                error(
                    diagnostics,
                    child_path(&item_path, "path"),
                    format!("duplicate asset path `{asset_path}`"),
                );
                continue;
            }
            if let Some(content) = content {
                assets.push(AssetSpec {
                    index,
                    path: asset_path,
                    content,
                });
            }
        }
    }
    assets
}

/// Validate and build a static site from DADL source into `out_dir`.
pub fn build_site(
    source: &str,
    format: DocumentFormat,
    model_dir: Option<&Path>,
    out_dir: &Path,
) -> Result<SiteBuildReport, Vec<Diagnostic>> {
    build_site_with_registry(source, format, model_dir, out_dir, &PluginRegistry::new())
}

/// Validate and build a static site with plugin component renderers from `registry`.
pub fn build_site_with_registry(
    source: &str,
    format: DocumentFormat,
    model_dir: Option<&Path>,
    out_dir: &Path,
    registry: &PluginRegistry,
) -> Result<SiteBuildReport, Vec<Diagnostic>> {
    build_site_with_registry_and_base_path(source, format, model_dir, out_dir, registry, None)
}

/// Validate and build a static site with an optional public URL base path override.
pub fn build_site_with_registry_and_base_path(
    source: &str,
    format: DocumentFormat,
    model_dir: Option<&Path>,
    out_dir: &Path,
    registry: &PluginRegistry,
    base_path_override: Option<&str>,
) -> Result<SiteBuildReport, Vec<Diagnostic>> {
    let root = parse_document(source, format)?;
    let mut diagnostics = Vec::new();
    let Some(mut site) = parse_site_section(&root, &mut diagnostics) else {
        return Err(diagnostics);
    };
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    if let Some(raw) = base_path_override {
        match normalize_base_path(raw) {
            Some(path) => site.base_path = path,
            None => {
                return Err(vec![Diagnostic::error(
                    "DADL_INVALID_SITE",
                    "site.base_path",
                    "base path must be a safe absolute URL prefix such as `/dadl` or `/`",
                )]);
            }
        }
    }

    let base_dir = model_dir.unwrap_or_else(|| Path::new("."));
    let mut prepared_assets = Vec::with_capacity(site.assets.len());
    for asset in &site.assets {
        let bytes = match &asset.content {
            AssetContent::Inline(content) => content.as_bytes().to_vec(),
            AssetContent::File(file) => {
                let source_path = base_dir.join(file);
                match fs::read(&source_path) {
                    Ok(bytes) => bytes,
                    Err(io_error) => {
                        error(
                            &mut diagnostics,
                            format!("site.assets.{}.file", asset.index),
                            format!(
                                "cannot read asset source `{}`: {io_error}",
                                source_path.display()
                            ),
                        );
                        continue;
                    }
                }
            }
        };
        prepared_assets.push((asset.path.clone(), bytes));
    }
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }

    let mut prepared_pages = Vec::new();
    let mut component_assets: Vec<(String, Vec<u8>)> = Vec::new();
    let mut rendered_pages: Vec<(&str, &str)> = Vec::new();
    for route in &site.routes {
        rendered_pages.push((route.output.as_str(), route.page.as_str()));
    }
    if let Some(not_found) = &site.not_found {
        rendered_pages.push(("404.html", not_found.as_str()));
    }
    for (output, page_id) in rendered_pages {
        let page = &site.pages[page_id];
        match render_page(&site, page, registry) {
            Ok((html, assets)) => {
                if prepared_pages
                    .iter()
                    .any(|(existing, _): &(String, String)| existing == output)
                {
                    return Err(vec![Diagnostic::error(
                        "DADL_INVALID_SITE",
                        "site.not_found",
                        format!("duplicate site output path `{output}`"),
                    )]);
                }
                for asset in assets {
                    component_assets.push((asset.path, asset.content));
                }
                prepared_pages.push((output.to_string(), html));
            }
            Err(diagnostic) => return Err(vec![diagnostic]),
        }
    }

    let mut all_assets: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (path, bytes) in prepared_assets.into_iter().chain(component_assets) {
        if let Some(existing) = all_assets.get(&path)
            && existing != &bytes
        {
            return Err(vec![Diagnostic::error(
                "DADL_INVALID_SITE",
                "site.assets",
                format!("duplicate asset path `{path}` with different content"),
            )]);
        }
        all_assets.insert(path, bytes);
    }

    if let Err(error) = fs::create_dir_all(out_dir) {
        return Err(vec![Diagnostic::error(
            "DADL_SITE_BUILD_ERROR",
            "out",
            format!(
                "cannot create output directory `{}`: {error}",
                out_dir.display()
            ),
        )]);
    }

    let mut pages = Vec::new();
    for (path, html) in prepared_pages {
        let target = out_dir.join(&path);
        if let Err(error) = write_output(&target, html.as_bytes(), out_dir) {
            return Err(vec![error]);
        }
        pages.push(path);
    }
    let mut assets = Vec::new();
    for (path, bytes) in all_assets {
        let target = out_dir.join(&path);
        if let Err(error) = write_output(&target, &bytes, out_dir) {
            return Err(vec![error]);
        }
        assets.push(path);
    }
    pages.sort();
    assets.sort();
    Ok(SiteBuildReport { pages, assets })
}

fn write_output(target: &Path, bytes: &[u8], out_dir: &Path) -> Result<(), Diagnostic> {
    if let Some(parent) = target.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(Diagnostic::error(
            "DADL_SITE_BUILD_ERROR",
            "out",
            format!("cannot create directory `{}`: {error}", parent.display()),
        ));
    }
    if target.strip_prefix(out_dir).is_err() {
        return Err(Diagnostic::error(
            "DADL_SITE_BUILD_ERROR",
            "out",
            format!(
                "output path `{}` escapes output directory",
                target.display()
            ),
        ));
    }
    fs::write(target, bytes).map_err(|error| {
        Diagnostic::error(
            "DADL_SITE_BUILD_ERROR",
            "out",
            format!("cannot write `{}`: {error}", target.display()),
        )
    })
}

fn render_page(
    site: &SiteSpec,
    page: &PageSpec,
    registry: &PluginRegistry,
) -> Result<(String, Vec<ComponentAsset>), Diagnostic> {
    let mut body = String::new();
    let mut head_extra = String::new();
    let mut assets = Vec::new();
    for node in &page.body {
        render_node(
            node,
            0,
            registry,
            &site.base_path,
            &mut body,
            &mut head_extra,
            &mut assets,
        )?;
    }
    let title = page
        .title
        .as_deref()
        .or(site.title.as_deref())
        .unwrap_or("Site");
    let mut html = String::new();
    html.push_str("<!doctype html>\n<html lang=\"");
    html.push_str(&escape_attr(&site.lang));
    html.push_str("\">\n<head>\n<meta charset=\"utf-8\">\n");
    for meta in &site.head.meta {
        html.push_str("<meta ");
        if let Some(name) = &meta.name {
            html.push_str("name=\"");
            html.push_str(&escape_attr(name));
            html.push_str("\" ");
        }
        if let Some(property) = &meta.property {
            html.push_str("property=\"");
            html.push_str(&escape_attr(property));
            html.push_str("\" ");
        }
        html.push_str("content=\"");
        html.push_str(&escape_attr(&meta.content));
        html.push_str("\">\n");
    }
    if !site.head.fonts.is_empty() {
        html.push_str("<link rel=\"preconnect\" href=\"https://fonts.googleapis.com\">\n");
        html.push_str("<link rel=\"preconnect\" href=\"https://fonts.gstatic.com\" crossorigin>\n");
        for font in &site.head.fonts {
            let query = match &font.query {
                Some(query) => query.clone(),
                None => {
                    let family = font.family.replace(' ', "+");
                    if font.weights.is_empty() {
                        family
                    } else {
                        let weights: Vec<String> =
                            font.weights.iter().map(i64::to_string).collect();
                        format!("{family}:wght@{}", weights.join(";"))
                    }
                }
            };
            html.push_str("<link href=\"https://fonts.googleapis.com/css2?family=");
            html.push_str(&escape_attr(&query));
            html.push_str("&display=swap\" rel=\"stylesheet\">\n");
        }
    }
    for stylesheet in &site.head.stylesheets {
        html.push_str("<link rel=\"stylesheet\" href=\"");
        html.push_str(&escape_attr(&rebase_url(&site.base_path, stylesheet)));
        html.push_str("\">\n");
    }
    for script in &site.head.scripts {
        html.push_str("<script src=\"");
        html.push_str(&escape_attr(&rebase_url(&site.base_path, script)));
        html.push_str("\" defer></script>\n");
    }
    html.push_str("<title>");
    html.push_str(&escape_text(title));
    html.push_str("</title>\n");
    html.push_str(&head_extra);
    html.push_str("</head>\n<body>\n");
    html.push_str(&body);
    html.push_str("</body>\n</html>\n");
    Ok((html, assets))
}

fn append_component_html(out: &mut String, html: &str, depth: usize) {
    let indent = "  ".repeat(depth);
    for line in html.lines() {
        if line.is_empty() {
            out.push('\n');
        } else {
            out.push_str(&indent);
            out.push_str(line);
            out.push('\n');
        }
    }
}

fn render_node(
    node: &Node,
    depth: usize,
    registry: &PluginRegistry,
    base_path: &str,
    out: &mut String,
    head_extra: &mut String,
    assets: &mut Vec<ComponentAsset>,
) -> Result<(), Diagnostic> {
    let indent = "  ".repeat(depth);
    match node {
        Node::Component { path, name, props } => {
            let rendered = registry
                .render_component(name, props.as_ref())
                .map_err(|diagnostic| {
                    Diagnostic::error(
                        "DADL_INVALID_SITE",
                        path,
                        format!("component `{name}` render failed: {}", diagnostic.message),
                    )
                })?
                .ok_or_else(|| {
                    Diagnostic::error(
                        "DADL_INVALID_SITE",
                        path,
                        format!("unknown component `{name}`"),
                    )
                })?;
            for asset in &rendered.assets {
                if !is_safe_relative_path(&asset.path) {
                    return Err(Diagnostic::error(
                        "DADL_INVALID_SITE",
                        path,
                        format!(
                            "component `{name}` returned unsafe asset path `{}`",
                            asset.path
                        ),
                    ));
                }
            }
            head_extra.push_str(&rebase_html_attr_urls(&rendered.head_html, base_path));
            let html = rebase_html_attr_urls(&rendered.html, base_path);
            append_component_html(out, &html, depth);
            assets.extend(rendered.assets);
        }
        Node::Element {
            tag,
            id,
            class,
            attributes,
            text,
            children,
        } => {
            out.push_str(&indent);
            out.push('<');
            out.push_str(tag);
            if let Some(id) = id {
                out.push_str(" id=\"");
                out.push_str(&escape_attr(id));
                out.push('"');
            }
            if let Some(class) = class {
                out.push_str(" class=\"");
                out.push_str(&escape_attr(class));
                out.push('"');
            }
            for (key, value) in attributes {
                out.push(' ');
                out.push_str(key);
                out.push_str("=\"");
                let rendered_value = if matches!(key.as_str(), "href" | "src") {
                    rebase_url(base_path, value)
                } else {
                    value.clone()
                };
                out.push_str(&escape_attr(&rendered_value));
                out.push('"');
            }
            out.push('>');
            if VOID_ELEMENTS.contains(&tag.as_str()) {
                out.push('\n');
                return Ok(());
            }
            if let Some(text) = text {
                out.push_str(&escape_text(text));
            }
            if !children.is_empty() {
                out.push('\n');
                for child in children {
                    render_node(
                        child,
                        depth + 1,
                        registry,
                        base_path,
                        out,
                        head_extra,
                        assets,
                    )?;
                }
                out.push_str(&indent);
            }
            out.push_str("</");
            out.push_str(tag);
            out.push_str(">\n");
        }
    }
    Ok(())
}

fn rebase_url(base_path: &str, value: &str) -> String {
    if base_path.is_empty() {
        return value.to_string();
    }
    if value.starts_with('/') && !value.starts_with("//") {
        format!("{base_path}{value}")
    } else {
        value.to_string()
    }
}

fn rebase_html_attr_urls(html: &str, base_path: &str) -> String {
    if base_path.is_empty() {
        return html.to_string();
    }
    let mut output = String::with_capacity(html.len());
    let mut rest = html;
    loop {
        let next_href = rest.find("href=\"");
        let next_src = rest.find("src=\"");
        let next = match (next_href, next_src) {
            (Some(left), Some(right)) => Some(if left <= right {
                (left, "href=\"".len())
            } else {
                (right, "src=\"".len())
            }),
            (Some(left), None) => Some((left, "href=\"".len())),
            (None, Some(right)) => Some((right, "src=\"".len())),
            (None, None) => None,
        };
        let Some((position, attr_len)) = next else {
            output.push_str(rest);
            break;
        };
        let value_start = position + attr_len;
        output.push_str(&rest[..value_start]);
        let Some(end) = rest[value_start..].find('"') else {
            output.push_str(&rest[value_start..]);
            break;
        };
        let value = &rest[value_start..value_start + end];
        if value.starts_with('/') && !value.starts_with("//") {
            output.push_str(base_path);
        }
        output.push_str(value);
        output.push('"');
        rest = &rest[value_start + end + 1..];
    }
    output
}

fn escape_attr(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn escape_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!("dadl-site-{label}-{}-{nanos}", std::process::id()))
    }

    const SITE: &str = r#"
version: 1
application:
  id: site-demo
  name: Site Demo
site:
  title: Demo & Co
  lang: en
  head:
    meta:
      - name: viewport
        content: width=device-width, initial-scale=1
    fonts:
      - family: Bricolage Grotesque
        query: Bricolage+Grotesque:opsz,wght@12..96,800
    stylesheets: [/styles.css]
    scripts: [/app.js]
  pages:
    landing:
      title: Landing
      body:
        - element: main
          id: stage
          class: stage
          attributes:
            data-label: "A & B"
          children:
            - element: h1
              text: "DADL <site>"
            - element: img
              attributes:
                src: /logo.png
    about:
      body:
        - element: p
          text: About
  routes:
    - path: /
      page: landing
    - path: /about/
      page: about
  assets:
    - path: styles.css
      content: "body { color: red; }"
    - path: app.js
      content: "console.log('ok');"
"#;

    #[test]
    fn builds_pages_and_escapes_content() {
        let out = temp_dir("build");
        let report = build_site(SITE, DocumentFormat::Yaml, None, &out).expect("build site");
        assert_eq!(report.pages, vec!["about/index.html", "index.html"]);
        assert_eq!(report.assets, vec!["app.js", "styles.css"]);
        let index = fs::read_to_string(out.join("index.html")).expect("index");
        assert!(index.contains("<html lang=\"en\">"));
        assert!(index.contains("<title>Landing</title>"));
        assert!(
            index.contains(
                "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">"
            )
        );
        assert!(index.contains("https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wght@12..96,800&display=swap"));
        assert!(index.contains("<link rel=\"stylesheet\" href=\"/styles.css\">"));
        assert!(index.contains("<script src=\"/app.js\" defer></script>"));
        assert!(index.contains("id=\"stage\" class=\"stage\" data-label=\"A &amp; B\""));
        assert!(index.contains("DADL &lt;site&gt;"));
        assert!(index.contains("<img src=\"/logo.png\">"));
        let about = fs::read_to_string(out.join("about/index.html")).expect("about");
        assert!(about.contains("<title>Demo &amp; Co</title>"));
        assert!(about.contains("<p>About</p>"));
        assert_eq!(
            fs::read_to_string(out.join("styles.css")).unwrap(),
            "body { color: red; }"
        );
        let _ = fs::remove_dir_all(out);
    }

    #[test]
    fn copies_file_assets_relative_to_model_dir() {
        let dir = temp_dir("assets");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("logo.png"), [1u8, 2, 3, 4]).unwrap();
        let source = r#"
version: 1
application:
  id: site-assets
  name: Site Assets
site:
  pages:
    home:
      body:
        - element: p
          text: Home
  routes:
    - path: /
      page: home
  assets:
    - path: images/logo.png
      file: logo.png
"#;
        let out = temp_dir("assets-out");
        let report = build_site(source, DocumentFormat::Yaml, Some(&dir), &out).expect("build");
        assert_eq!(report.assets, vec!["images/logo.png"]);
        assert_eq!(
            fs::read(out.join("images/logo.png")).unwrap(),
            vec![1, 2, 3, 4]
        );
        let _ = fs::remove_dir_all(dir);
        let _ = fs::remove_dir_all(out);
    }

    #[test]
    fn missing_file_asset_fails_with_diagnostic() {
        let out = temp_dir("missing");
        let source = r#"
version: 1
application:
  id: site-missing
  name: Site Missing
site:
  pages:
    home:
      body:
        - element: p
          text: Home
  routes:
    - path: /
      page: home
  assets:
    - path: missing.css
      file: nope.css
"#;
        let diagnostics =
            build_site(source, DocumentFormat::Yaml, None, &out).expect_err("missing asset");
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_SITE"
                && diagnostic.path == "site.assets.0.file"
                && diagnostic.message.contains("cannot read asset source")
        }));
        assert!(!out.exists());
    }

    #[test]
    fn builds_not_found_page_and_rejects_invalid_reference() {
        let source = r#"
version: 1
application:
  id: site-not-found
  name: Site Not Found
site:
  title: Demo
  pages:
    home:
      body:
        - element: main
          text: Home
    missing:
      title: Missing
      body:
        - element: main
          class: not-found-page
          children:
            - element: h1
              text: Page not found
            - element: a
              attributes:
                href: /docs
              text: Documentation
  routes:
    - path: /
      page: home
  not_found: missing
"#;
        let out = temp_dir("not-found");
        let report = build_site(source, DocumentFormat::Yaml, None, &out).expect("build site");
        assert_eq!(report.pages, vec!["404.html", "index.html"]);
        let not_found = fs::read_to_string(out.join("404.html")).expect("404 page");
        assert!(not_found.contains("<title>Missing</title>"));
        assert!(not_found.contains("<main class=\"not-found-page\">"));
        assert!(not_found.contains("<h1>Page not found</h1>"));
        assert!(not_found.contains("<a href=\"/docs\">Documentation</a>"));
        let _ = fs::remove_dir_all(out);

        let invalid = source.replace("not_found: missing", "not_found: ghost");
        let diagnostics = build_site(
            &invalid,
            DocumentFormat::Yaml,
            None,
            &temp_dir("not-found-invalid"),
        )
        .expect_err("unknown not_found page");
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_SITE"
                && diagnostic.path == "site.not_found"
                && diagnostic.message.contains("unknown page `ghost`")
        }));
    }

    struct TestComponentPlugin {
        asset_path: &'static str,
    }

    impl dadl_kernel::Plugin for TestComponentPlugin {
        fn manifest(&self) -> dadl_kernel::PluginManifest {
            dadl_kernel::PluginManifest::new(
                "test/site-component",
                "0.1.0",
                "^0.1",
                "Site component test plugin",
                &[],
            )
        }

        fn render_component(
            &self,
            component: &str,
            props: Option<&RawValue>,
        ) -> Result<Option<dadl_kernel::ComponentRender>, Diagnostic> {
            if component != "badge" {
                return Ok(None);
            }
            let label = props
                .and_then(|props| props.get("label"))
                .and_then(RawValue::as_str)
                .unwrap_or("badge");
            Ok(Some(dadl_kernel::ComponentRender {
                html: format!("<span class=\"badge\">{}</span>", escape_text(label)),
                head_html: "<link rel=\"stylesheet\" href=\"/assets/badge.css\">\n".to_string(),
                assets: vec![ComponentAsset {
                    path: self.asset_path.to_string(),
                    content: b".badge { color: red; }".to_vec(),
                }],
            }))
        }
    }

    fn component_source() -> &'static str {
        r#"
version: 1
application:
  id: site-component
  name: Site Component
site:
  pages:
    home:
      body:
        - element: main
          children:
            - component: badge
              props:
                label: "A & B"
            - component: badge
              props:
                label: Second
  routes:
    - path: /
      page: home
"#
    }

    #[test]
    fn renders_component_nodes_and_dedupes_assets() {
        let mut registry = PluginRegistry::new();
        registry
            .register_plugin(std::sync::Arc::new(TestComponentPlugin {
                asset_path: "assets/badge.css",
            }))
            .expect("register");
        let out = temp_dir("component");
        let report = build_site_with_registry(
            component_source(),
            DocumentFormat::Yaml,
            None,
            &out,
            &registry,
        )
        .expect("build component site");
        assert_eq!(report.pages, vec!["index.html"]);
        assert_eq!(report.assets, vec!["assets/badge.css"]);
        let html = fs::read_to_string(out.join("index.html")).expect("index");
        assert!(html.contains("<span class=\"badge\">A &amp; B</span>"));
        assert!(html.contains("<span class=\"badge\">Second</span>"));
        assert!(html.contains("<link rel=\"stylesheet\" href=\"/assets/badge.css\">"));
        assert!(html.contains("<link rel=\"stylesheet\" href=\"/assets/badge.css\">"));
        assert_eq!(
            fs::read_to_string(out.join("assets/badge.css")).unwrap(),
            ".badge { color: red; }"
        );
        let _ = fs::remove_dir_all(out);
    }

    #[test]
    fn rejects_unknown_component_and_unsafe_component_asset_before_writes() {
        let out = temp_dir("unknown-component");
        let diagnostics = build_site(component_source(), DocumentFormat::Yaml, None, &out)
            .expect_err("no component renderer");
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_SITE"
                && diagnostic.path == "site.pages.home.body.0.children.0"
                && diagnostic.message.contains("unknown component `badge`")
        }));
        assert!(!out.exists());

        let mut registry = PluginRegistry::new();
        registry
            .register_plugin(std::sync::Arc::new(TestComponentPlugin {
                asset_path: "../escape.css",
            }))
            .expect("register");
        let out = temp_dir("unsafe-component");
        let diagnostics = build_site_with_registry(
            component_source(),
            DocumentFormat::Yaml,
            None,
            &out,
            &registry,
        )
        .expect_err("unsafe asset path");
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_SITE"
                && diagnostic
                    .message
                    .contains("unsafe asset path `../escape.css`")
        }));
        assert!(!out.exists());
    }

    #[test]
    fn applies_site_base_path_to_root_relative_urls() {
        let source = r#"
version: 1
application:
  id: site-base
  name: Site Base
site:
  title: Site Base
  base_path: /dadl/
  head:
    stylesheets: [/styles.css, https://cdn.example/style.css]
    scripts: [/app.js, //cdn.example/app.js]
  pages:
    home:
      body:
        - element: main
          children:
            - element: a
              attributes:
                href: /docs
                data-id: keep
              text: Docs
            - element: img
              attributes:
                src: /logo.png
            - element: img
              attributes:
                src: relative.png
            - element: img
              attributes:
                src: //cdn.example/logo.png
            - element: a
              attributes:
                href: https://example.com
              text: External
  routes:
    - path: /
      page: home
  assets:
    - path: styles.css
      content: "body { color: red; }"
"#;
        let out = temp_dir("base-path");
        let report = build_site(source, DocumentFormat::Yaml, None, &out).expect("build site");
        assert_eq!(report.pages, vec!["index.html"]);
        assert_eq!(report.assets, vec!["styles.css"]);
        let html = fs::read_to_string(out.join("index.html")).expect("index");
        assert!(html.contains("<link rel=\"stylesheet\" href=\"/dadl/styles.css\">"));
        assert!(html.contains("<script src=\"/dadl/app.js\" defer></script>"));
        assert!(html.contains("https://cdn.example/style.css"));
        assert!(html.contains("//cdn.example/app.js"));
        assert!(html.contains("data-id=\"keep\""));
        assert!(html.contains("href=\"/dadl/docs\""));
        assert!(html.contains("src=\"/dadl/logo.png\""));
        assert!(html.contains("src=\"relative.png\""));
        assert!(html.contains("src=\"//cdn.example/logo.png\""));
        assert!(html.contains("href=\"https://example.com\""));
        let _ = fs::remove_dir_all(out);

        let invalid_out = temp_dir("base-path-invalid");
        let invalid = source.replace("base_path: /dadl/", "base_path: dadl");
        let diagnostics = build_site(&invalid, DocumentFormat::Yaml, None, &invalid_out)
            .expect_err("invalid base path");
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_SITE" && diagnostic.path == "site.base_path"
        }));
        assert!(!invalid_out.exists());
    }

    #[test]
    fn applies_base_path_override_and_rebases_component_markup() {
        let mut registry = PluginRegistry::new();
        registry
            .register_plugin(std::sync::Arc::new(TestComponentPlugin {
                asset_path: "assets/badge.css",
            }))
            .expect("register");
        let out = temp_dir("base-path-component");
        let report = build_site_with_registry_and_base_path(
            component_source(),
            DocumentFormat::Yaml,
            None,
            &out,
            &registry,
            Some("/override/"),
        )
        .expect("build with override");
        assert_eq!(report.assets, vec!["assets/badge.css"]);
        let html = fs::read_to_string(out.join("index.html")).expect("index");
        assert!(html.contains("<link rel=\"stylesheet\" href=\"/override/assets/badge.css\">"));
        assert!(!html.contains("href=\"/assets/badge.css\""));
        let _ = fs::remove_dir_all(out);

        let invalid_out = temp_dir("base-path-override-invalid");
        let diagnostics = build_site_with_registry_and_base_path(
            component_source(),
            DocumentFormat::Yaml,
            None,
            &invalid_out,
            &registry,
            Some("../escape"),
        )
        .expect_err("invalid override");
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_SITE" && diagnostic.path == "site.base_path"
        }));
        assert!(!invalid_out.exists());
    }
}
