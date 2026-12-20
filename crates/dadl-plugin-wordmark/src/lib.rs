//! Particle wordmark component plugin: `@dadl/plugin-particle-wordmark`.

use dadl_kernel::{ComponentAsset, ComponentRender, Plugin, PluginManifest, PluginRegistry};
use dadl_model::Diagnostic;
use dadl_parser::RawValue;
use std::sync::Arc;

pub const WORDMARK_PLUGIN_ID: &str = "@dadl/plugin-particle-wordmark";
pub const WORDMARK_COMPONENT: &str = "particle_wordmark";

const DEFAULT_COLORS: [&str; 5] = ["#F3F2EE", "#7CC2F5", "#0C8CE9", "#9747FF", "#FFD66B"];

pub fn wordmark_manifest() -> PluginManifest {
    let mut manifest = PluginManifest::standard(
        WORDMARK_PLUGIN_ID,
        "Interactive canvas particle wordmark component",
        &["site"],
    )
    .with_platform_requires(&["@dadl/plugin-html", "@dadl/plugin-site"]);
    manifest.capabilities.components = vec![WORDMARK_COMPONENT.to_string()];
    manifest
}

pub fn manifests() -> Vec<PluginManifest> {
    vec![wordmark_manifest()]
}

pub struct WordmarkPlugin;

impl Plugin for WordmarkPlugin {
    fn manifest(&self) -> PluginManifest {
        wordmark_manifest()
    }

    fn validate_section(&self, section: &str, root: &RawValue, diagnostics: &mut Vec<Diagnostic>) {
        if section == "site" {
            validate_site_components(root, diagnostics);
        }
    }

    fn render_component(
        &self,
        component: &str,
        props: Option<&RawValue>,
    ) -> Result<Option<ComponentRender>, Diagnostic> {
        if component != WORDMARK_COMPONENT {
            return Ok(None);
        }
        let parsed = parse_wordmark_props(props)?;
        let escaped_text = escape_html(&parsed.text);
        let colors = parsed.colors.join(",");
        let html = format!(
            "<div class=\"wordmark-wrap\" data-wordmark-text=\"{}\" data-wordmark-colors=\"{}\">\n  <canvas class=\"wordmark-canvas\" aria-hidden=\"true\"></canvas>\n  <h1 class=\"wordmark\">{}</h1>\n</div>",
            escape_html(&parsed.text),
            escape_html(&colors),
            escaped_text
        );
        let head_html = "<link rel=\"stylesheet\" href=\"/assets/particle-wordmark.css\">\n<script src=\"/assets/particle-wordmark.js\" defer></script>\n".to_string();
        let assets = vec![
            ComponentAsset {
                path: "assets/particle-wordmark.css".to_string(),
                content: include_bytes!("../assets/particle-wordmark.css").to_vec(),
            },
            ComponentAsset {
                path: "assets/particle-wordmark.js".to_string(),
                content: include_bytes!("../assets/particle-wordmark.js").to_vec(),
            },
        ];
        Ok(Some(ComponentRender {
            html,
            head_html,
            assets,
        }))
    }
}

struct WordmarkProps {
    text: String,
    colors: Vec<String>,
}

