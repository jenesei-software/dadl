//! Documentation plugin package: `@dadl/plugin-docs`.

mod docs;

use dadl_kernel::{Plugin, PluginManifest, PluginRegistry};
use dadl_model::Diagnostic;
use dadl_parser::RawValue;
use std::sync::Arc;

pub use docs::{DocsBuildReport, build_docs, build_docs_with_base_path};

pub const DOCS_PLUGIN_ID: &str = "@dadl/plugin-docs";

pub fn docs_manifest() -> PluginManifest {
    let mut manifest = PluginManifest::standard(
        DOCS_PLUGIN_ID,
        "Markdown documentation collections, layout, and static docs pages",
        &["docs"],
    )
    .with_platform_requires(&["@dadl/plugin-html", "@dadl/plugin-site"]);
    manifest.capabilities.commands = vec!["build".to_string()];
    manifest
}

pub fn manifests() -> Vec<PluginManifest> {
    vec![docs_manifest()]
}

pub struct DocsPlugin;

impl Plugin for DocsPlugin {
    fn manifest(&self) -> PluginManifest {
        docs_manifest()
    }

    fn validate_section(&self, section: &str, root: &RawValue, diagnostics: &mut Vec<Diagnostic>) {
        if section == "docs" {
            docs::validate_docs_section(root, diagnostics);
        }
    }
}

/// Register the docs plugin in a kernel registry.
pub fn register(registry: &mut PluginRegistry) -> Result<(), String> {
    registry.register_plugin(Arc::new(DocsPlugin))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use dadl_kernel::KERNEL_VERSION;
    use dadl_parser::{DocumentFormat, parse_document};

    #[test]
    fn manifest_registers_docs_plugin_and_validates_section_hook() {
        let manifest = docs_manifest();
        assert_eq!(manifest.id, DOCS_PLUGIN_ID);
        assert_eq!(manifest.capabilities.sections, vec!["docs"]);
        assert_eq!(
            manifest
                .requires
                .iter()
                .map(|dependency| dependency.id.as_str())
                .collect::<Vec<_>>(),
            vec!["@dadl/plugin-html", "@dadl/plugin-site"]
        );
        assert!(
            manifest
                .requires
                .iter()
                .all(|dependency| dependency.version.as_deref() == Some("^0.1"))
        );
        assert_eq!(
            manifest.manifest_version,
            dadl_kernel::MANIFEST_SCHEMA_VERSION
        );
        assert_eq!(manifest.abi, dadl_kernel::host_abi_requirement());
        assert_eq!(manifest.capabilities.commands, vec!["build"]);
        assert_eq!(KERNEL_VERSION, "0.1.0");
        let mut registry = PluginRegistry::new();
        register(&mut registry).expect("register docs plugin");
        assert!(registry.plugin(DOCS_PLUGIN_ID).is_some());
        let root = parse_document(
            "version: 1\napplication:\n  id: x\n  name: X\ndocs:\n  sources: [README.md]\n",
            DocumentFormat::Yaml,
        )
        .unwrap();
        let mut diagnostics = Vec::new();
        DocsPlugin.validate_section("docs", &root, &mut diagnostics);
        assert!(diagnostics.is_empty());
    }
}
