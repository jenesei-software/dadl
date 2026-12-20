//! Standard in-repo DADL plugins and `@dadl/preset-app`.
//!
//! The bare `dadl-kernel` crate ships no standard plugins; applications and tools opt
//! into this package explicitly to enable the standard application capabilities.

use dadl_kernel::{Plugin, PluginManifest, PluginRegistry, SectionContribution};
use std::sync::Arc;

mod sections;
use sections::SectionAnalysis;

/// Standard entity, field, computed expression, and dependency model plugin.
pub mod data_core {
    use super::*;
    use dadl_analyzer_support::AnalysisContext;
    use dadl_model::{ApplicationModel, Diagnostic};
    use dadl_parser::RawValue;
    use std::collections::BTreeSet;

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

    pub struct DataCorePlugin;

    impl Plugin for DataCorePlugin {
        fn manifest(&self) -> PluginManifest {
            manifest()
        }

        fn compile_section(
            &self,
            section: &str,
            root: &RawValue,
            _model: &ApplicationModel,
            diagnostics: &mut Vec<Diagnostic>,
        ) -> Option<SectionContribution> {
            if section != "entities" {
                return None;
            }
            let mut declared_entities = BTreeSet::new();
            if let Some(entities) = root.get("entities")
                && let Some(entries) = entities.as_mapping()
            {
                for (name, _) in entries {
                    declared_entities.insert(name.clone());
                }
            }
            let mut context = AnalysisContext::new();
            let entities = context.validate_entities(root.get("entities"), &declared_entities);
            diagnostics.extend(context.into_diagnostics());
            Some(SectionContribution::Entities(entities))
        }

        fn validate_model(&self, model: &ApplicationModel, diagnostics: &mut Vec<Diagnostic>) {
            let mut context = AnalysisContext::new();
            context.validate_computed_fields(model);
            diagnostics.extend(context.into_diagnostics());
        }
    }
}

/// Standard role/record/field permission policy plugin.
pub mod permissions {
    use super::*;
    use dadl_analyzer_support::AnalysisContext;
    use dadl_model::{ApplicationModel, Diagnostic};
    use dadl_parser::RawValue;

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

    pub struct PermissionsPlugin;

    impl Plugin for PermissionsPlugin {
        fn manifest(&self) -> PluginManifest {
            manifest()
        }

        fn compile_section(
            &self,
            section: &str,
            root: &RawValue,
            model: &ApplicationModel,
            diagnostics: &mut Vec<Diagnostic>,
        ) -> Option<SectionContribution> {
            if section != "permissions" {
                return None;
            }
            let mut context = AnalysisContext::new();
            let permissions =
                context.validate_permissions(root.get("permissions"), &model.entities);
            diagnostics.extend(context.into_diagnostics());
            Some(SectionContribution::Permissions(permissions))
        }
    }
}

/// Standard state-machine workflow, guard, and audit plugin.
pub mod workflows {
    use super::*;
    use dadl_analyzer_support::AnalysisContext;
    use dadl_model::{ApplicationModel, Diagnostic};
    use dadl_parser::RawValue;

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

    pub struct WorkflowsPlugin;

    impl Plugin for WorkflowsPlugin {
        fn manifest(&self) -> PluginManifest {
            manifest()
        }

        fn compile_section(
            &self,
            section: &str,
            root: &RawValue,
            model: &ApplicationModel,
            diagnostics: &mut Vec<Diagnostic>,
        ) -> Option<SectionContribution> {
            if section != "workflows" {
                return None;
            }
            let mut context = AnalysisContext::new();
            let workflows = context.validate_workflows(
                root.get("workflows"),
                &model.entities,
                model.permissions.is_some(),
            );
            diagnostics.extend(context.into_diagnostics());
            Some(SectionContribution::Workflows(workflows))
        }
    }
}

/// Standard declarative views plugin.
pub mod views {
    use super::*;
    use dadl_analyzer_support::AnalysisContext;
    use dadl_model::{ApplicationModel, Diagnostic};
    use dadl_parser::RawValue;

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

    pub struct ViewsPlugin;

    impl Plugin for ViewsPlugin {
        fn manifest(&self) -> PluginManifest {
            manifest()
        }

        fn compile_section(
            &self,
            section: &str,
            root: &RawValue,
            model: &ApplicationModel,
            diagnostics: &mut Vec<Diagnostic>,
        ) -> Option<SectionContribution> {
            if section != "views" {
                return None;
            }
            let mut context = AnalysisContext::new();
            let views = context.validate_views(root.get("views"), &model.entities);
            diagnostics.extend(context.into_diagnostics());
            Some(SectionContribution::Views(views))
        }
    }
}

/// Standard in-memory storage adapter plugin.
pub mod storage_memory {
    use dadl_kernel::PluginManifest;

