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
.docs-topnav { display: flex; align-items: center; gap: 0.8rem; }
.docs-topnav a { color: var(--muted); text-decoration: none; font-size: 0.82rem; }
.docs-topnav a:hover { color: var(--ink); }
.docs-locales { display: flex; align-items: center; gap: 0.3rem; }
.docs-locale { border: 1px solid var(--panel-border); color: var(--muted); text-decoration: none; border-radius: 6px; padding: 0.25rem 0.45rem; font-size: 0.72rem; letter-spacing: 0.04em; white-space: nowrap; }
.docs-locale:hover { border-color: var(--accent); color: var(--ink); }
.docs-locale.active { color: var(--ink); border-color: var(--accent); }
.docs-topbar-link { border: 1px solid var(--panel-border); background: transparent; color: var(--ink); border-radius: 6px; padding: 0.35rem 0.7rem; text-decoration: none; font-size: 0.85rem; white-space: nowrap; }
.docs-topbar-link:hover { border-color: var(--accent); }
.docs-topbar button.docs-menu-toggle { display: none; border: 1px solid var(--panel-border); background: transparent; color: var(--ink); border-radius: 6px; padding: 0.3rem 0.55rem; font-size: 0.8rem; cursor: pointer; }
.docs-topbar button.docs-menu-toggle:hover { border-color: var(--accent); }
.docs-layout { display: grid; grid-template-columns: 240px minmax(0, 1fr) 220px; gap: 1.5rem; padding: 1.25rem 1.5rem 3rem; max-width: 1440px; width: 100%; margin: 0 auto; align-items: start; }
.docs-sidebar { position: sticky; top: 4.2rem; max-height: calc(100vh - 5rem); overflow-y: auto; border-right: 1px solid var(--panel-border); padding-right: 0.75rem; }
.docs-sidebar nav { display: flex; flex-direction: column; gap: 0.15rem; }
.docs-sidebar a { color: var(--muted); text-decoration: none; padding: 0.38rem 0.55rem; border-radius: 6px; font-size: 0.86rem; }
.docs-sidebar a:hover { color: var(--ink); background: var(--panel); }
.docs-sidebar a.active { color: var(--ink); background: var(--panel); border-left: 2px solid var(--accent); }
.docs-nav-group { margin-bottom: 0.9rem; }
.docs-nav-group h2 { margin: 0 0 0.35rem; padding: 0 0.55rem; font-size: 0.68rem; text-transform: uppercase; letter-spacing: 0.1em; color: var(--muted); }
.docs-search { display: flex; flex-direction: column; gap: 0.3rem; margin-bottom: 0.75rem; }
.docs-search label { font-size: 0.7rem; text-transform: uppercase; letter-spacing: 0.08em; color: var(--muted); }
.docs-search-field { display: flex; gap: 0.25rem; }
.docs-search input { min-width: 0; flex: 1; border: 1px solid var(--panel-border); background: var(--code-bg); color: var(--ink); border-radius: 6px; padding: 0.4rem 0.55rem; font-size: 0.82rem; }
.docs-search input:focus-visible { outline: 1px solid var(--accent); border-color: var(--accent); }
.docs-search-clear { border: 1px solid var(--panel-border); background: transparent; color: var(--muted); border-radius: 6px; padding: 0 0.45rem; cursor: pointer; }
.docs-search-results { margin-bottom: 0.75rem; padding-bottom: 0.75rem; border-bottom: 1px solid var(--panel-border); }
.docs-search-results ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0.4rem; }
.docs-search-results a { display: flex; flex-direction: column; gap: 0.15rem; }
.docs-search-results strong { color: var(--ink); font-size: 0.82rem; }
.docs-search-results span { color: var(--muted); font-size: 0.72rem; line-height: 1.35; }
.docs-search-empty { margin: 0; color: var(--muted); font-size: 0.78rem; }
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
.markdown-body blockquote.callout-note { border-left-color: var(--accent); }
.markdown-body blockquote.callout-tip { border-left-color: #3d9a67; }
.markdown-body blockquote.callout-warning { border-left-color: #c98428; }
.markdown-body blockquote.callout-danger { border-left-color: #c94b5c; }
.markdown-body .mermaid { margin: 1.25rem 0; padding: 0.75rem; background: var(--code-bg); border: 1px solid var(--panel-border); border-radius: 8px; overflow-x: auto; white-space: pre-wrap; font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 0.82rem; }
.markdown-body .mermaid[data-mermaid-state="rendered"] { white-space: normal; display: flex; justify-content: center; }
.markdown-body .mermaid svg { max-width: 100%; height: auto; }
.markdown-body .mermaid[data-mermaid-state="error"] { border-color: #b45309; }
.markdown-body hr { border: 0; border-top: 1px solid var(--panel-border); margin: 2rem 0; }
.markdown-body ul, .markdown-body ol { padding-left: 1.4rem; }
.muted { color: var(--muted); }
@media (max-width: 1080px) {
  .docs-layout { grid-template-columns: 210px minmax(0, 1fr); }
  .docs-toc { display: none; }
  .docs-topnav { display: none; }
}
@media (max-width: 760px) {
  .docs-topbar { gap: 0.4rem; padding: 0.55rem 0.65rem; flex-wrap: nowrap; }
  .docs-topbar-title { display: none; }
  .docs-topbar button.docs-menu-toggle { display: inline-flex; align-items: center; }
  .docs-locales { margin-left: auto; }
  .docs-topbar-link { padding: 0.3rem 0.5rem; font-size: 0.78rem; }
  .docs-locale { padding: 0.22rem 0.38rem; font-size: 0.68rem; }
  .docs-layout { grid-template-columns: 1fr; padding: 1rem; gap: 1rem; }
  .docs-sidebar { position: fixed; top: 3.5rem; right: 0; bottom: 0; left: 0; z-index: 20; display: none; max-height: none; overflow-y: auto; border-right: 0; background: var(--bg); padding: 1rem; }
  .docs-sidebar.open { display: block; }
  .docs-sidebar nav { flex-direction: column; flex-wrap: nowrap; }
  .docs-sidebar a { display: block; padding: 0.5rem 0.6rem; }
  .docs-nav-group { margin-bottom: 1rem; }
  body.docs-menu-open { overflow: hidden; }
}
"#;

const DOCS_JS_RUNTIME: &str = r##"
(() => {
  const root = document.documentElement;
  const locale = root.dataset.docsLocale || "en-US";
  const data = (DADL_DOCS.locales || {})[locale] || { entries: [], strings: {} };
  const ui = data.strings || {};
  const input = document.getElementById("docs-search-input");
  const results = document.querySelector(".docs-search-results");
  const clear = document.querySelector(".docs-search-clear");
  const escapeHtml = (value) =>
    String(value)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  const termsOf = (query) =>
    query
      .toLowerCase()
      .split(/\s+/)
      .map((term) => term.trim())
      .filter(Boolean);
  const excerptAround = (text, terms) => {
    const lower = text.toLowerCase();
    let index = -1;
    for (const term of terms) {
      const found = lower.indexOf(term);
      if (found >= 0 && (index < 0 || found < index)) index = found;
    }
    if (index < 0) return text.length > 160 ? text.slice(0, 157).trimEnd() + "…" : text;
    const start = Math.max(0, index - 60);
    const end = Math.min(text.length, index + 110);
    return (start > 0 ? "…" : "") + text.slice(start, end).trim() + (end < text.length ? "…" : "");
  };
  const renderResults = () => {
    if (!input || !results) return;
    const query = input.value.trim();
    if (!query) {
      results.innerHTML = "";
      return;
    }
    const terms = termsOf(query);
    const matches = [];
    for (const entry of data.entries || []) {
      const title = String(entry.title || "");
      const headings = String(entry.headings || "");
      const body = String(entry.body || "");
      const haystack = (title + "\n" + headings + "\n" + body).toLowerCase();
      if (!terms.every((term) => haystack.includes(term))) continue;
      let score = 0;
      for (const term of terms) {
        if (title.toLowerCase().includes(term)) score += 12;
        if (headings.toLowerCase().includes(term)) score += 5;
      }
      matches.push({ entry, score });
    }
    matches.sort((left, right) => right.score - left.score || left.entry.title.localeCompare(right.entry.title));
    if (!matches.length) {
      results.innerHTML =
        '<p class="docs-search-empty">' +
        escapeHtml(String(ui.noResults || "No matching documents.").replace("{query}", query)) +
        "</p>";
      return;
    }
    results.innerHTML =
      "<ul>" +
      matches
        .slice(0, 12)
        .map(({ entry }) => {
          const excerpt = excerptAround(String(entry.body || ""), terms);
          const href = escapeHtml(entry.url + (entry.headingId ? "#" + entry.headingId : ""));
          return (
            '<li><a href="' +
            href +
            '"><strong>' +
            escapeHtml(entry.title) +
            "</strong><span>" +
            escapeHtml(excerpt) +
            "</span></a></li>"
          );
        })
        .join("") +
      "</ul>";
  };
  const sidebar = document.getElementById("docs-sidebar");
  const menuToggle = document.querySelector(".docs-menu-toggle");
  if (sidebar && menuToggle) {
    const setMenuOpen = (open) => {
      sidebar.classList.toggle("open", open);
      menuToggle.setAttribute("aria-expanded", String(open));
      document.body.classList.toggle("docs-menu-open", open);
    };
    menuToggle.addEventListener("click", () => {
      setMenuOpen(!sidebar.classList.contains("open"));
    });
    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape") setMenuOpen(false);
    });
  }
  if (input) {
    input.addEventListener("input", renderResults);
    if (clear) {
      clear.addEventListener("click", () => {
        input.value = "";
        renderResults();
        input.focus();
      });
    }
  }
  const diagrams = Array.from(document.querySelectorAll('.mermaid[data-mermaid-block="true"]'));
  if (diagrams.length) {
    import("https://cdn.jsdelivr.net/npm/mermaid@11/dist/mermaid.esm.min.mjs")
      .then(async (mod) => {
        const mermaid = mod.default;
        mermaid.initialize({ startOnLoad: false, theme: "dark" });
        await mermaid.run({ nodes: diagrams });
        diagrams.forEach((node) => node.setAttribute("data-mermaid-state", "rendered"));
      })
      .catch(() => {
        diagrams.forEach((node) => node.setAttribute("data-mermaid-state", "error"));
      });
  }
})();
"##;

/// Deterministic report returned by documentation builds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DocsBuildReport {
    pub pages: Vec<String>,
    pub assets: Vec<String>,
}

#[derive(Debug, Clone)]
struct NavGroup {
    title: String,
    items: Vec<String>,
}

#[derive(Debug, Clone)]
struct LocaleSpec {
    code: String,
    label: String,
    lang: String,
    title: String,
    sources: Vec<String>,
    overview: Option<String>,
    navigation: Vec<NavGroup>,
    config_path: String,
}

#[derive(Debug, Clone)]
struct DocsSpec {
    brand: String,
    base_path: String,
    site_base_path: String,
    source_root: Option<String>,
    stylesheets: Vec<String>,
    scripts: Vec<String>,
    locales: Vec<LocaleSpec>,
}

#[derive(Debug, Clone, Default)]
struct FrontMatter {
    title: Option<String>,
    nav_title: Option<String>,
    seo_title: Option<String>,
    description: Option<String>,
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
    nav_title: Option<String>,
    description: String,
    seo_title: Option<String>,
    output_path: String,
    url: String,
    html: String,
    headings: Vec<Heading>,
    search_body: String,
}

#[derive(Debug, Clone)]
struct NavEntryView {
    slug: String,
    title: String,
    url: String,
}

impl RenderedDoc {
    fn nav_label(&self) -> String {
        self.nav_title
            .clone()
            .filter(|label| !label.trim().is_empty())
            .unwrap_or_else(|| self.title.clone())
    }
}

#[derive(Debug, Clone)]
struct NavGroupView {
    title: Option<String>,
    entries: Vec<NavEntryView>,
}

#[derive(Debug, Clone)]
struct PreparedLocale {
    spec: LocaleSpec,
    docs: Vec<RenderedDoc>,
    base_url: String,
    nav: Vec<NavGroupView>,
    search_entries: Vec<SearchEntry>,
}

#[derive(Debug, Clone, Serialize)]
struct SearchEntry {
    title: String,
    url: String,
    headings: String,
    body: String,
}

struct UiStrings {
    docs_aria: &'static str,
    menu: &'static str,
    search_label: &'static str,
    search_placeholder: &'static str,
    clear_search: &'static str,
    landing: &'static str,
    toc_title: &'static str,
    no_sections: &'static str,
    language_aria: &'static str,
    other: &'static str,
    no_results: &'static str,
}

fn ui_strings(lang: &str) -> UiStrings {
    if lang.to_ascii_lowercase().starts_with("ru") {
        UiStrings {
            docs_aria: "Документация",
            menu: "Меню",
            search_label: "Поиск по документации",
            search_placeholder: "Поиск по документации…",
            clear_search: "Очистить поиск",
            landing: "На главную",
            toc_title: "На этой странице",
            no_sections: "Нет разделов",
            language_aria: "Язык",
            other: "Другое",
            no_results: "Ничего не найдено по запросу `{query}`.",
        }
    } else {
        UiStrings {
            docs_aria: "Documentation",
            menu: "Menu",
            search_label: "Search documentation",
            search_placeholder: "Search docs…",
            clear_search: "Clear search",
            landing: "Landing",
            toc_title: "On this page",
            no_sections: "No sections",
            language_aria: "Language",
            other: "Other",
            no_results: "No matching documents for `{query}`.",
        }
    }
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
        || value.contains('?')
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

fn is_valid_locale_code(code: &str) -> bool {
    let mut parts = code.split('-');
    let Some(language) = parts.next() else {
        return false;
    };
    let Some(region) = parts.next() else {
        return false;
    };
    parts.next().is_none()
        && language.len() == 2
        && language.chars().all(|ch| ch.is_ascii_lowercase())
        && region.len() == 2
        && region.chars().all(|ch| ch.is_ascii_uppercase())
}

fn is_valid_nav_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-')
}

fn parse_sources(
    raw: Option<&RawValue>,
    path: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<String> {
    let Some(raw) = raw else {
        error(diagnostics, path, "missing required `sources` sequence");
        return Vec::new();
    };
    let Some(items) = raw.as_sequence() else {
        error(diagnostics, path, "`sources` must be a sequence");
        return Vec::new();
    };
    if items.is_empty() {
        error(diagnostics, path, "`sources` must not be empty");
        return Vec::new();
    }
    let mut sources = Vec::new();
    for (index, item) in items.iter().enumerate() {
        match item.as_str() {
            Some(pattern) if is_safe_source_pattern(pattern) => sources.push(pattern.to_string()),
            Some(pattern) => error(
                diagnostics,
                index_path(path, index),
                format!(
                    "docs source `{pattern}` must be a safe relative `.md` path or filename pattern"
                ),
            ),
            None => error(
                diagnostics,
                index_path(path, index),
                "docs source must be a string",
            ),
        }
    }
    sources
}

fn parse_overview(
    raw: Option<&RawValue>,
    path: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    let raw = raw?;
    match raw.as_str() {
        Some(value)
            if is_safe_relative_literal(value) && value.to_ascii_lowercase().ends_with(".md") =>
        {
            Some(value.to_string())
        }
        Some(value) => {
            error(
                diagnostics,
                path,
                format!("docs overview `{value}` must be a safe relative `.md` path"),
            );
            None
        }
        None => {
            error(diagnostics, path, "`overview` must be a string");
            None
        }
    }
}

fn parse_list(value: &RawValue, key: &str, diagnostics: &mut Vec<Diagnostic>) -> Vec<String> {
    let Some(raw) = value.get(key) else {
        return Vec::new();
    };
    let path = child_path("docs", key);
    let Some(items) = raw.as_sequence() else {
        error(diagnostics, &path, format!("`{key}` must be a sequence"));
        return Vec::new();
    };
    let mut output = Vec::new();
    for (index, item) in items.iter().enumerate() {
        match item.as_str() {
            Some(text) if !text.trim().is_empty() => output.push(text.to_string()),
            _ => error(
                diagnostics,
                index_path(&path, index),
                format!("{key} entry must be a non-empty string"),
            ),
        }
    }
    output
}

fn parse_navigation(
    value: &RawValue,
    path: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<NavGroup> {
    let Some(raw) = value.get("navigation") else {
        return Vec::new();
    };
    let Some(groups) = raw.as_sequence() else {
        error(diagnostics, path, "`navigation` must be a sequence");
        return Vec::new();
    };
    let mut output = Vec::new();
    let mut seen_items = BTreeSet::new();
    for (group_index, group_raw) in groups.iter().enumerate() {
        let group_path = index_path(path, group_index);
        let Some(entries) = group_raw.as_mapping() else {
            error(
                diagnostics,
                &group_path,
                "navigation group must be a mapping",
            );
            continue;
        };
        for (key, _) in entries {
            if !matches!(key.as_str(), "title" | "items") {
                error(
                    diagnostics,
                    child_path(&group_path, key),
                    format!("unknown navigation property `{key}`"),
                );
            }
        }
        let title = match group_raw.get("title").and_then(RawValue::as_str) {
            Some(text) if !text.trim().is_empty() => text.to_string(),
            _ => {
                error(
                    diagnostics,
                    child_path(&group_path, "title"),
                    "navigation group `title` must be a non-empty string",
                );
                String::new()
            }
        };
        let items_path = child_path(&group_path, "items");
        let mut items = Vec::new();
        match group_raw.get("items").and_then(RawValue::as_sequence) {
            Some(list) if !list.is_empty() => {
                for (item_index, item) in list.iter().enumerate() {
                    let item_path = index_path(&items_path, item_index);
                    match item.as_str() {
                        Some(slug) if is_valid_nav_slug(slug) => {
                            if !seen_items.insert(slug.to_string()) {
                                error(
                                    diagnostics,
                                    &item_path,
                                    format!("duplicate navigation item `{slug}`"),
                                );
                            } else {
                                items.push(slug.to_string());
                            }
                        }
                        Some(slug) => error(
                            diagnostics,
                            &item_path,
                            format!("navigation item `{slug}` must be a lowercase slug"),
                        ),
                        None => error(diagnostics, &item_path, "navigation item must be a string"),
                    }
                }
            }
            _ => error(
                diagnostics,
                &items_path,
                "navigation group `items` must be a non-empty sequence",
            ),
        }
        if !title.is_empty() {
            output.push(NavGroup { title, items });
        }
    }
    output
}

fn parse_locales(
    value: &RawValue,
    default_title: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<LocaleSpec> {
    let path = "docs.locales";
    let Some(raw) = value.get("locales") else {
        return Vec::new();
    };
    let Some(items) = raw.as_sequence() else {
        error(diagnostics, path, "`locales` must be a sequence");
        return Vec::new();
    };
    if items.is_empty() {
        error(diagnostics, path, "`locales` must not be empty");
        return Vec::new();
    }
    let mut locales = Vec::new();
    let mut seen_codes = BTreeSet::new();
    for (index, item) in items.iter().enumerate() {
        let locale_path = index_path(path, index);
        let Some(entries) = item.as_mapping() else {
            error(diagnostics, &locale_path, "docs locale must be a mapping");
            continue;
        };
        for (key, _) in entries {
            if !matches!(
                key.as_str(),
                "code" | "label" | "lang" | "title" | "sources" | "overview" | "navigation"
            ) {
                error(
                    diagnostics,
                    child_path(&locale_path, key),
                    format!("unknown docs locale property `{key}`"),
                );
            }
        }
        let code = match item.get("code").and_then(RawValue::as_str) {
            Some(code) if is_valid_locale_code(code) => {
                if !seen_codes.insert(code.to_string()) {
                    error(
                        diagnostics,
                        child_path(&locale_path, "code"),
                        format!("duplicate locale code `{code}`"),
                    );
                }
                code.to_string()
            }
            Some(code) => {
                error(
                    diagnostics,
                    child_path(&locale_path, "code"),
                    format!(
                        "locale code `{code}` must be a language-region tag such as `en-US` or `ru-RU`"
                    ),
                );
                code.to_string()
            }
            None => {
                error(
                    diagnostics,
                    child_path(&locale_path, "code"),
                    "`code` must be a non-empty locale code string",
                );
                String::new()
            }
        };
        let label = match item.get("label") {
            None => code.clone(),
            Some(raw) => match raw.as_str() {
                Some(text) if !text.trim().is_empty() => text.to_string(),
                _ => {
                    error(
                        diagnostics,
                        child_path(&locale_path, "label"),
                        "`label` must be a non-empty string",
                    );
                    code.clone()
                }
            },
        };
        let lang = match item.get("lang") {
            None => code.clone(),
            Some(raw) => match raw.as_str() {
                Some(text) if !text.trim().is_empty() => text.to_string(),
                _ => {
                    error(
                        diagnostics,
                        child_path(&locale_path, "lang"),
                        "`lang` must be a non-empty string",
                    );
                    code.clone()
                }
            },
        };
        let title = match item.get("title") {
            None => default_title.to_string(),
            Some(raw) => match raw.as_str() {
                Some(text) if !text.trim().is_empty() => text.to_string(),
                _ => {
                    error(
                        diagnostics,
                        child_path(&locale_path, "title"),
                        "`title` must be a non-empty string",
                    );
                    default_title.to_string()
                }
            },
        };
        let sources = parse_sources(
            item.get("sources"),
            &child_path(&locale_path, "sources"),
            diagnostics,
        );
        let overview = parse_overview(
            item.get("overview"),
            &child_path(&locale_path, "overview"),
            diagnostics,
        );
        let navigation =
            parse_navigation(item, &child_path(&locale_path, "navigation"), diagnostics);
        locales.push(LocaleSpec {
            code,
            label,
            lang,
            title,
            sources,
            overview,
            navigation,
            config_path: locale_path,
        });
    }
    locales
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
                | "locales"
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
    let stylesheets = parse_list(value, "stylesheets", diagnostics);
    let scripts = parse_list(value, "scripts", diagnostics);
    let has_locales = value.get("locales").is_some();
    let locales = if has_locales {
        if value.get("sources").is_some() {
            error(
                diagnostics,
                "docs.sources",
                "top-level `sources` cannot be combined with `locales`",
            );
        }
        if value.get("overview").is_some() {
            error(
                diagnostics,
                "docs.overview",
                "top-level `overview` cannot be combined with `locales`",
            );
        }
        parse_locales(value, &title, diagnostics)
    } else {
        let sources = parse_sources(value.get("sources"), "docs.sources", diagnostics);
        let overview = parse_overview(value.get("overview"), "docs.overview", diagnostics);
        vec![LocaleSpec {
            code: "en".to_string(),
            label: "English".to_string(),
            lang: "en".to_string(),
            title: title.clone(),
            sources,
            overview,
            navigation: Vec::new(),
            config_path: "docs".to_string(),
        }]
    };
    let site_base_path = root
        .get("site")
        .and_then(|site| site.get("base_path"))
        .and_then(RawValue::as_str)
        .and_then(normalize_public_base_path)
        .unwrap_or_default();
    Some(DocsSpec {
        brand,
        base_path,
        site_base_path,
        source_root,
        stylesheets,
        scripts,
        locales,
    })
}

fn normalize_public_base_path(raw: &str) -> Option<String> {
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

pub(crate) fn validate_docs_section(root: &RawValue, diagnostics: &mut Vec<Diagnostic>) {
    let _ = parse_docs_section(root, diagnostics);
}

fn resolve_sources(
    sources: &[String],
    base_dir: &Path,
    path_prefix: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<SourceDoc> {
    let mut files: BTreeMap<String, PathBuf> = BTreeMap::new();
    for (index, pattern) in sources.iter().enumerate() {
        let path = index_path(path_prefix, index);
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
                path_prefix,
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
                path_prefix,
                format!("cannot read docs source `{}`: {io_error}", path.display()),
            ),
        }
    }
    docs.sort_by(|left, right| left.rel_path.cmp(&right.rel_path));
    docs
}

fn split_front_matter(source: &str) -> (FrontMatter, String) {
    let text = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut fm = FrontMatter::default();
    let mut iter = text.split_inclusive('\n');
    let Some(first) = iter.next() else {
        return (fm, text.to_string());
    };
    if first.trim_end_matches(['\r', '\n']).trim() != "---" {
        return (fm, text.to_string());
    }
    let mut offset = first.len();
    let mut body_start = None;
    for line in iter {
        let clean = line.trim_end_matches(['\r', '\n']);
        offset += line.len();
        if clean.trim() == "---" {
            body_start = Some(offset);
            break;
        }
        if let Some((key, value)) = clean.split_once(':') {
            let value = value.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|inner| inner.strip_suffix('"'))
                .or_else(|| {
                    value
                        .strip_prefix('\'')
                        .and_then(|inner| inner.strip_suffix('\''))
                })
                .unwrap_or(value)
                .trim()
                .to_string();
            if value.is_empty() {
                continue;
            }
            match key.trim() {
                "title" => fm.title = Some(value),
                "navTitle" | "nav_title" => fm.nav_title = Some(value),
                "seoTitle" | "seo_title" => fm.seo_title = Some(value),
                "description" => fm.description = Some(value),
                _ => {}
            }
        }
    }
    let Some(start) = body_start else {
        return (FrontMatter::default(), text.to_string());
    };
    (fm, text[start..].to_string())
}

fn strip_inline_markdown(input: &str) -> String {
    let mut out = String::new();
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '!' if chars.peek() == Some(&'[') => {
                chars.next();
                let mut depth = 1usize;
                while let Some(next) = chars.next() {
                    if next == '[' {
                        depth += 1;
                    } else if next == ']' {
                        depth -= 1;
                        if depth == 0 {
                            if chars.peek() == Some(&'(') {
                                chars.next();
                                let mut parens = 1usize;
                                for inner in chars.by_ref() {
                                    if inner == '(' {
                                        parens += 1;
                                    } else if inner == ')' {
                                        parens -= 1;
                                        if parens == 0 {
                                            break;
                                        }
                                    }
                                }
                            }
                            break;
                        }
                    }
                }
            }
            '[' => {
                let mut label = String::new();
                let mut depth = 1usize;
                let mut matched = false;
                for next in chars.by_ref() {
                    if next == '[' {
                        depth += 1;
                        label.push(next);
                    } else if next == ']' {
                        depth -= 1;
                        if depth == 0 {
                            matched = true;
                            break;
                        }
                        label.push(next);
                    } else {
                        label.push(next);
                    }
                }
                if matched && chars.peek() == Some(&'(') {
                    chars.next();
                    let mut parens = 1usize;
                    for inner in chars.by_ref() {
                        if inner == '(' {
                            parens += 1;
                        } else if inner == ')' {
                            parens -= 1;
                            if parens == 0 {
                                break;
                            }
                        }
                    }
                    out.push_str(&label);
                } else {
                    out.push('[');
                    out.push_str(&label);
                    if matched {
                        out.push(']');
                    }
                }
            }
            '`' | '*' | '_' | '~' => {}
            _ => out.push(ch),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn searchable_text(source: &str) -> String {
    let mut text = String::new();
    let mut in_fence = false;
    for line in source.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        text.push_str(line);
        text.push(' ');
    }
    strip_inline_markdown(&text)
}

fn extract_description(body: &str) -> Option<String> {
    let mut paragraph: Vec<&str> = Vec::new();
    let mut in_fence = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            if !paragraph.is_empty() {
                break;
            }
            continue;
        }
        if in_fence {
            continue;
        }
        if trimmed.is_empty() {
            if !paragraph.is_empty() {
                break;
            }
            continue;
        }
        if trimmed.starts_with('#')
            || trimmed.starts_with('<')
            || trimmed
                .chars()
                .all(|ch| ch == '-' || ch == '_' || ch == '*')
        {
            if !paragraph.is_empty() {
                break;
            }
            continue;
        }
        paragraph.push(trimmed);
    }
    if paragraph.is_empty() {
        return None;
    }
    let plain = strip_inline_markdown(&paragraph.join(" "));
    if plain.is_empty() {
        return None;
    }
    let chars: Vec<char> = plain.chars().collect();
    if chars.len() <= 160 {
        Some(plain)
    } else {
        let mut truncated: String = chars.into_iter().take(157).collect();
        truncated = truncated.trim_end().to_string();
        truncated.push('…');
        Some(truncated)
    }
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

fn doc_url(base_url: &str, slug: &str) -> String {
    let base = base_url.trim_end_matches('/');
    if slug == "overview" {
        format!("{base}/")
    } else {
        format!("{base}/{slug}/")
    }
}

fn rewrite_links(html: &str, base_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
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

fn transform_callouts(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut offset = 0usize;
    while let Some(relative) = html[offset..].find("<blockquote>") {
        let start = offset + relative;
        output.push_str(&html[offset..start]);
        let after = &html[start + "<blockquote>".len()..];
        let mut class_name = None;
        if let Some(p_index) = after.find("<p><strong>")
            && p_index <= 8
            && let label_start = p_index + "<p><strong>".len()
            && let Some(end) = after[label_start..].find("</strong>")
        {
            let label = after[label_start..label_start + end]
                .trim()
                .trim_end_matches(':')
                .trim()
                .to_ascii_lowercase();
            class_name = match label.as_str() {
                "note" | "примечание" => Some("callout-note"),
                "tip" | "совет" => Some("callout-tip"),
                "warning" | "внимание" => Some("callout-warning"),
                "danger" | "осторожно" => Some("callout-danger"),
                _ => None,
            };
        }
        if let Some(class_name) = class_name {
            output.push_str("<blockquote class=\"");
            output.push_str(class_name);
            output.push_str("\">");
        } else {
            output.push_str("<blockquote>");
        }
        offset = start + "<blockquote>".len();
    }
    output.push_str(&html[offset..]);
    output
}

fn transform_mermaid(html: &str) -> String {
    let opener = "<pre><code class=\"language-mermaid\">";
    let mut output = String::with_capacity(html.len());
    let mut offset = 0usize;
    while let Some(relative) = html[offset..].find(opener) {
        let start = offset + relative;
        let content_start = start + opener.len();
        let Some(end_relative) = html[content_start..].find("</code></pre>") else {
            break;
        };
        let content_end = content_start + end_relative;
        output.push_str(&html[offset..start]);
        output.push_str("<div class=\"mermaid\" data-mermaid-block=\"true\">");
        output.push_str(&html[content_start..content_end]);
        output.push_str("</div>");
        offset = content_end + "</code></pre>".len();
    }
    output.push_str(&html[offset..]);
    output
}

fn render_markdown(source: &str, base_url: &str) -> (String, Vec<Heading>) {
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
    let html = rewrite_links(&html, base_url);
    let html = transform_callouts(&html);
    let html = transform_mermaid(&html);
    (html, headings)
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn render_docs_page(
    spec: &DocsSpec,
    locale_index: usize,
    locales: &[PreparedLocale],
    current: &RenderedDoc,
) -> String {
    let locale = &locales[locale_index];
    let base = spec.base_path.trim_end_matches('/');
    let asset_base = if spec.site_base_path.is_empty() {
        base.to_string()
    } else {
        format!("{}{}", spec.site_base_path, base)
    };
    let site_root = if spec.site_base_path.is_empty() {
        "/".to_string()
    } else {
        format!("{}/", spec.site_base_path)
    };
    let ui = ui_strings(&locale.spec.lang);
    let title_text = current
        .seo_title
        .clone()
        .unwrap_or_else(|| format!("{} — {}", current.title, locale.spec.title));
    let description = if current.description.is_empty() {
        format!("{} — {}", current.title, locale.spec.title)
    } else {
        current.description.clone()
    };
    let mut html = String::new();
    html.push_str("<!doctype html>\n<html lang=\"");
    html.push_str(&escape_html(&locale.spec.lang));
    html.push_str("\" data-docs-locale=\"");
    html.push_str(&escape_html(&locale.spec.code));
    html.push_str("\">\n<head>\n<meta charset=\"utf-8\">\n");
    html.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    html.push_str("<title>");
    html.push_str(&escape_html(&title_text));
    html.push_str("</title>\n<meta name=\"description\" content=\"");
    html.push_str(&escape_html(&description));
    html.push_str("\">\n<meta property=\"og:title\" content=\"");
    html.push_str(&escape_html(&title_text));
    html.push_str("\">\n<meta property=\"og:description\" content=\"");
    html.push_str(&escape_html(&description));
    html.push_str("\">\n<meta property=\"og:type\" content=\"article\">\n");
    html.push_str("<meta property=\"og:url\" content=\"");
    html.push_str(&escape_html(&current.url));
    html.push_str("\">\n<meta name=\"twitter:card\" content=\"summary\">\n");
    html.push_str("<meta name=\"twitter:title\" content=\"");
    html.push_str(&escape_html(&title_text));
    html.push_str("\">\n<meta name=\"twitter:description\" content=\"");
    html.push_str(&escape_html(&description));
    html.push_str("\">\n<link rel=\"stylesheet\" href=\"");
    html.push_str(&escape_html(&format!("{asset_base}/docs.css")));
    html.push_str("\">\n<script src=\"");
    html.push_str(&escape_html(&format!("{asset_base}/docs.js")));
    html.push_str("\" defer></script>\n");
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
    html.push_str("<header class=\"docs-topbar\"><a class=\"docs-brand\" href=\"");
    html.push_str(&escape_html(&site_root));
    html.push_str("\">");
    html.push_str(&escape_html(&spec.brand));
    html.push_str("</a><button type=\"button\" class=\"docs-menu-toggle\" aria-controls=\"docs-sidebar\" aria-expanded=\"false\">");
    html.push_str(&escape_html(ui.menu));
    html.push_str("</button><span class=\"docs-topbar-title\">");
    html.push_str(&escape_html(&locale.spec.title));
    html.push_str("</span>");
    let has_titled_groups = locale
        .nav
        .iter()
        .any(|group| group.title.is_some() && !group.entries.is_empty());
    if has_titled_groups {
        html.push_str("<nav class=\"docs-topnav\" aria-label=\"");
        html.push_str(&escape_html(ui.docs_aria));
        html.push_str("\">");
        for group in &locale.nav {
            if let (Some(title), Some(first)) = (&group.title, group.entries.first()) {
                html.push_str("<a href=\"");
                html.push_str(&escape_html(&first.url));
                html.push_str("\">");
                html.push_str(&escape_html(title));
                html.push_str("</a>");
            }
        }
        html.push_str("</nav>");
    }
    html.push_str("<div class=\"docs-locales\" role=\"group\" aria-label=\"");
    html.push_str(&escape_html(ui.language_aria));
    html.push_str("\">");
    for (index, other) in locales.iter().enumerate() {
        let other_has_slug = other.docs.iter().any(|doc| doc.slug == current.slug);
        let target_slug = if other_has_slug {
            current.slug.as_str()
        } else {
            "overview"
        };
        let href = doc_url(&other.base_url, target_slug);
        html.push_str("<a class=\"docs-locale");
        if index == locale_index {
            html.push_str(" active");
        }
        html.push_str("\" href=\"");
        html.push_str(&escape_html(&href));
        html.push_str("\" hreflang=\"");
        html.push_str(&escape_html(&other.spec.lang));
        html.push_str("\" lang=\"");
        html.push_str(&escape_html(&other.spec.lang));
        html.push_str("\" title=\"");
        html.push_str(&escape_html(&other.spec.label));
        html.push('"');
        if index == locale_index {
            html.push_str(" aria-current=\"true\"");
        }
        html.push('>');
        html.push_str(&escape_html(&other.spec.code.to_ascii_uppercase()));
        html.push_str("</a>");
    }
    html.push_str("</div><a class=\"docs-topbar-link\" href=\"");
    html.push_str(&escape_html(&site_root));
    html.push_str("\">");
    html.push_str(&escape_html(ui.landing));
    html.push_str("</a></header>\n");
    html.push_str("<div class=\"docs-layout\">\n<aside id=\"docs-sidebar\" class=\"docs-sidebar\" aria-label=\"");
    html.push_str(&escape_html(ui.docs_aria));
    html.push_str("\"><form class=\"docs-search\" role=\"search\" onsubmit=\"return false\"><label for=\"docs-search-input\">");
    html.push_str(&escape_html(ui.search_label));
    html.push_str("</label><div class=\"docs-search-field\"><input id=\"docs-search-input\" type=\"search\" placeholder=\"");
    html.push_str(&escape_html(ui.search_placeholder));
    html.push_str(
        "\" autocomplete=\"off\"><button type=\"button\" class=\"docs-search-clear\" aria-label=\"",
    );
    html.push_str(&escape_html(ui.clear_search));
    html.push_str("\">×</button></div></form><div class=\"docs-search-results\" aria-live=\"polite\"></div>\n");
    for group in &locale.nav {
        if let Some(title) = &group.title {
            html.push_str("<section class=\"docs-nav-group\"><h2>");
            html.push_str(&escape_html(title));
            html.push_str("</h2><nav aria-label=\"");
            html.push_str(&escape_html(title));
            html.push_str("\">\n");
        } else {
            html.push_str("<nav>\n");
        }
        for entry in &group.entries {
            let class = if entry.slug == current.slug {
                " class=\"active\" aria-current=\"page\""
            } else {
                ""
            };
            html.push_str("<a href=\"");
            html.push_str(&escape_html(&entry.url));
            html.push('"');
            html.push_str(class);
            html.push('>');
            html.push_str(&escape_html(&entry.title));
            html.push_str("</a>\n");
        }
        if group.title.is_some() {
            html.push_str("</nav></section>\n");
        } else {
            html.push_str("</nav>\n");
        }
    }
    html.push_str("</aside>\n<main class=\"docs-main\"><article class=\"markdown-body\">\n");
    html.push_str(&current.html);
    html.push_str("\n</article></main>\n<aside class=\"docs-toc\" aria-label=\"");
    html.push_str(&escape_html(ui.toc_title));
    html.push_str("\"><h2>");
    html.push_str(&escape_html(ui.toc_title));
    html.push_str("</h2>\n");
    if current.headings.is_empty() {
        html.push_str("<p class=\"muted\">");
        html.push_str(&escape_html(ui.no_sections));
        html.push_str("</p>\n");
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

fn prepare_locale(
    spec: &DocsSpec,
    source_dir: &Path,
    locale: &LocaleSpec,
    locale_index: usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> PreparedLocale {
    let base = spec.base_path.trim_end_matches('/');
    let base_rel_root = spec.base_path.trim_start_matches('/');
    let public_docs_base = if spec.site_base_path.is_empty() {
        base.to_string()
    } else {
        format!("{}{}", spec.site_base_path, base)
    };
    let is_default = locale_index == 0;
    let base_url = if is_default {
        public_docs_base
    } else {
        format!("{public_docs_base}/{}", locale.code)
    };
    let base_rel = if is_default {
        base_rel_root.to_string()
    } else {
        format!("{base_rel_root}/{}", locale.code)
    };
    let sources_path = format!("{}.sources", locale.config_path);
    let sources = resolve_sources(&locale.sources, source_dir, &sources_path, diagnostics);
    if sources.is_empty() {
        return PreparedLocale {
            spec: locale.clone(),
            docs: Vec::new(),
            base_url,
            nav: Vec::new(),
            search_entries: Vec::new(),
        };
    }
    let overview_rel = if let Some(overview) = &locale.overview {
        if sources.iter().any(|doc| &doc.rel_path == overview) {
            overview.clone()
        } else {
            error(
                diagnostics,
                format!("{}.overview", locale.config_path),
                format!("docs overview `{overview}` is not matched by sources"),
            );
            return PreparedLocale {
                spec: locale.clone(),
                docs: Vec::new(),
                base_url,
                nav: Vec::new(),
                search_entries: Vec::new(),
            };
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
                    diagnostics,
                    &sources_path,
                    format!(
                        "docs source `{}` has invalid slug `{stem}`",
                        source_doc.rel_path
                    ),
                );
                continue;
            }
            if stem == "overview" {
                error(
                    diagnostics,
                    &sources_path,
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
                diagnostics,
                &sources_path,
                format!(
                    "duplicate docs slug `{slug}` from `{}`",
                    source_doc.rel_path
                ),
            );
            continue;
        }
        let (front_matter, body) = split_front_matter(&source_doc.content);
        let title = front_matter
            .title
            .clone()
            .filter(|text| !text.trim().is_empty())
            .unwrap_or_else(|| title_from_source(&body, &slug));
        let description = front_matter
            .description
            .clone()
            .or_else(|| extract_description(&body))
            .unwrap_or_default();
        let search_body = searchable_text(&body);
        let (html, headings) = render_markdown(&body, &base_url);
        let url = doc_url(&base_url, &slug);
        let output_path = if slug == "overview" {
            format!("{base_rel}/index.html")
        } else {
            format!("{base_rel}/{slug}/index.html")
        };
        rendered_docs.push(RenderedDoc {
            slug,
            title,
            nav_title: front_matter.nav_title,
            description,
            seo_title: front_matter.seo_title,
            output_path,
            url,
            html,
            headings,
            search_body,
        });
    }
    rendered_docs.sort_by(|left, right| {
        let left_key = (left.slug != "overview", left.slug.clone());
        let right_key = (right.slug != "overview", right.slug.clone());
        left_key.cmp(&right_key)
    });
    if !diagnostics.is_empty() {
        return PreparedLocale {
            spec: locale.clone(),
            docs: Vec::new(),
            base_url,
            nav: Vec::new(),
            search_entries: Vec::new(),
        };
    }
    let mut docs_by_slug: BTreeMap<String, &RenderedDoc> = BTreeMap::new();
    for doc in &rendered_docs {
        docs_by_slug.insert(doc.slug.clone(), doc);
    }
    let mut nav = Vec::new();
    let mut listed = BTreeSet::new();
    for (group_index, group) in locale.navigation.iter().enumerate() {
        let mut entries = Vec::new();
        for (item_index, slug) in group.items.iter().enumerate() {
            if let Some(doc) = docs_by_slug.get(slug) {
                listed.insert(slug.clone());
                entries.push(NavEntryView {
                    slug: doc.slug.clone(),
                    title: doc.nav_label(),
                    url: doc.url.clone(),
                });
            } else {
                error(
                    diagnostics,
                    format!(
                        "{}.navigation.{}.items.{}",
                        locale.config_path, group_index, item_index
                    ),
                    format!("navigation item `{slug}` references unknown docs slug"),
                );
            }
        }
        nav.push(NavGroupView {
            title: Some(group.title.clone()),
            entries,
        });
    }
    let mut unlisted = Vec::new();
    for doc in &rendered_docs {
        if !listed.contains(&doc.slug) {
            unlisted.push(NavEntryView {
                slug: doc.slug.clone(),
                title: doc.nav_label(),
                url: doc.url.clone(),
            });
        }
    }
    if !unlisted.is_empty() {
        if locale.navigation.is_empty() {
            nav.push(NavGroupView {
                title: None,
                entries: unlisted,
            });
        } else {
            nav.push(NavGroupView {
                title: Some(ui_strings(&locale.lang).other.to_string()),
                entries: unlisted,
            });
        }
    }
    if locale.navigation.is_empty() {
        nav.clear();
        nav.push(NavGroupView {
            title: None,
            entries: rendered_docs
                .iter()
                .map(|doc| NavEntryView {
                    slug: doc.slug.clone(),
                    title: doc.nav_label(),
                    url: doc.url.clone(),
                })
                .collect(),
        });
    }
    let search_entries = rendered_docs
        .iter()
        .map(|doc| SearchEntry {
            title: doc.title.clone(),
            url: doc.url.clone(),
            headings: doc
                .headings
                .iter()
                .map(|heading| heading.text.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
            body: doc.search_body.clone(),
        })
        .collect();
    PreparedLocale {
        spec: locale.clone(),
        docs: rendered_docs,
        base_url,
        nav,
        search_entries,
    }
}

/// Validate/build docs pages from DADL source into `out_dir`. Returns an empty report
/// when no `docs` section is declared.
pub fn build_docs(
    source: &str,
    format: DocumentFormat,
    model_dir: Option<&Path>,
    out_dir: &Path,
) -> Result<DocsBuildReport, Vec<Diagnostic>> {
    build_docs_with_base_path(source, format, model_dir, out_dir, None)
}

/// Validate/build docs pages with an optional public URL base path override.
pub fn build_docs_with_base_path(
    source: &str,
    format: DocumentFormat,
    model_dir: Option<&Path>,
    out_dir: &Path,
    base_path_override: Option<&str>,
) -> Result<DocsBuildReport, Vec<Diagnostic>> {
    let root = parse_document(source, format)?;
    let mut diagnostics = Vec::new();
    let Some(mut spec) = parse_docs_section(&root, &mut diagnostics) else {
        return Ok(DocsBuildReport::default());
    };
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    if let Some(raw) = base_path_override {
        match normalize_public_base_path(raw) {
            Some(path) => spec.site_base_path = path,
            None => {
                return Err(vec![Diagnostic::error(
                    "DADL_INVALID_DOCS",
                    "base_path",
                    "base path must be a safe absolute URL prefix such as `/dadl` or `/`",
                )]);
            }
        }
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
    let mut locales = Vec::new();
    for (index, locale) in spec.locales.iter().enumerate() {
        locales.push(prepare_locale(
            &spec,
            &source_dir,
            locale,
            index,
            &mut diagnostics,
        ));
    }
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    let base_rel = spec.base_path.trim_start_matches('/');
    let css_path = format!("{base_rel}/docs.css");
    let js_path = format!("{base_rel}/docs.js");
    let mut locale_payloads = serde_json::Map::new();
    for locale in &locales {
        let ui = ui_strings(&locale.spec.lang);
        locale_payloads.insert(
            locale.spec.code.clone(),
            serde_json::json!({
                "entries": locale.search_entries,
                "strings": {
                    "noResults": ui.no_results,
                    "clearSearch": ui.clear_search,
                    "searchLabel": ui.search_label,
                    "landing": ui.landing,
                    "menu": ui.menu,
                }
            }),
        );
    }
    let payload = serde_json::json!({ "locales": locale_payloads });
    let docs_js = format!(
        "const DADL_DOCS = {};\n{}",
        serde_json::to_string(&payload).expect("docs search payload is serializable"),
        DOCS_JS_RUNTIME
    );
    let mut prepared_pages = Vec::new();
    for (locale_index, locale) in locales.iter().enumerate() {
        for doc in &locale.docs {
            prepared_pages.push((
                doc.output_path.clone(),
                render_docs_page(&spec, locale_index, &locales, doc),
            ));
        }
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
    if let Err(error) = write_output(&out_dir.join(&js_path), docs_js.as_bytes(), out_dir) {
        return Err(vec![error]);
    }
    pages.sort();
    Ok(DocsBuildReport {
        pages,
        assets: vec![css_path, js_path],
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

        let localized = parse_document(
            r#"
version: 1
application:
  id: docs-localized
  name: Docs Localized
docs:
  source_root: ../..
  locales:
    - code: en-US
      label: English
      title: Documentation
      sources: [README.md, docs/*.md]
      overview: README.md
      navigation:
        - title: Getting started
          items: [overview, language]
    - code: ru-RU
      label: Русский
      sources: [docs/ru-RU/README.md, docs/ru-RU/*.md]
      overview: docs/ru-RU/README.md
"#,
            DocumentFormat::Yaml,
        )
        .expect("parse localized");
        let mut diagnostics = Vec::new();
        validate_docs_section(&localized, &mut diagnostics);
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
        assert_eq!(report.assets, vec!["docs/docs.css", "docs/docs.js"]);
        let overview = fs::read_to_string(out.join("docs/index.html")).unwrap();
        assert!(overview.contains("<title>DADL Overview — Documentation</title>"));
        assert!(overview.contains("<html lang=\"en\" data-docs-locale=\"en\">"));
        assert!(overview.contains("<link rel=\"stylesheet\" href=\"/docs/docs.css\">"));
        assert!(overview.contains("<script src=\"/docs/docs.js\" defer></script>"));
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
        assert!(overview.contains("Search documentation"));
        let language = fs::read_to_string(out.join("docs/language/index.html")).unwrap();
        assert!(language.contains("<title>Language Reference — Documentation</title>"));
        assert!(language.contains("<h2 id=\"rules\">Rules</h2>"));
        assert!(language.contains("<h3 id=\"deep\">Deep</h3>"));
        assert!(language.contains("<a href=\"/docs/\">DADL Overview</a>"));
        assert!(language.contains("href=\"/docs/\">overview</a>"));
        assert!(language.contains("## not a heading"));
        assert!(out.join("docs/docs.css").is_file());
        assert!(out.join("docs/docs.js").is_file());
        let script = fs::read_to_string(out.join("docs/docs.js")).unwrap();
        assert!(script.contains("const DADL_DOCS"));
        assert!(script.contains("DADL Overview"));
        assert!(script.contains("en"));
        let _ = fs::remove_dir_all(dir);
        let _ = fs::remove_dir_all(out);
    }

    #[test]
    fn builds_localized_docs_with_navigation_search_and_enhancements() {
        let dir = temp_dir("localized");
        fs::create_dir_all(dir.join("docs/ru-RU")).unwrap();
        fs::write(
            dir.join("README.md"),
            "# DADL Overview\n\nSee [language](docs/language.md).\n\n## Details\n\nBody text.\n",
        )
        .unwrap();
        fs::write(
            dir.join("docs/language.md"),
            "---\ntitle: Language Reference\nnavTitle: Language\nseoTitle: Language Guide — DADL\ndescription: Language docs description\n---\n# Language Reference\n\n> **Note:** Read carefully.\n\n```mermaid\nflowchart TD\n  A --> B\n```\n\nBack to [overview](../README.md).\n",
        )
        .unwrap();
        fs::write(
            dir.join("docs/ru-RU/README.md"),
            "# Обзор DADL\n\nСмотрите [язык](language.md).\n\n## Подробности\n\nТекст.\n",
        )
        .unwrap();
        fs::write(
            dir.join("docs/ru-RU/language.md"),
            "---\nnav_title: Язык\n---\n# Справочник языка\n\nВернуться к [обзору](README.md).\n",
        )
        .unwrap();
        let model = r#"
version: 1
application:
  id: docs-localized
  name: Docs Localized
docs:
  brand: DADL
  base_path: /docs
  locales:
    - code: en-US
      label: English
      title: Documentation
      sources: [README.md, docs/*.md]
      overview: README.md
      navigation:
        - title: Getting started
          items: [overview, language]
    - code: ru-RU
      label: Русский
      title: Документация
      sources: [docs/ru-RU/README.md, docs/ru-RU/*.md]
      overview: docs/ru-RU/README.md
      navigation:
        - title: Начало работы
          items: [overview, language]
"#;
        let out = temp_dir("localized-out");
        let report = build_docs(model, DocumentFormat::Yaml, Some(&dir), &out).expect("build docs");
        assert_eq!(
            report.pages,
            vec![
                "docs/index.html",
                "docs/language/index.html",
                "docs/ru-RU/index.html",
                "docs/ru-RU/language/index.html",
            ]
        );
        assert_eq!(report.assets, vec!["docs/docs.css", "docs/docs.js"]);

        let en_language = fs::read_to_string(out.join("docs/language/index.html")).unwrap();
        assert!(en_language.contains("<html lang=\"en-US\" data-docs-locale=\"en-US\">"));
        assert!(en_language.contains("<title>Language Guide — DADL</title>"));
        assert!(
            en_language
                .contains("<meta name=\"description\" content=\"Language docs description\">")
        );
        assert!(!en_language.contains("title: Language Reference"));
        assert!(en_language.contains(
            "<a href=\"/docs/language/\" class=\"active\" aria-current=\"page\">Language</a>"
        ));
        assert!(en_language.contains("<h1>Language Reference</h1>"));
        assert!(en_language.contains("<blockquote class=\"callout-note\">"));
        assert!(
            en_language.contains("<div class=\"mermaid\" data-mermaid-block=\"true\">flowchart TD")
        );
        assert!(en_language.contains("<h2>Getting started</h2>"));
        assert!(en_language.contains(
            "<a class=\"docs-locale active\" href=\"/docs/language/\" hreflang=\"en-US\" lang=\"en-US\" title=\"English\" aria-current=\"true\">EN-US</a>"
        ));
        assert!(en_language.contains(
            "<a class=\"docs-locale\" href=\"/docs/ru-RU/language/\" hreflang=\"ru-RU\" lang=\"ru-RU\" title=\"Русский\">RU-RU</a>"
        ));
        assert!(en_language.contains(
            "<button type=\"button\" class=\"docs-menu-toggle\" aria-controls=\"docs-sidebar\" aria-expanded=\"false\">Menu</button>"
        ));
        assert!(en_language.contains("<aside id=\"docs-sidebar\" class=\"docs-sidebar\""));

        let ru_language = fs::read_to_string(out.join("docs/ru-RU/language/index.html")).unwrap();
        assert!(ru_language.contains("<html lang=\"ru-RU\" data-docs-locale=\"ru-RU\">"));
        assert!(ru_language.contains("<title>Справочник языка — Документация</title>"));
        assert!(ru_language.contains(
            "<a href=\"/docs/ru-RU/language/\" class=\"active\" aria-current=\"page\">Язык</a>"
        ));
        assert!(ru_language.contains("<a href=\"/docs/ru-RU/\">Обзор DADL</a>"));
        assert!(ru_language.contains("Поиск по документации"));
        assert!(ru_language.contains("На этой странице"));
        assert!(ru_language.contains("На главную"));
        assert!(ru_language.contains("<h2>Начало работы</h2>"));
        assert!(ru_language.contains("href=\"/docs/ru-RU/\">обзору</a>"));
        assert!(ru_language.contains("href=\"/docs/language/\" hreflang=\"en-US\""));
        assert!(ru_language.contains("aria-current=\"true\">RU-RU</a>"));
        assert!(ru_language.contains(
            "<button type=\"button\" class=\"docs-menu-toggle\" aria-controls=\"docs-sidebar\" aria-expanded=\"false\">Меню</button>"
        ));

        let ru_overview = fs::read_to_string(out.join("docs/ru-RU/index.html")).unwrap();
        assert!(ru_overview.contains("href=\"/docs/ru-RU/language/\""));
        assert!(ru_overview.contains("<a href=\"/docs/ru-RU/language/\">Язык</a>"));
        assert!(ru_overview.contains(
            "<a href=\"/docs/ru-RU/\" class=\"active\" aria-current=\"page\">Обзор DADL</a>"
        ));

        let script = fs::read_to_string(out.join("docs/docs.js")).unwrap();
        assert!(script.contains("\"en-US\""));
        assert!(script.contains("\"ru-RU\""));
        assert!(script.contains("Справочник языка"));
        assert!(script.contains("Language Reference"));
        assert!(script.contains("На главную"));
        assert!(script.contains("\"menu\":\"Menu\""));
        assert!(script.contains("\"menu\":\"Меню\""));
        assert!(script.contains("sidebar.classList.toggle(\"open\", open)"));
        assert!(script.contains("event.key === \"Escape\""));
        let css = fs::read_to_string(out.join("docs/docs.css")).unwrap();
        assert!(css.contains(".docs-topbar button.docs-menu-toggle { display: none;"));
        assert!(css.contains(".docs-sidebar.open { display: block; }"));
        assert!(css.contains("flex-direction: column; flex-wrap: nowrap;"));
        assert!(css.contains("body.docs-menu-open { overflow: hidden; }"));
        let _ = fs::remove_dir_all(dir);
        let _ = fs::remove_dir_all(out);
    }

    #[test]
    fn rejects_invalid_locales_and_navigation_before_writing() {
        let dir = temp_dir("locale-errors");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("README.md"), "# Readme\n").unwrap();
        let model = r#"
version: 1
application:
  id: docs-errors
  name: Docs Errors
docs:
  locales:
    - code: ru
      label: Русский
      sources: [README.md]
      unknown: true
      navigation:
        - title: Group
          items: [overview]
          extra: true
    - code: ru-RU
      sources: []
    - code: ru-RU
      sources: [README.md]
      navigation:
        - title: Group
          items: [overview, overview]
"#;
        let out = temp_dir("locale-errors-out");
        let diagnostics =
            build_docs(model, DocumentFormat::Yaml, Some(&dir), &out).expect_err("invalid locales");
        for path in [
            "docs.locales.0.code",
            "docs.locales.0.unknown",
            "docs.locales.0.navigation.0.extra",
            "docs.locales.1.sources",
            "docs.locales.2.code",
            "docs.locales.2.navigation.0.items.1",
        ] {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == "DADL_INVALID_DOCS"
                        && diagnostic.path == path),
                "missing diagnostic at {path}: {diagnostics:?}"
            );
        }
        assert!(!out.exists());

        let unknown_nav = r#"
version: 1
application:
  id: docs-errors
  name: Docs Errors
docs:
  locales:
    - code: en-US
      sources: [README.md]
      navigation:
        - title: Group
          items: [missing]
"#;
        let diagnostics = build_docs(unknown_nav, DocumentFormat::Yaml, Some(&dir), &out)
            .expect_err("unknown navigation item");
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_DOCS"
                && diagnostic.path == "docs.locales.0.navigation.0.items.0"
        }));
        assert!(!out.exists());
        let _ = fs::remove_dir_all(dir);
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
        assert!(language.contains("href=\"/docs/\">"));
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
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn applies_site_base_path_to_docs_urls_without_changing_output_paths() {
        let dir = temp_dir("base-path");
        fs::create_dir_all(dir.join("docs")).unwrap();
        fs::write(
            dir.join("README.md"),
            "# Docs Home\n\nSee [language](docs/language.md).\n",
        )
        .unwrap();
        fs::write(
            dir.join("docs/language.md"),
            "# Language\n\nBack to [overview](../README.md).\n",
        )
        .unwrap();
        let model = r#"
version: 1
application:
  id: docs-base
  name: Docs Base
site:
  base_path: /dadl/
docs:
  base_path: /docs
  sources: [README.md, docs/*.md]
  overview: README.md
"#;
        let out = temp_dir("base-path-out");
        let report = build_docs(model, DocumentFormat::Yaml, Some(&dir), &out).expect("build docs");
        assert_eq!(
            report.pages,
            vec!["docs/index.html", "docs/language/index.html"]
        );
        assert_eq!(report.assets, vec!["docs/docs.css", "docs/docs.js"]);
        let overview = fs::read_to_string(out.join("docs/index.html")).unwrap();
        assert!(overview.contains("<link rel=\"stylesheet\" href=\"/dadl/docs/docs.css\">"));
        assert!(overview.contains("<script src=\"/dadl/docs/docs.js\" defer></script>"));
        assert!(overview.contains("<a class=\"docs-brand\" href=\"/dadl/\">DADL</a>"));
        assert!(overview.contains("<a class=\"docs-topbar-link\" href=\"/dadl/\">Landing</a>"));
        assert!(overview.contains("<a href=\"/dadl/docs/language/\">Language</a>"));
        assert!(overview.contains("href=\"/dadl/docs/language/\""));
        assert!(overview.contains("href=\"/dadl/docs/\""));
        let language = fs::read_to_string(out.join("docs/language/index.html")).unwrap();
        assert!(language.contains("href=\"/dadl/docs/\">overview</a>"));
        let script = fs::read_to_string(out.join("docs/docs.js")).unwrap();
        assert!(script.contains("\"url\":\"/dadl/docs/\""));
        assert!(script.contains("\"url\":\"/dadl/docs/language/\""));
        assert!(!out.join("dadl").exists());
        let _ = fs::remove_dir_all(out);

        let override_model = r#"
version: 1
application:
  id: docs-base-override
  name: Docs Base Override
docs:
  base_path: /docs
  sources: [README.md, docs/*.md]
  overview: README.md
"#;
        let out = temp_dir("base-path-override");
        let report = build_docs_with_base_path(
            override_model,
            DocumentFormat::Yaml,
            Some(&dir),
            &out,
            Some("/override/"),
        )
        .expect("build with override");
        assert_eq!(
            report.pages,
            vec!["docs/index.html", "docs/language/index.html"]
        );
        let overview = fs::read_to_string(out.join("docs/index.html")).unwrap();
        assert!(overview.contains("<link rel=\"stylesheet\" href=\"/override/docs/docs.css\">"));
        assert!(overview.contains("<a class=\"docs-brand\" href=\"/override/\">DADL</a>"));
        assert!(overview.contains("<a href=\"/override/docs/language/\">Language</a>"));
        let script = fs::read_to_string(out.join("docs/docs.js")).unwrap();
        assert!(script.contains("\"url\":\"/override/docs/language/\""));
        let _ = fs::remove_dir_all(out);

        let invalid_out = temp_dir("base-path-invalid");
        let diagnostics = build_docs_with_base_path(
            override_model,
            DocumentFormat::Yaml,
            Some(&dir),
            &invalid_out,
            Some("../bad"),
        )
        .expect_err("invalid override");
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_DOCS" && diagnostic.path == "base_path"
        }));
        assert!(!invalid_out.exists());
        let _ = fs::remove_dir_all(dir);
    }
}
