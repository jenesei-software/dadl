//! Standard in-repo DADL plugins and `@dadl/preset-app`.
//!
//! The bare `dadl-kernel` crate ships no standard plugins; applications and tools opt
//! into this package explicitly to enable the standard application capabilities.

use dadl_kernel::{PluginManifest, PluginRegistry};

/// Standard entity, field, computed expression, and dependency model plugin.
pub mod data_core {
    use dadl_kernel::PluginManifest;

    pub const ID: &str = "@dadl/plugin-data-core";

    pub fn manifest() -> PluginManifest {
        PluginManifest::new(
            ID,
            "0.1.0",
            "^0.1",
            "Entity, field, computed expression, and dependency model",
            &["entities"],
        )
    }
}

/// Standard role/record/field permission policy plugin.
pub mod permissions {
    use dadl_kernel::PluginManifest;

    pub const ID: &str = "@dadl/plugin-permissions";

    pub fn manifest() -> PluginManifest {
        PluginManifest::new(
            ID,
            "0.1.0",
            "^0.1",
            "Role, record, and field permission policies",
            &["permissions"],
        )
        .with_requires(&["@dadl/plugin-data-core"])
    }
}

/// Standard state-machine workflow, guard, and audit plugin.
pub mod workflows {
    use dadl_kernel::PluginManifest;

    pub const ID: &str = "@dadl/plugin-workflows";

    pub fn manifest() -> PluginManifest {
        PluginManifest::new(
            ID,
            "0.1.0",
            "^0.1",
            "State-machine workflows, guards, and transition audit",
            &["workflows"],
        )
        .with_requires(&["@dadl/plugin-data-core"])
    }
}

/// Standard declarative views plugin.
pub mod views {
    use dadl_kernel::PluginManifest;

    pub const ID: &str = "@dadl/plugin-views";

    pub fn manifest() -> PluginManifest {
        PluginManifest::new(
            ID,
            "0.1.0",
            "^0.1",
            "Declarative table, form, and card UI views",
            &["views"],
        )
        .with_requires(&["@dadl/plugin-data-core"])
    }
}

/// Standard application preset bundle.
pub mod presets {
    use dadl_kernel::PluginManifest;

    pub const PRESET_APP: &str = "@dadl/preset-app";

    pub fn preset_app() -> PluginManifest {
        PluginManifest::new(
            PRESET_APP,
            "0.1.0",
            "^0.1",
            "Standard application preset: data core, permissions, workflows, views",
            &[],
        )
        .with_includes(&[
            "@dadl/plugin-data-core",
            "@dadl/plugin-permissions",
            "@dadl/plugin-workflows",
            "@dadl/plugin-views",
        ])
    }
}

fn app_manifests() -> Vec<PluginManifest> {
    vec![
        data_core::manifest(),
        permissions::manifest(),
        workflows::manifest(),
        views::manifest(),
        presets::preset_app(),
    ]
}

/// Return all standard plugin manifests in deterministic definition order.
pub fn standard_manifests() -> Vec<PluginManifest> {
    let mut manifests = app_manifests();
    manifests.extend(dadl_plugin_site::manifests());
    manifests.extend(dadl_plugin_docs::manifests());
    manifests.extend(dadl_plugin_wordmark::manifests());
    manifests
}

/// Build a kernel registry populated with the standard plugin manifests and hooks.
pub fn standard_registry() -> PluginRegistry {
    let mut registry = PluginRegistry::new();
    for manifest in app_manifests() {
        registry
            .register(manifest)
            .expect("standard plugin manifests are valid");
    }
    dadl_plugin_site::register(&mut registry).expect("site plugin manifests are valid");
    dadl_plugin_docs::register(&mut registry).expect("docs plugin manifests are valid");
    dadl_plugin_wordmark::register(&mut registry).expect("wordmark plugin manifests are valid");
    registry
}

/// Ordered plugin ids resolved from `@dadl/preset-app`, including dependency order.
pub const STANDARD_APP_PLUGIN_IDS: [&str; 5] = [
    data_core::ID,
    permissions::ID,
    workflows::ID,
    views::ID,
    presets::PRESET_APP,
];

#[cfg(test)]
mod tests {
    use super::*;
    use dadl_kernel::{KERNEL_VERSION, PluginDeclaration};

    fn preset_declaration() -> PluginDeclaration {
        PluginDeclaration {
            id: presets::PRESET_APP.to_string(),
            version: None,
            config: None,
        }
    }

    #[test]
    fn standard_registry_provides_manifests_and_preset() {
        let registry = standard_registry();
        let ids: Vec<String> = registry
            .manifests()
            .into_iter()
            .map(|manifest| manifest.id.clone())
            .collect();
        assert_eq!(
            ids,
            vec![
                data_core::ID,
                dadl_plugin_docs::DOCS_PLUGIN_ID,
                dadl_plugin_site::HTML_PLUGIN_ID,
                dadl_plugin_wordmark::WORDMARK_PLUGIN_ID,
                permissions::ID,
                dadl_plugin_site::SITE_PLUGIN_ID,
                views::ID,
                workflows::ID,
                presets::PRESET_APP,
                dadl_plugin_site::PRESET_SITE_ID,
            ]
        );
        assert!(!registry.section_providers("entities").is_empty());
        assert!(
            registry
                .suggestions_for_section("permissions")
                .contains(&presets::PRESET_APP.to_string())
        );
        for manifest in registry.manifests() {
            assert_eq!(manifest.version, "0.1.0");
            assert_eq!(manifest.dadl, "^0.1");
            assert!(!manifest.description.is_empty());
        }
        assert_eq!(KERNEL_VERSION, "0.1.0");
    }

    #[test]
    fn preset_resolves_deterministically_to_standard_ids() {
        let registry = standard_registry();
        let first = registry
            .resolve_declarations(&[preset_declaration()])
            .expect("preset resolves");
        let ids = first.ids();
        assert_eq!(
            ids,
            STANDARD_APP_PLUGIN_IDS
                .iter()
                .map(|id| id.to_string())
                .collect::<Vec<_>>()
        );
        assert!(first.provides_section("entities"));
        assert!(first.provides_section("permissions"));
        assert!(first.provides_section("workflows"));
        assert!(first.provides_section("views"));
        assert!(first.lock_hash.starts_with("sha256:"));
        let second = registry
            .resolve_declarations(&[preset_declaration()])
            .expect("preset resolves again");
        assert_eq!(first.lock_hash, second.lock_hash);
        assert_eq!(first.lock_lines, second.lock_lines);
    }

    #[test]
    fn empty_kernel_rejects_standard_preset() {
        let registry = PluginRegistry::new();
        let error = registry
            .resolve_declarations(&[preset_declaration()])
            .expect_err("empty kernel rejects preset");
        assert!(error.iter().any(|diagnostic| {
            diagnostic.code == "DADL_UNKNOWN_PLUGIN" && diagnostic.path == "plugins.0"
        }));
    }
}
