//! HTML and static site plugin package: `@dadl/plugin-html`,
//! `@dadl/plugin-site`, and `@dadl/preset-site`.

mod site;

use dadl_kernel::{Plugin, PluginManifest, PluginRegistry};
use dadl_model::Diagnostic;
use dadl_parser::RawValue;
use std::sync::Arc;

pub use site::{
    SiteBuildReport, build_site, build_site_with_registry, build_site_with_registry_and_base_path,
};

pub const HTML_PLUGIN_ID: &str = "@dadl/plugin-html";
pub const SITE_PLUGIN_ID: &str = "@dadl/plugin-site";
pub const PRESET_SITE_ID: &str = "@dadl/preset-site";

pub fn html_manifest() -> PluginManifest {
    let mut manifest = PluginManifest::new(
        HTML_PLUGIN_ID,
        "0.1.0",
        "^0.1",
        "HTML element primitives and static assets",
        &[],
    );
    manifest.capabilities.components = vec!["html.element".to_string(), "html.asset".to_string()];
    manifest
}

pub fn site_manifest() -> PluginManifest {
    let mut manifest = PluginManifest::new(
        SITE_PLUGIN_ID,
        "0.1.0",
        "^0.1",
        "Static multi-page site routes, pages, and build output",
        &["site"],
    )
    .with_requires(&[HTML_PLUGIN_ID]);
    manifest.capabilities.commands = vec!["build".to_string()];
    manifest
}

pub fn preset_site_manifest() -> PluginManifest {
    PluginManifest::new(
        PRESET_SITE_ID,
        "0.1.0",
        "^0.1",
        "Site preset: HTML primitives, static site builder, docs, and wordmark",
        &[],
    )
    .with_includes(&[
        HTML_PLUGIN_ID,
        SITE_PLUGIN_ID,
        "@dadl/plugin-docs",
        "@dadl/plugin-particle-wordmark",
    ])
}

pub fn manifests() -> Vec<PluginManifest> {
    vec![html_manifest(), site_manifest(), preset_site_manifest()]
}

pub struct HtmlPlugin;

impl Plugin for HtmlPlugin {
    fn manifest(&self) -> PluginManifest {
        html_manifest()
    }
}

pub struct SitePlugin;

impl Plugin for SitePlugin {
    fn manifest(&self) -> PluginManifest {
        site_manifest()
    }

    fn validate_section(&self, section: &str, root: &RawValue, diagnostics: &mut Vec<Diagnostic>) {
        if section == "site" {
            site::validate_site_section(root, diagnostics);
        }
    }
}

pub struct PresetSitePlugin;

impl Plugin for PresetSitePlugin {
    fn manifest(&self) -> PluginManifest {
        preset_site_manifest()
    }
}

/// Register HTML, site, and preset-site plugins in a kernel registry.
pub fn register(registry: &mut PluginRegistry) -> Result<(), String> {
    registry.register_plugin(Arc::new(HtmlPlugin))?;
    registry.register_plugin(Arc::new(SitePlugin))?;
    registry.register_plugin(Arc::new(PresetSitePlugin))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use dadl_kernel::{KERNEL_VERSION, PluginDeclaration};
    use dadl_model::Diagnostic;
    use dadl_parser::{DocumentFormat, parse_document};

    fn validate(source: &str) -> Vec<Diagnostic> {
        let root = parse_document(source, DocumentFormat::Yaml).expect("parse document");
        let mut diagnostics = Vec::new();
        SitePlugin.validate_section("site", &root, &mut diagnostics);
        diagnostics
    }

    #[test]
    fn manifests_and_preset_site_are_registered() {
        let mut registry = PluginRegistry::new();
        register(&mut registry).expect("register site plugins");
        registry
            .register(
                PluginManifest::new(
                    "@dadl/plugin-docs",
                    "0.1.0",
                    "^0.1",
                    "Docs test descriptor",
                    &["docs"],
                )
                .with_requires(&[HTML_PLUGIN_ID, SITE_PLUGIN_ID]),
            )
            .expect("register docs test descriptor");
        registry
            .register(
                PluginManifest::new(
                    "@dadl/plugin-particle-wordmark",
                    "0.1.0",
                    "^0.1",
                    "Wordmark test descriptor",
                    &["site"],
                )
                .with_requires(&[HTML_PLUGIN_ID, SITE_PLUGIN_ID]),
            )
            .expect("register wordmark test descriptor");
        let ids: Vec<String> = registry
            .manifests()
            .into_iter()
            .map(|manifest| manifest.id.clone())
            .collect();
        assert_eq!(
            ids,
            vec![
                "@dadl/plugin-docs",
                HTML_PLUGIN_ID,
                "@dadl/plugin-particle-wordmark",
                SITE_PLUGIN_ID,
                PRESET_SITE_ID,
            ]
        );
        assert_eq!(KERNEL_VERSION, "0.1.0");
        let resolved = registry
            .resolve_declarations(&[PluginDeclaration {
                id: PRESET_SITE_ID.to_string(),
                version: None,
                config: None,
            }])
            .expect("resolve preset-site");
        assert_eq!(
            resolved.ids(),
            vec![
                HTML_PLUGIN_ID,
                SITE_PLUGIN_ID,
                "@dadl/plugin-docs",
                "@dadl/plugin-particle-wordmark",
                PRESET_SITE_ID,
            ]
        );
        assert!(resolved.provides_section("site"));
    }

    #[test]
    fn validates_site_tree_head_routes_and_assets() {
        let source = r#"
version: 1
application:
  id: site-demo
  name: Site Demo
site:
  title: Site Demo
  lang: en
  head:
    meta:
      - name: viewport
        content: width=device-width, initial-scale=1
    fonts:
      - family: Bricolage Grotesque
        weights: [800]
    stylesheets: [/styles.css]
    scripts: [/app.js]
  pages:
    landing:
      body:
        - element: main
          id: stage
          class: stage
          attributes:
            data-x: "1"
          children:
            - element: h1
              text: DADL
            - element: a
              attributes:
                href: /docs
              text: Docs
  routes:
    - path: /
      page: landing
  assets:
    - path: styles.css
      content: "body { margin: 0; }"
"#;
        assert!(validate(source).is_empty());

        let invalid = validate(
            r#"
version: 1
application:
  id: bad-site
  name: Bad Site
site:
  pages:
    landing:
      body:
        - element: BadTag
        - element: div
          attributes:
            nested:
              bad: true
    BadPage:
      body: []
  routes:
    - path: /../escape
      page: ghost
    - path: /
      page: landing
    - path: /
      page: landing
  assets:
    - path: /abs.css
      content: x
    - path: a.css
    - path: b.css
      content: x
      file: other.css
"#,
        );
        let expected_paths = [
            "site.pages.landing.body.0.element",
            "site.pages.landing.body.1.attributes.nested",
            "site.pages.BadPage",
            "site.routes.0.path",
            "site.routes.0.page",
            "site.routes.2.path",
            "site.assets.0.path",
            "site.assets.1",
            "site.assets.2",
        ];
        for path in expected_paths {
            assert!(
                invalid
                    .iter()
                    .any(|diagnostic| diagnostic.code == "DADL_INVALID_SITE"
                        && diagnostic.path == path),
                "missing diagnostic at {path}: {invalid:?}"
            );
        }
    }
}
