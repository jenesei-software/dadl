use dadl_model::Diagnostic;
use dadl_parser::{DocumentFormat, RawValue, parse_document};
use pulldown_cmark::{Options, Parser, html};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const DOCS_CSS: &str = r#":root {
  --bg: #0e0f12;
  --ink: #f3f2ee;
  --display: "Bricolage Grotesque", "Segoe UI", system-ui, sans-serif;
  --panel: #15171c;
  --panel-border: #272b33;
  --accent: #7cc2f5;
  --accent-strong: #0c8ce9;
  --muted: #9aa3b2;
  --code-bg: #111318;
}
* { box-sizing: border-box; }
html, body { margin: 0; }
body { background: var(--bg); color: var(--ink); font-family: "Segoe UI", Tahoma, Geneva, Verdana, sans-serif; line-height: 1.5; }
.site-root { min-height: 100vh; background: var(--bg); }
.docs-shell { min-height: 100vh; display: flex; flex-direction: column; }
.docs-topbar { position: sticky; top: 0; z-index: 10; display: flex; align-items: center; gap: 1rem; padding: 0.7rem 1.25rem; background: rgba(14, 15, 18, 0.92); border-bottom: 1px solid var(--panel-border); backdrop-filter: blur(8px); }
.docs-brand { color: var(--ink); text-decoration: none; font-family: var(--display); font-weight: 800; font-size: 1.25rem; letter-spacing: -0.03em; }
.docs-topbar-title { color: var(--muted); font-size: 0.85rem; flex: 1; }
.docs-topbar-link { border: 1px solid var(--panel-border); background: transparent; color: var(--ink); border-radius: 6px; padding: 0.35rem 0.7rem; text-decoration: none; font-size: 0.85rem; }
.docs-topbar-link:hover { border-color: var(--accent); }
.docs-layout { display: grid; grid-template-columns: 240px minmax(0, 1fr) 220px; gap: 1.5rem; padding: 1.25rem 1.5rem 3rem; max-width: 1440px; width: 100%; margin: 0 auto; align-items: start; }
.docs-sidebar { position: sticky; top: 4.2rem; max-height: calc(100vh - 5rem); overflow-y: auto; border-right: 1px solid var(--panel-border); padding-right: 0.75rem; }
.docs-sidebar nav { display: flex; flex-direction: column; gap: 0.15rem; }
.docs-sidebar a { color: var(--muted); text-decoration: none; padding: 0.38rem 0.55rem; border-radius: 6px; font-size: 0.86rem; }
.docs-sidebar a:hover { color: var(--ink); background: var(--panel); }
.docs-sidebar a.active { color: var(--ink); background: var(--panel); border-left: 2px solid var(--accent); }
.docs-main { min-width: 0; }
.docs-toc { position: sticky; top: 4.2rem; max-height: calc(100vh - 5rem); overflow-y: auto; border-left: 1px solid var(--panel-border); padding-left: 0.9rem; font-size: 0.82rem; }
.docs-toc h2 { margin: 0 0 0.5rem; font-size: 0.72rem; text-transform: uppercase; letter-spacing: 0.1em; color: var(--muted); }
.docs-toc ul { list-style: none; padding: 0; margin: 0; display: flex; flex-direction: column; gap: 0.35rem; }
.docs-toc a { color: var(--muted); text-decoration: none; }
.docs-toc a:hover { color: var(--ink); }
.docs-toc .toc-level-3 { padding-left: 0.7rem; }
.markdown-body { max-width: 860px; font-size: 0.95rem; }
.markdown-body h1, .markdown-body h2, .markdown-body h3, .markdown-body h4 { line-height: 1.2; letter-spacing: -0.02em; scroll-margin-top: 5rem; }
.markdown-body h1 { font-family: var(--display); font-weight: 800; font-size: 2rem; margin-top: 0; }
.markdown-body h2 { font-size: 1.35rem; margin-top: 2rem; padding-bottom: 0.35rem; border-bottom: 1px solid var(--panel-border); }
.markdown-body h3 { font-size: 1.08rem; margin-top: 1.4rem; }
.markdown-body a { color: var(--accent); text-decoration: none; }
.markdown-body a:hover { text-decoration: underline; }
.markdown-body code { font-family: "Cascadia Code", Consolas, monospace; font-size: 0.86em; background: var(--code-bg); border: 1px solid var(--panel-border); border-radius: 4px; padding: 0.08rem 0.3rem; }
.markdown-body pre { background: var(--code-bg); border: 1px solid var(--panel-border); border-radius: 8px; padding: 0.9rem 1rem; overflow-x: auto; line-height: 1.4; }
.markdown-body pre code { border: 0; padding: 0; background: transparent; font-size: 0.84rem; }
.markdown-body table { width: 100%; border-collapse: collapse; margin: 1rem 0; font-size: 0.88rem; display: block; overflow-x: auto; }
.markdown-body th, .markdown-body td { border: 1px solid var(--panel-border); padding: 0.45rem 0.6rem; text-align: left; vertical-align: top; }
.markdown-body th { background: var(--panel); }
.markdown-body blockquote { margin: 1rem 0; padding: 0.4rem 0.9rem; border-left: 3px solid var(--accent-strong); color: var(--muted); background: var(--panel); }
.markdown-body hr { border: 0; border-top: 1px solid var(--panel-border); margin: 2rem 0; }
.markdown-body ul, .markdown-body ol { padding-left: 1.4rem; }
.muted { color: var(--muted); }
@media (max-width: 1080px) {
  .docs-layout { grid-template-columns: 210px minmax(0, 1fr); }
  .docs-toc { display: none; }
}
@media (max-width: 760px) {
  .docs-layout { grid-template-columns: 1fr; padding: 1rem; }
  .docs-sidebar { position: static; max-height: none; border-right: 0; border-bottom: 1px solid var(--panel-border); padding: 0 0 0.75rem; }
  .docs-sidebar nav { flex-direction: row; flex-wrap: wrap; }
}
"#;