fn is_hex_color(value: &str) -> bool {
    value.len() == 7
        && value.starts_with('#')
        && value[1..].chars().all(|ch| ch.is_ascii_hexdigit())
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn parse_wordmark_props(props: Option<&RawValue>) -> Result<WordmarkProps, Diagnostic> {
    let Some(props) = props else {
        return Err(Diagnostic::error(
            "DADL_INVALID_WORDMARK",
            "props",
            "particle_wordmark requires props with `text`",
        ));
    };
    let Some(text) = props.get("text").and_then(RawValue::as_str) else {
        return Err(Diagnostic::error(
            "DADL_INVALID_WORDMARK",
            "props.text",
            "particle_wordmark `text` must be a non-empty string",
        ));
    };
    if text.trim().is_empty() {
        return Err(Diagnostic::error(
            "DADL_INVALID_WORDMARK",
            "props.text",
            "particle_wordmark `text` must be a non-empty string",
        ));
    }
    let colors = match props.get("colors") {
        None => DEFAULT_COLORS
            .iter()
            .map(|color| color.to_string())
            .collect(),
        Some(raw) => {
            let Some(items) = raw.as_sequence() else {
                return Err(Diagnostic::error(
                    "DADL_INVALID_WORDMARK",
                    "props.colors",
                    "particle_wordmark `colors` must be a sequence of hex colors",
                ));
            };
            if items.is_empty() || items.len() > 5 {
                return Err(Diagnostic::error(
                    "DADL_INVALID_WORDMARK",
                    "props.colors",
                    "particle_wordmark `colors` must contain 1 to 5 colors",
                ));
            }
            let mut colors = Vec::new();
            for (index, item) in items.iter().enumerate() {
                match item.as_str() {
                    Some(color) if is_hex_color(color) => colors.push(color.to_string()),
                    _ => {
                        return Err(Diagnostic::error(
                            "DADL_INVALID_WORDMARK",
                            format!("props.colors.{index}"),
                            "color must be a #RRGGBB hex string",
                        ));
                    }
                }
            }
            colors
        }
    };
    Ok(WordmarkProps {
        text: text.to_string(),
        colors,
    })
}

fn child_path(path: &str, key: &str) -> String {
    format!("{path}.{key}")
}

fn index_path(path: &str, index: usize) -> String {
    format!("{path}.{index}")
}

fn validate_props(props: Option<&RawValue>, path: &str, diagnostics: &mut Vec<Diagnostic>) {
    let props_path = child_path(path, "props");
    let Some(props) = props else {
        diagnostics.push(Diagnostic::error(
            "DADL_INVALID_WORDMARK",
            child_path(&props_path, "text"),
            "particle_wordmark requires a non-empty `text` string",
        ));
        return;
    };
    let Some(entries) = props.as_mapping() else {
        diagnostics.push(Diagnostic::error(
            "DADL_INVALID_WORDMARK",
            &props_path,
            "particle_wordmark `props` must be a mapping",
        ));
        return;
    };
    for (key, _) in entries {
        if !matches!(key.as_str(), "text" | "colors") {
            diagnostics.push(Diagnostic::error(
                "DADL_INVALID_WORDMARK",
                child_path(&props_path, key),
                format!("unknown particle_wordmark prop `{key}`"),
            ));
        }
    }
    match props.get("text") {
        Some(RawValue::String { value, .. }) if !value.trim().is_empty() => {}
        _ => diagnostics.push(Diagnostic::error(
            "DADL_INVALID_WORDMARK",
            child_path(&props_path, "text"),
            "particle_wordmark `text` must be a non-empty string",
        )),
    }
    if let Some(colors) = props.get("colors") {
        let colors_path = child_path(&props_path, "colors");
        match colors.as_sequence() {
            None => diagnostics.push(Diagnostic::error(
                "DADL_INVALID_WORDMARK",
                &colors_path,
                "particle_wordmark `colors` must be a sequence of hex colors",
            )),
            Some(items) => {
                if items.is_empty() || items.len() > 5 {
                    diagnostics.push(Diagnostic::error(
                        "DADL_INVALID_WORDMARK",
                        &colors_path,
                        "particle_wordmark `colors` must contain 1 to 5 colors",
                    ));
                }
                for (index, item) in items.iter().enumerate() {
                    if !item.as_str().is_some_and(is_hex_color) {
                        diagnostics.push(Diagnostic::error(
                            "DADL_INVALID_WORDMARK",
                            index_path(&colors_path, index),
                            "color must be a #RRGGBB hex string",
                        ));
                    }
                }
            }
        }
    }
}

fn validate_nodes(nodes: &[RawValue], base_path: &str, diagnostics: &mut Vec<Diagnostic>) {
    for (index, node) in nodes.iter().enumerate() {
        let node_path = index_path(base_path, index);
        if node.as_mapping().is_some() {
            let component = node.get("component").and_then(RawValue::as_str);
            if component == Some(WORDMARK_COMPONENT) {
                validate_props(node.get("props"), &node_path, diagnostics);
            }
            if let Some(children) = node.get("children").and_then(RawValue::as_sequence) {
                validate_nodes(children, &child_path(&node_path, "children"), diagnostics);
            }
        }
    }
}

fn validate_site_components(root: &RawValue, diagnostics: &mut Vec<Diagnostic>) {
    let Some(site) = root.get("site") else {
        return;
    };
    let Some(pages) = site.get("pages").and_then(RawValue::as_mapping) else {
        return;
    };
    for (page_id, page) in pages {
        let Some(body) = page.get("body").and_then(RawValue::as_sequence) else {
            continue;
        };
        validate_nodes(body, &format!("site.pages.{page_id}.body"), diagnostics);
    }
}

/// Register the wordmark plugin in a kernel registry.
pub fn register(registry: &mut PluginRegistry) -> Result<(), String> {
    registry.register_plugin(Arc::new(WordmarkPlugin))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use dadl_parser::{DocumentFormat, parse_document};

    fn validate(source: &str) -> Vec<Diagnostic> {
        let root = parse_document(source, DocumentFormat::Yaml).expect("parse");
        let mut diagnostics = Vec::new();
        WordmarkPlugin.validate_section("site", &root, &mut diagnostics);
        diagnostics
    }

    #[test]
    fn validates_wordmark_component_props() {
        let valid = r##"
version: 1
application:
  id: x
  name: X
site:
  pages:
    landing:
      body:
        - component: particle_wordmark
          props:
            text: DADL
            colors: ["#F3F2EE", "#7CC2F5"]
  routes:
    - path: /
      page: landing
"##;
        assert!(validate(valid).is_empty());

        let invalid = valid.replace(
            "text: DADL\n            colors: [\"#F3F2EE\", \"#7CC2F5\"]",
            "text: \"\"\n            colors: [\"bad\", 1, 2, 3, 4, 5]\n            extra: true",
        );
        let diagnostics = validate(&invalid);
        for path in [
            "site.pages.landing.body.0.props.text",
            "site.pages.landing.body.0.props.colors",
            "site.pages.landing.body.0.props.colors.0",
            "site.pages.landing.body.0.props.extra",
        ] {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == "DADL_INVALID_WORDMARK"
                        && diagnostic.path == path),
                "missing diagnostic at {path}: {diagnostics:?}"
            );
        }
    }

    #[test]
    fn renders_markup_head_and_assets() {
        let root = parse_document(
            r##"
version: 1
application:
  id: x
  name: X
site:
  pages:
    landing:
      body:
        - component: particle_wordmark
          props:
            text: "DADL & <site>"
            colors: ["#F3F2EE", "#7CC2F5"]
  routes:
    - path: /
      page: landing
"##,
            DocumentFormat::Yaml,
        )
        .expect("parse");
        let props = root
            .get("site")
            .and_then(|site| site.get("pages"))
            .and_then(|pages| pages.get("landing"))
            .and_then(|page| page.get("body"))
            .and_then(|body| body.as_sequence())
            .and_then(|body| body.first())
            .and_then(|node| node.get("props"));
        let rendered = WordmarkPlugin
            .render_component(WORDMARK_COMPONENT, props)
            .expect("render")
            .expect("known component");
        assert!(
            rendered
                .html
                .contains("data-wordmark-text=\"DADL &amp; &lt;site&gt;\"")
        );
        assert!(
            rendered
                .html
                .contains("<h1 class=\"wordmark\">DADL &amp; &lt;site&gt;</h1>")
        );
        assert!(
            rendered
                .html
                .contains("<canvas class=\"wordmark-canvas\" aria-hidden=\"true\"></canvas>")
        );
        assert!(rendered.head_html.contains("/assets/particle-wordmark.css"));
        assert!(rendered.head_html.contains("/assets/particle-wordmark.js"));
        assert_eq!(rendered.assets.len(), 2);
        let js = String::from_utf8_lossy(&rendered.assets[1].content);
        assert!(js.contains("requestAnimationFrame"));
        assert!(js.contains("prefers-reduced-motion"));
        assert!(js.contains("IntersectionObserver"));
        assert!(js.contains("pagehide"));
        assert!(
            WordmarkPlugin
                .render_component("other", props)
                .expect("unknown")
                .is_none()
        );
    }

    #[test]
    fn registers_manifest_with_component_and_site_dependency() {
        let manifest = wordmark_manifest();
        assert_eq!(manifest.id, WORDMARK_PLUGIN_ID);
        assert_eq!(manifest.capabilities.components, vec![WORDMARK_COMPONENT]);
        assert_eq!(
            manifest
                .requires
                .iter()
                .map(|dependency| dependency.id.as_str())
                .collect::<Vec<_>>(),
            vec!["@dadl/plugin-html", "@dadl/plugin-site"]
        );
        let mut registry = PluginRegistry::new();
        register(&mut registry).expect("register");
        assert!(registry.plugin(WORDMARK_PLUGIN_ID).is_some());
    }
}