    pub const ID: &str = "@dadl/plugin-storage-memory";

    pub fn manifest() -> PluginManifest {
        PluginManifest::new(
            ID,
            "0.1.0",
            "^0.1",
            "In-memory transactional storage adapter",
            &[],
        )
        .with_providers(&["storage:memory"])
    }
}

/// Standard PostgreSQL storage adapter plugin (deployment adapter supplied by host).
pub mod storage_postgres {
    use dadl_kernel::PluginManifest;

    pub const ID: &str = "@dadl/plugin-storage-postgres";

    pub fn manifest() -> PluginManifest {
        PluginManifest::new(
            ID,
            "0.1.0",
            "^0.1",
            "PostgreSQL transactional storage adapter",
            &[],
        )
        .with_providers(&["storage:postgres"])
        .with_requires(&["@dadl/plugin-data-core"])
    }
}

/// Standard HTTP runtime API plugin.
pub mod runtime_http {
    use dadl_kernel::PluginManifest;

    pub const ID: &str = "@dadl/plugin-runtime-http";

    pub fn manifest() -> PluginManifest {
        PluginManifest::new(
            ID,
            "0.1.0",
            "^0.1",
            "HTTP runtime API, CRUD/query, security, and workflows",
            &[],
        )
        .with_providers(&["runtime:http"])
        .with_requires(&["@dadl/plugin-data-core"])
    }
}

/// Standard generic React web runtime plugin.
pub mod web_runtime {
    use dadl_kernel::PluginManifest;

    pub const ID: &str = "@dadl/plugin-web-runtime";

    pub fn manifest() -> PluginManifest {
        PluginManifest::new(
            ID,
            "0.1.0",
            "^0.1",
            "Model-driven React web runtime (tables, forms, cards, history)",
            &[],
        )
        .with_providers(&["web-runtime:spa"])
        .with_requires(&["@dadl/plugin-views"])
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
            "Standard application preset: model, permissions, workflows, views, storage, runtime, web runtime",
            &[],
        )
        .with_includes(&[
            "@dadl/plugin-data-core",
            "@dadl/plugin-permissions",
            "@dadl/plugin-workflows",
            "@dadl/plugin-views",
            "@dadl/plugin-storage-memory",
            "@dadl/plugin-storage-postgres",
            "@dadl/plugin-runtime-http",
            "@dadl/plugin-web-runtime",
        ])
    }
}

fn app_manifests() -> Vec<PluginManifest> {
    vec![
        data_core::manifest(),
        permissions::manifest(),
        workflows::manifest(),
        views::manifest(),
        storage_memory::manifest(),
        storage_postgres::manifest(),
        runtime_http::manifest(),
        web_runtime::manifest(),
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
    registry
        .register_plugin(Arc::new(data_core::DataCorePlugin))
        .expect("standard plugin manifests are valid");
    registry
        .register_plugin(Arc::new(permissions::PermissionsPlugin))
        .expect("standard plugin manifests are valid");
    registry
        .register_plugin(Arc::new(workflows::WorkflowsPlugin))
        .expect("standard plugin manifests are valid");
    registry
        .register_plugin(Arc::new(views::ViewsPlugin))
        .expect("standard plugin manifests are valid");
    for manifest in [
        storage_memory::manifest(),
        storage_postgres::manifest(),
        runtime_http::manifest(),
        web_runtime::manifest(),
        presets::preset_app(),
    ] {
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
pub const STANDARD_APP_PLUGIN_IDS: [&str; 9] = [
    data_core::ID,
    permissions::ID,
    workflows::ID,
    views::ID,
    storage_memory::ID,
    storage_postgres::ID,
    runtime_http::ID,
    web_runtime::ID,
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
                runtime_http::ID,
                dadl_plugin_site::SITE_PLUGIN_ID,
                storage_memory::ID,
                storage_postgres::ID,
                views::ID,
                web_runtime::ID,
                workflows::ID,
                presets::PRESET_APP,
                dadl_plugin_site::PRESET_SITE_ID,
            ]
        );
        assert_eq!(
            registry
                .manifest(storage_memory::ID)
                .unwrap()
                .capabilities
                .providers,
            vec!["storage:memory"]
        );
        assert_eq!(
            registry
                .manifest(storage_postgres::ID)
                .unwrap()
                .capabilities
                .providers,
            vec!["storage:postgres"]
        );
        assert_eq!(
            registry
                .manifest(runtime_http::ID)
                .unwrap()
                .capabilities
                .providers,
            vec!["runtime:http"]
        );
        assert_eq!(
            registry
                .manifest(web_runtime::ID)
                .unwrap()
                .capabilities
                .providers,
            vec!["web-runtime:spa"]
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