/// Deterministic report returned by documentation builds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DocsBuildReport {
    pub pages: Vec<String>,
    pub assets: Vec<String>,
}

#[derive(Debug, Clone)]
struct DocsSpec {
    title: String,
    brand: String,
    base_path: String,
    source_root: Option<String>,
    sources: Vec<String>,
    overview: Option<String>,
    stylesheets: Vec<String>,
    scripts: Vec<String>,
}

#[derive(Debug, Clone)]
struct Heading {
    id: String,
    text: String,
    level: u8,
}

#[derive(Debug, Clone)]
struct SourceDoc {
    rel_path: String,
    content: String,
}

#[derive(Debug, Clone)]
struct RenderedDoc {
    slug: String,
    title: String,
    output_path: String,
    html: String,
    headings: Vec<Heading>,
}

fn error(diagnostics: &mut Vec<Diagnostic>, path: impl Into<String>, message: impl Into<String>) {
    diagnostics.push(Diagnostic::error("DADL_INVALID_DOCS", path, message));
}

fn child_path(path: &str, key: &str) -> String {
    format!("{path}.{key}")
}

fn index_path(path: &str, index: usize) -> String {
    format!("{path}.{index}")
}

fn normalize_base_path(value: &str) -> Option<String> {
    if !value.starts_with('/')
        || value == "/"
        || value.contains('\\')
        || value.contains("?")
        || value.contains('#')
        || value.contains('*')
    {
        return None;
    }
    let trimmed = value.trim_end_matches('/');
    let body = trimmed.strip_prefix('/')?;
    if body.is_empty() {
        return None;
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

fn is_safe_relative_literal(path: &str) -> bool {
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

fn is_safe_relative_dir(path: &str) -> bool {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path.contains('?')
        || path.contains('#')
        || path.contains('*')
        || path.ends_with('/')
    {
        return false;
    }
    path.split('/').all(|segment| {
        segment == ".."
            || (!segment.is_empty()
                && segment != "."
                && segment
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-')))
    })
}

fn is_safe_source_pattern(pattern: &str) -> bool {
    if pattern.is_empty()
        || pattern.starts_with('/')
        || pattern.contains('\\')
        || pattern.ends_with('/')
    {
        return false;
    }
    let segments: Vec<&str> = pattern.split('/').collect();
    if segments.is_empty() {
        return false;
    }
    for (index, segment) in segments.iter().enumerate() {
        if segment.is_empty() || *segment == "." || *segment == ".." {
            return false;
        }
        let has_star = segment.contains('*');
        if has_star {
            if index + 1 != segments.len() || segment.matches('*').count() != 1 {
                return false;
            }
            if !segment.to_ascii_lowercase().ends_with(".md") {
                return false;
            }
            let prefix = segment.split('*').next().unwrap_or("");
            let suffix = segment.split('*').nth(1).unwrap_or("");
            if !prefix
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
                || !suffix
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
            {
                return false;
            }
        } else if !segment
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
        {
            return false;
        }
    }
    pattern.to_ascii_lowercase().ends_with(".md")
}

fn parse_docs_section(root: &RawValue, diagnostics: &mut Vec<Diagnostic>) -> Option<DocsSpec> {
    let value = root.get("docs")?;
    let Some(entries) = value.as_mapping() else {
        error(diagnostics, "docs", "`docs` must be a mapping");
        return None;
    };
    for (key, _) in entries {
        if !matches!(
            key.as_str(),
            "title"
                | "brand"
                | "base_path"
                | "source_root"
                | "sources"
                | "overview"
                | "stylesheets"
                | "scripts"
        ) {
            error(
                diagnostics,
                child_path("docs", key),
                format!("unknown docs property `{key}`"),
            );
        }
    }
    let optional_string = |key: &str, diagnostics: &mut Vec<Diagnostic>| -> Option<String> {
        let raw = value.get(key)?;
        match raw.as_str() {
            Some(text) if !text.trim().is_empty() => Some(text.to_string()),
            _ => {
                error(
                    diagnostics,
                    child_path("docs", key),
                    format!("`{key}` must be a non-empty string"),
                );
                None
            }
        }
    };
    let title =
        optional_string("title", diagnostics).unwrap_or_else(|| "Documentation".to_string());
    let brand = optional_string("brand", diagnostics).unwrap_or_else(|| "DADL".to_string());
    let base_path = match value.get("base_path") {
        None => "/docs".to_string(),
        Some(_) => match value.get("base_path").and_then(RawValue::as_str) {
            Some(raw) => match normalize_base_path(raw) {
                Some(path) => path,
                None => {
                    error(
                        diagnostics,
                        "docs.base_path",
                        "docs `base_path` must be a safe absolute non-root path (for example `/docs`)",
                    );
                    "/docs".to_string()
                }
            },
            None => {
                error(
                    diagnostics,
                    "docs.base_path",
                    "`base_path` must be a non-empty string",
                );
                "/docs".to_string()
            }
        },
    };
    let source_root = match value.get("source_root") {
        None => None,
        Some(raw) => match raw.as_str() {
            Some(path) if is_safe_relative_dir(path) => Some(path.to_string()),
            Some(path) => {
                error(
                    diagnostics,
                    "docs.source_root",
                    format!(
                        "docs source_root `{path}` must be a relative directory path without trailing slash, wildcards, or backslashes"
                    ),
                );
                None
            }
            None => {
                error(
                    diagnostics,
                    "docs.source_root",
                    "`source_root` must be a non-empty string",
                );
                None
            }
        },
    };
    let sources = match value.get("sources") {
        None => {
            error(
                diagnostics,
                "docs.sources",
                "missing required `sources` sequence",
            );
            Vec::new()
        }
        Some(raw) => match raw.as_sequence() {
            Some([]) => {
                error(diagnostics, "docs.sources", "`sources` must not be empty");
                Vec::new()
            }
            Some(items) => {
                let mut sources = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    match item.as_str() {
                        Some(pattern) if is_safe_source_pattern(pattern) => {
                            sources.push(pattern.to_string());
                        }
                        Some(pattern) => error(
                            diagnostics,
                            index_path("docs.sources", index),
                            format!(
                                "docs source `{pattern}` must be a safe relative `.md` path or filename pattern"
                            ),
                        ),
                        None => error(
                            diagnostics,
                            index_path("docs.sources", index),
                            "docs source must be a string",
                        ),
                    }
                }
                sources
            }
            None => {
                error(diagnostics, "docs.sources", "`sources` must be a sequence");
                Vec::new()
            }
        },
    };
    let overview = match value.get("overview") {
        None => None,
        Some(raw) => match raw.as_str() {
            Some(path)
                if is_safe_relative_literal(path) && path.to_ascii_lowercase().ends_with(".md") =>
            {
                Some(path.to_string())
            }
            Some(path) => {
                error(
                    diagnostics,
                    "docs.overview",
                    format!("docs overview `{path}` must be a safe relative `.md` path"),
                );
                None
            }
            None => {
                error(diagnostics, "docs.overview", "`overview` must be a string");
                None
            }
        },
    };
    let parse_list = |key: &str, diagnostics: &mut Vec<Diagnostic>| -> Vec<String> {
        let Some(raw) = value.get(key) else {
            return Vec::new();
        };
        let Some(items) = raw.as_sequence() else {
            error(
                diagnostics,
                child_path("docs", key),
                format!("`{key}` must be a sequence"),
            );
            return Vec::new();
        };
        let mut output = Vec::new();
        for (index, item) in items.iter().enumerate() {
            match item.as_str() {
                Some(text) if !text.trim().is_empty() => output.push(text.to_string()),
                _ => error(
                    diagnostics,
                    index_path(&child_path("docs", key), index),
                    format!("{key} entry must be a non-empty string"),
                ),
            }
        }
        output
    };
    let stylesheets = parse_list("stylesheets", diagnostics);
    let scripts = parse_list("scripts", diagnostics);
    Some(DocsSpec {
        title,
        brand,
        base_path,
        source_root,
        sources,
        overview,
        stylesheets,
        scripts,
    })
}

pub(crate) fn validate_docs_section(root: &RawValue, diagnostics: &mut Vec<Diagnostic>) {
    let _ = parse_docs_section(root, diagnostics);
}

fn resolve_sources(
    spec: &DocsSpec,
    base_dir: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<SourceDoc> {
    let mut files: BTreeMap<String, PathBuf> = BTreeMap::new();
    for (index, pattern) in spec.sources.iter().enumerate() {
        let path = index_path("docs.sources", index);
        if pattern.contains('*') {
            let (parent_rel, file_pattern) = match pattern.rsplit_once('/') {
                Some((parent, file_pattern)) => (parent, file_pattern),
                None => ("", pattern.as_str()),
            };
            let (prefix, suffix) = file_pattern
                .split_once('*')
                .expect("validated source pattern has one star");
            let dir = if parent_rel.is_empty() {
                base_dir.to_path_buf()
            } else {
                base_dir.join(parent_rel)
            };
            let Ok(read_dir) = fs::read_dir(&dir) else {
                error(
                    diagnostics,
                    &path,
                    format!("docs source pattern `{pattern}` matched no Markdown files"),
                );
                continue;
            };
            let mut matched = 0usize;
            for entry in read_dir.flatten() {
                let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                    continue;
                };
                if !entry.path().is_file() || !name.to_ascii_lowercase().ends_with(".md") {
                    continue;
                }
                let wildcard_matches = name.len() >= prefix.len() + suffix.len()
                    && name.starts_with(prefix)
                    && name.ends_with(suffix);
                if !wildcard_matches {
                    continue;
                }
                let rel_path = if parent_rel.is_empty() {
                    name
                } else {
                    format!("{parent_rel}/{name}")
                };
                files.entry(rel_path).or_insert_with(|| entry.path());
                matched += 1;
            }
            if matched == 0 {
                error(
                    diagnostics,
                    &path,
                    format!("docs source pattern `{pattern}` matched no Markdown files"),
                );
            }
        } else {
            let source_path = base_dir.join(pattern);
            if source_path.is_file() {
                files.entry(pattern.clone()).or_insert(source_path);
            } else {
                error(
                    diagnostics,
                    &path,
                    format!("docs source `{pattern}` does not exist or is not a file"),
                );
            }
        }
    }
    if files.is_empty() {
        if diagnostics.is_empty() {
            error(
                diagnostics,
                "docs.sources",
                "no Markdown files matched docs sources",
            );
        }
        return Vec::new();
    }
    let mut docs = Vec::new();
    for (rel_path, path) in files {
        match fs::read_to_string(&path) {
            Ok(content) => docs.push(SourceDoc { rel_path, content }),
            Err(io_error) => error(
                diagnostics,
                "docs.sources",
                format!("cannot read docs source `{}`: {io_error}", path.display()),
            ),
        }
    }
    docs.sort_by(|left, right| left.rel_path.cmp(&right.rel_path));
    docs
}

fn title_from_source(source: &str, slug: &str) -> String {
    source
        .lines()
        .find_map(|line| line.strip_prefix("# ").map(|text| text.trim().to_string()))
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| title_from_slug(slug))
}

fn title_from_slug(slug: &str) -> String {
    slug.split(['-', '_'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn slugify_heading(text: &str) -> String {
    let mut out = String::new();
    let mut previous_dash = false;
    for ch in text.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            previous_dash = false;
        } else if !out.is_empty() && !previous_dash {
            out.push('-');
            previous_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

fn setext_underline(line: &str) -> Option<u8> {
    let indentation = line.len() - line.trim_start_matches(' ').len();
    if indentation > 3 {
        return None;
    }
    let marker = line.trim();
    if marker.is_empty() {
        return None;
    }
    if marker.chars().all(|ch| ch == '-') {
        Some(2)
    } else if marker.chars().all(|ch| ch == '=') {
        Some(1)
    } else {
        None
    }
}

fn extract_headings(source: &str) -> Vec<Heading> {
    let mut headings = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut in_fence = false;
    let mut paragraph: Vec<&str> = Vec::new();
    let mut push_heading = |level: u8, text: String| {
        if level != 2 && level != 3 {
            return;
        }
        let text = text.replace('`', "");
        let text = text.trim().to_string();
        if text.is_empty() {
            return;
        }
        let base = slugify_heading(&text);
        let base = if base.is_empty() {
            "section".to_string()
        } else {
            base
        };
        let count = seen.get(&base).copied().unwrap_or(0);
        seen.insert(base.clone(), count + 1);
        let id = if count == 0 {
            base
        } else {
            format!("{base}-{count}")
        };
        headings.push(Heading { id, text, level });
    };
    for line in source.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            paragraph.clear();
            continue;
        }
        if in_fence {
            continue;
        }
        if let Some(level) = setext_underline(line)
            && !paragraph.is_empty()
        {
            let text = paragraph
                .iter()
                .flat_map(|part| part.split_whitespace())
                .collect::<Vec<_>>()
                .join(" ");
            paragraph.clear();
            push_heading(level, text);
            continue;
        }
        let atx = line
            .strip_prefix("### ")
            .map(|rest| (3u8, rest))
            .or_else(|| line.strip_prefix("## ").map(|rest| (2u8, rest)));
        if let Some((level, raw_text)) = atx {
            paragraph.clear();
            push_heading(level, raw_text.to_string());
            continue;
        }
        if line.trim().is_empty() {
            paragraph.clear();
        } else {
            paragraph.push(line);
        }
    }
    headings
}

fn inject_heading_ids(html: &str, headings: &[Heading]) -> String {
    let mut output = String::with_capacity(html.len());
    let mut rest = html;
    let mut heading_index = 0usize;
    loop {
        let next2 = rest.find("<h2>").map(|pos| (pos, 2u8));
        let next3 = rest.find("<h3>").map(|pos| (pos, 3u8));
        let next = match (next2, next3) {
            (Some(left), Some(right)) => Some(if left.0 <= right.0 { left } else { right }),
            (Some(value), None) | (None, Some(value)) => Some(value),
            (None, None) => None,
        };
        let Some((position, level)) = next else {
            output.push_str(rest);
            break;
        };
        output.push_str(&rest[..position]);
        let id = headings
            .get(heading_index)
            .map(|heading| heading.id.clone())
            .unwrap_or_else(|| format!("section-{}", heading_index + 1));
        output.push_str(&format!("<h{level} id=\"{id}\">"));
        heading_index += 1;
        rest = &rest[position + 4..];
    }
    output
}

fn attribute_value<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let end = tag[start..].find('"')?;
    Some(&tag[start..start + end])
}

fn doc_slug_from_href(href: &str) -> Option<String> {
    let trimmed = href.trim();
    if trimmed.starts_with('#')
        || trimmed.starts_with('/')
        || trimmed.starts_with("//")
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("mailto:")
    {
        return None;
    }
    let without_fragment = trimmed.split('#').next().unwrap_or("");
    let without_query = without_fragment.split('?').next().unwrap_or("");
    if !without_query.to_ascii_lowercase().ends_with(".md") {
        return None;
    }
    let basename = without_query.rsplit('/').next()?;
    if basename.eq_ignore_ascii_case("README.md") {
        return Some("overview".to_string());
    }
    let stem = &basename[..basename.len() - 3];
    Some(stem.to_ascii_lowercase())
}

fn rewrite_links(html: &str, base_path: &str) -> String {
    let base = base_path.trim_end_matches('/');
    let mut output = String::with_capacity(html.len());
    let mut offset = 0usize;
    while let Some(relative) = html[offset..].find("<a ") {
        let start = offset + relative;
        output.push_str(&html[offset..start]);
        let Some(close_relative) = html[start..].find('>') else {
            output.push_str(&html[start..]);
            return output;
        };
        let close = start + close_relative;
        let mut tag = html[start..close].to_string();
        if let Some(href) = attribute_value(&tag, "href").map(str::to_string) {
            let mut replacement = None;
            if href.starts_with("http://")
                || href.starts_with("https://")
                || href.starts_with("mailto:")
            {
                if !tag.contains("target=") {
                    tag.push_str(" target=\"_blank\" rel=\"noopener noreferrer\"");
                }
            } else if let Some(slug) = doc_slug_from_href(&href) {
                let fragment = href.find('#').map(|index| &href[index..]).unwrap_or("");
                let target = if slug == "overview" {
                    format!("{base}/{fragment}")
                } else {
                    format!("{base}/{slug}/{fragment}")
                };
                replacement = Some(target);
            }
            if let Some(replacement) = replacement {
                let old = format!("href=\"{href}\"");
                tag = tag.replacen(&old, &format!("href=\"{replacement}\""), 1);
            }
        }
        output.push_str(&tag);
        output.push('>');
        offset = close + 1;
    }
    output.push_str(&html[offset..]);
    output
}

fn render_markdown(source: &str, base_path: &str) -> (String, Vec<Heading>) {
    let headings = extract_headings(source);
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_FOOTNOTES);
    let parser = Parser::new_ext(source, options);
    let mut rendered = String::new();
    html::push_html(&mut rendered, parser);
    let html = inject_heading_ids(&rendered, &headings);
    let html = rewrite_links(&html, base_path);
    (html, headings)
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn render_docs_page(spec: &DocsSpec, current: &RenderedDoc, docs: &[RenderedDoc]) -> String {
    let base = spec.base_path.trim_end_matches('/');
    let mut html = String::new();
    html.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    html.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    html.push_str("<title>");
    html.push_str(&escape_html(&current.title));
    html.push_str(" — ");
    html.push_str(&escape_html(&spec.title));
    html.push_str("</title>\n<link rel=\"stylesheet\" href=\"");
    html.push_str(&escape_html(&format!("{base}/docs.css")));
    html.push_str("\">\n");
    for stylesheet in &spec.stylesheets {
        html.push_str("<link rel=\"stylesheet\" href=\"");
        html.push_str(&escape_html(stylesheet));
        html.push_str("\">\n");
    }
    for script in &spec.scripts {
        html.push_str("<script src=\"");
        html.push_str(&escape_html(script));
        html.push_str("\" defer></script>\n");
    }
    html.push_str("</head>\n<body>\n<div class=\"site-root\">\n<div class=\"docs-shell\">\n");
    html.push_str("<header class=\"docs-topbar\"><a class=\"docs-brand\" href=\"/\">");
    html.push_str(&escape_html(&spec.brand));
    html.push_str("</a><span class=\"docs-topbar-title\">");
    html.push_str(&escape_html(&spec.title));
    html.push_str("</span><a class=\"docs-topbar-link\" href=\"/\">Landing</a></header>\n");
    html.push_str("<div class=\"docs-layout\">\n<aside class=\"docs-sidebar\" aria-label=\"Documentation\"><nav>\n");
    for doc in docs {
        let href = if doc.slug == "overview" {
            format!("{base}/")
        } else {
            format!("{base}/{}/", doc.slug)
        };
        let class = if doc.slug == current.slug {
            " class=\"active\" aria-current=\"page\""
        } else {
            ""
        };
        html.push_str("<a href=\"");
        html.push_str(&escape_html(&href));
        html.push('"');
        html.push_str(class);
        html.push('>');
        html.push_str(&escape_html(&doc.title));
        html.push_str("</a>\n");
    }
    html.push_str("</nav></aside>\n<main class=\"docs-main\"><article class=\"markdown-body\">\n");
    html.push_str(&current.html);
    html.push_str("\n</article></main>\n<aside class=\"docs-toc\" aria-label=\"On this page\"><h2>On this page</h2>\n");
    if current.headings.is_empty() {
        html.push_str("<p class=\"muted\">No sections</p>\n");
    } else {
        html.push_str("<ul>\n");
        for heading in &current.headings {
            let class = if heading.level == 3 {
                " class=\"toc-level-3\""
            } else {
                ""
            };
            html.push_str("<li");
            html.push_str(class);
            html.push_str("><a href=\"#");
            html.push_str(&escape_html(&heading.id));
            html.push_str("\">");
            html.push_str(&escape_html(&heading.text));
            html.push_str("</a></li>\n");
        }
        html.push_str("</ul>\n");
    }
    html.push_str("</aside>\n</div>\n</div>\n</div>\n</body>\n</html>\n");
    html
}

fn write_output(target: &Path, bytes: &[u8], out_dir: &Path) -> Result<(), Diagnostic> {
    if let Some(parent) = target.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(Diagnostic::error(
            "DADL_DOCS_BUILD_ERROR",
            "out",
            format!("cannot create directory `{}`: {error}", parent.display()),
        ));
    }
    if target.strip_prefix(out_dir).is_err() {
        return Err(Diagnostic::error(
            "DADL_DOCS_BUILD_ERROR",
            "out",
            format!(
                "output path `{}` escapes output directory",
                target.display()
            ),
        ));
    }
    fs::write(target, bytes).map_err(|error| {
        Diagnostic::error(
            "DADL_DOCS_BUILD_ERROR",
            "out",
            format!("cannot write `{}`: {error}", target.display()),
        )
    })
}

/// Validate/build docs pages from DADL source into `out_dir`. Returns an empty report
/// when no `docs` section is declared.
pub fn build_docs(
    source: &str,
    format: DocumentFormat,
    model_dir: Option<&Path>,
    out_dir: &Path,
) -> Result<DocsBuildReport, Vec<Diagnostic>> {
    let root = parse_document(source, format)?;
    let mut diagnostics = Vec::new();
    let Some(spec) = parse_docs_section(&root, &mut diagnostics) else {
        return Ok(DocsBuildReport::default());
    };
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    let base_dir = model_dir.unwrap_or_else(|| Path::new("."));
    let source_dir = match &spec.source_root {
        Some(root) => {
            let dir = base_dir.join(root);
            if !dir.is_dir() {
                error(
                    &mut diagnostics,
                    "docs.source_root",
                    format!("docs source_root `{root}` does not exist or is not a directory"),
                );
                return Err(diagnostics);
            }
            dir
        }
        None => base_dir.to_path_buf(),
    };
    let sources = resolve_sources(&spec, &source_dir, &mut diagnostics);
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    let overview_rel = if let Some(overview) = &spec.overview {
        if sources.iter().any(|doc| &doc.rel_path == overview) {
            overview.clone()
        } else {
            error(
                &mut diagnostics,
                "docs.overview",
                format!("docs overview `{overview}` is not matched by sources"),
            );
            return Err(diagnostics);
        }
    } else if let Some(readme) = sources
        .iter()
        .find(|doc| doc.rel_path.eq_ignore_ascii_case("README.md"))
    {
        readme.rel_path.clone()
    } else {
        sources
            .first()
            .map(|doc| doc.rel_path.clone())
            .unwrap_or_default()
    };
    let mut rendered_docs = Vec::new();
    let mut seen_slugs = BTreeSet::new();
    let base_rel = spec.base_path.trim_start_matches('/');
    for source_doc in sources {
        let slug = if source_doc.rel_path == overview_rel {
            "overview".to_string()
        } else {
            let stem = Path::new(&source_doc.rel_path)
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if stem.is_empty()
                || !stem.chars().all(|ch| {
                    ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-'
                })
            {
                error(
                    &mut diagnostics,
                    "docs.sources",
                    format!(
                        "docs source `{}` has invalid slug `{stem}`",
                        source_doc.rel_path
                    ),
                );
                continue;
            }
            if stem == "overview" {
                error(
                    &mut diagnostics,
                    "docs.sources",
                    format!(
                        "docs source `{}` conflicts with reserved overview slug",
                        source_doc.rel_path
                    ),
                );
                continue;
            }
            stem
        };
        if !seen_slugs.insert(slug.clone()) {
            error(
                &mut diagnostics,
                "docs.sources",
                format!(
                    "duplicate docs slug `{slug}` from `{}`",
                    source_doc.rel_path
                ),
            );
            continue;
        }
        let title = title_from_source(&source_doc.content, &slug);
        let (html, headings) = render_markdown(&source_doc.content, &spec.base_path);
        let output_path = if slug == "overview" {
            format!("{base_rel}/index.html")
        } else {
            format!("{base_rel}/{slug}/index.html")
        };
        rendered_docs.push(RenderedDoc {
            slug,
            title,
            output_path,
            html,
            headings,
        });
    }
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    rendered_docs.sort_by(|left, right| {
        let left_key = (left.slug != "overview", left.slug.clone());
        let right_key = (right.slug != "overview", right.slug.clone());
        left_key.cmp(&right_key)
    });
    let css_path = format!("{base_rel}/docs.css");
    let mut prepared_pages = Vec::new();
    for doc in &rendered_docs {
        prepared_pages.push((
            doc.output_path.clone(),
            render_docs_page(&spec, doc, &rendered_docs),
        ));
    }
    if let Err(error) = fs::create_dir_all(out_dir) {
        return Err(vec![Diagnostic::error(
            "DADL_DOCS_BUILD_ERROR",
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
    if let Err(error) = write_output(&out_dir.join(&css_path), DOCS_CSS.as_bytes(), out_dir) {
        return Err(vec![error]);
    }
    pages.sort();
    Ok(DocsBuildReport {
        pages,
        assets: vec![css_path],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!("dadl-docs-{label}-{}-{nanos}", std::process::id()))
    }

    #[test]
    fn validates_docs_schema() {
        let root = parse_document(
            r#"
version: 1
application:
  id: docs-demo
  name: Docs Demo
docs:
  title: Documentation
  brand: DADL
  base_path: /docs
  source_root: ../..
  sources: [README.md, docs/*.md]
  overview: README.md
  stylesheets: [/custom.css]
  scripts: [/custom.js]
"#,
            DocumentFormat::Yaml,
        )
        .expect("parse");
        let mut diagnostics = Vec::new();
        validate_docs_section(&root, &mut diagnostics);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");

        let invalid = parse_document(
            r#"
version: 1
application:
  id: docs-bad
  name: Docs Bad
docs:
  unknown: true
  base_path: /../docs
  source_root: /abs/root
  sources: []
  overview: ../README.md
  stylesheets: [123]
"#,
            DocumentFormat::Yaml,
        )
        .expect("parse");
        let mut diagnostics = Vec::new();
        validate_docs_section(&invalid, &mut diagnostics);
        for path in [
            "docs.unknown",
            "docs.base_path",
            "docs.source_root",
            "docs.sources",
            "docs.overview",
            "docs.stylesheets.0",
        ] {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == "DADL_INVALID_DOCS"
                        && diagnostic.path == path),
                "missing diagnostic at {path}: {diagnostics:?}"
            );
        }
    }

    #[test]
    fn builds_overview_and_docs_pages_with_navigation_toc_and_links() {
        let dir = temp_dir("build");
        fs::create_dir_all(dir.join("docs")).unwrap();
        fs::write(
            dir.join("README.md"),
            "# DADL Overview\n\nSee [language](docs/language.md) and [external](https://example.com) and [anchor](#details).\n\n## Details\n\nBody text.\n",
        )
        .unwrap();
        fs::write(
            dir.join("docs/language.md"),
            "# Language Reference\n\n## Rules\n\n### Deep\n\nBack to [overview](../README.md).\n\n```md\n## not a heading\n```\n",
        )
        .unwrap();
        let model = r#"
version: 1
application:
  id: docs-demo
  name: Docs Demo
docs:
  title: Documentation
  brand: DADL
  sources: [README.md, docs/*.md]
  overview: README.md
"#;
        let out = temp_dir("build-out");
        let report = build_docs(model, DocumentFormat::Yaml, Some(&dir), &out).expect("build docs");
        assert_eq!(
            report.pages,
            vec!["docs/index.html", "docs/language/index.html"]
        );
        assert_eq!(report.assets, vec!["docs/docs.css"]);
        let overview = fs::read_to_string(out.join("docs/index.html")).unwrap();
        assert!(overview.contains("<title>DADL Overview — Documentation</title>"));
        assert!(overview.contains("<link rel=\"stylesheet\" href=\"/docs/docs.css\">"));
        assert!(overview.contains("<a class=\"docs-brand\" href=\"/\">DADL</a>"));
        assert!(overview.contains(
            "<a href=\"/docs/\" class=\"active\" aria-current=\"page\">DADL Overview</a>"
        ));
        assert!(overview.contains("<a href=\"/docs/language/\">Language Reference</a>"));
        assert!(overview.contains("<h2 id=\"details\">Details</h2>"));
        assert!(overview.contains("href=\"/docs/language/\""));
        assert!(overview.contains(
            "href=\"https://example.com\" target=\"_blank\" rel=\"noopener noreferrer\""
        ));
        assert!(overview.contains("<a href=\"#details\">"));
        assert!(overview.contains("<a href=\"#details\">Details</a>"));
        let language = fs::read_to_string(out.join("docs/language/index.html")).unwrap();
        assert!(language.contains("<title>Language Reference — Documentation</title>"));
        assert!(language.contains("<h2 id=\"rules\">Rules</h2>"));
        assert!(language.contains("<h3 id=\"deep\">Deep</h3>"));
        assert!(language.contains("<a href=\"/docs/\">DADL Overview</a>"));
        assert!(language.contains("href=\"/docs/\">overview</a>"));
        assert!(language.contains("## not a heading"));
        assert!(out.join("docs/docs.css").is_file());
        let _ = fs::remove_dir_all(dir);
        let _ = fs::remove_dir_all(out);
    }

    #[test]
    fn extracts_atx_and_setext_headings_outside_fences() {
        let source = "# Title\n\n## Atx `code`\n\n## Atx `code`\n\n```md\n## fenced\n```\n\nSetext heading\n---\n\nIgnored h1\n===\n";
        let headings = extract_headings(source);
        let pairs: Vec<(&str, &str, u8)> = headings
            .iter()
            .map(|heading| (heading.id.as_str(), heading.text.as_str(), heading.level))
            .collect();
        assert_eq!(
            pairs,
            vec![
                ("atx-code", "Atx code", 2),
                ("atx-code-1", "Atx code", 2),
                ("setext-heading", "Setext heading", 2),
            ]
        );
    }

    #[test]
    fn resolves_sources_from_explicit_source_root() {
        let root = temp_dir("source-root");
        let model_dir = root.join("examples/website");
        fs::create_dir_all(model_dir.join("docs")).unwrap();
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::write(
            root.join("README.md"),
            "# Repo Overview\n\nSee [language](docs/language.md).\n",
        )
        .unwrap();
        fs::write(
            root.join("docs/language.md"),
            "# Repo Language\n\nBack to [overview](../README.md).\n",
        )
        .unwrap();
        fs::write(model_dir.join("docs/local.md"), "# Local ignored\n").unwrap();
        let model = r#"
version: 1
application:
  id: docs-root
  name: Docs Root
docs:
  source_root: ../..
  sources: [README.md, docs/*.md]
  overview: README.md
"#;
        let out = temp_dir("source-root-out");
        let report =
            build_docs(model, DocumentFormat::Yaml, Some(&model_dir), &out).expect("build docs");
        assert_eq!(
            report.pages,
            vec!["docs/index.html", "docs/language/index.html"]
        );
        let overview = fs::read_to_string(out.join("docs/index.html")).unwrap();
        assert!(overview.contains("Repo Overview"));
        assert!(overview.contains("href=\"/docs/language/\""));
        let language = fs::read_to_string(out.join("docs/language/index.html")).unwrap();
        assert!(language.contains("Repo Language"));
        assert!(language.contains("href=\"/docs/\""));
        let _ = fs::remove_dir_all(out);

        let missing_model = r#"
version: 1
application:
  id: docs-root-missing
  name: Docs Root Missing
docs:
  source_root: ../missing-root
  sources: [README.md]
"#;
        let out = temp_dir("source-root-missing-out");
        let diagnostics = build_docs(missing_model, DocumentFormat::Yaml, Some(&model_dir), &out)
            .expect_err("missing source root");
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_DOCS" && diagnostic.path == "docs.source_root"
        }));
        assert!(!out.exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn build_reports_source_errors_before_writing() {
        let dir = temp_dir("errors");
        fs::create_dir_all(&dir).unwrap();
        let out = temp_dir("errors-out");
        let model = r#"
version: 1
application:
  id: docs-errors
  name: Docs Errors
docs:
  sources: [missing.md]
"#;
        let diagnostics =
            build_docs(model, DocumentFormat::Yaml, Some(&dir), &out).expect_err("missing source");
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_DOCS" && diagnostic.path == "docs.sources.0"
        }));
        assert!(!out.exists());

        fs::write(dir.join("README.md"), "# Readme\n").unwrap();
        fs::create_dir_all(dir.join("docs")).unwrap();
        fs::write(dir.join("docs/a.md"), "# A\n").unwrap();
        fs::write(dir.join("docs/b.md"), "# B\n").unwrap();
        let duplicate_model = r#"
version: 1
application:
  id: docs-errors
  name: Docs Errors
docs:
  sources: [docs/a.md, docs/a.md]
  overview: missing.md
"#;
        let diagnostics = build_docs(duplicate_model, DocumentFormat::Yaml, Some(&dir), &out)
            .expect_err("unmatched overview");
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_DOCS" && diagnostic.path == "docs.overview"
        }));
        let _ = fs::remove_dir_all(dir);
    }
}
