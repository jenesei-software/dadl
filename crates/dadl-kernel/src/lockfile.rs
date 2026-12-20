use crate::{
    HOST_ABI_VERSION, MANIFEST_SCHEMA_VERSION, PLATFORM_VERSION, PluginDependency,
    PluginPermissions, ResolvedPlugins, lock_hash_from_lines, lock_lines_from_plugins,
};
use dadl_model::{ApplicationModel, Diagnostic};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Supported JSON lockfile schema version.
pub const LOCKFILE_SCHEMA_VERSION: u32 = 1;

/// One resolved plugin entry persisted in `dadl.lock`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LockedPlugin {
    pub id: String,
    pub version: String,
    pub source: String,
    pub dadl: String,
    pub abi: String,
    pub manifest_version: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub includes: Vec<PluginDependency>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<PluginDependency>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<Value>,
    #[serde(default, skip_serializing_if = "PluginPermissions::is_empty")]
    pub permissions: PluginPermissions,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integrity: Option<String>,
}

impl LockedPlugin {
    pub(crate) fn lock_line(&self) -> String {
        let mut line = format!(
            "{}@{}#dadl={}#abi={}#manifest_version={}",
            self.id, self.version, self.dadl, self.abi, self.manifest_version
        );
        if !self.includes.is_empty() {
            line.push_str(&format!(
                "#includes={}",
                self.includes
                    .iter()
                    .map(PluginDependency::label)
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
        if !self.requires.is_empty() {
            line.push_str(&format!(
                "#requires={}",
                self.requires
                    .iter()
                    .map(PluginDependency::label)
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
        if let Some(config) = &self.config {
            line.push_str(&format!("#config={}", canonical_json(config)));
        }
        if !self.permissions.is_empty() {
            line.push_str(&format!("#permissions={}", self.permissions.lock_value()));
        }
        if let Some(integrity) = &self.integrity {
            line.push_str(&format!("#integrity={integrity}"));
        }
        line
    }
}

/// Persisted resolution of a model's plugin graph.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lockfile {
    pub lock_version: u32,
    pub platform_version: String,
    pub host_abi_version: String,
    pub manifest_schema_version: u32,
    pub lock_hash: String,
    pub plugins: Vec<LockedPlugin>,
}

impl Lockfile {
    pub fn from_resolved(resolved: &ResolvedPlugins) -> Self {
        let plugins: Vec<LockedPlugin> = resolved
            .plugins
            .iter()
            .map(|plugin| LockedPlugin {
                id: plugin.id.clone(),
                version: plugin.version.clone(),
                source: if plugin.entry.is_some() {
                    "external".to_string()
                } else {
                    "standard".to_string()
                },
                dadl: plugin.dadl.clone(),
                abi: plugin.abi.clone(),
                manifest_version: plugin.manifest_version,
                includes: plugin.includes.clone(),
                requires: plugin.requires.clone(),
                config: plugin.config.clone(),
                permissions: plugin.permissions.clone(),
                entry: plugin.entry.clone(),
                integrity: plugin.integrity.clone(),
            })
            .collect();
        Self {
            lock_version: LOCKFILE_SCHEMA_VERSION,
            platform_version: PLATFORM_VERSION.to_string(),
            host_abi_version: HOST_ABI_VERSION.to_string(),
            manifest_schema_version: MANIFEST_SCHEMA_VERSION,
            lock_hash: resolved.lock_hash.clone(),
            plugins,
        }
    }

    pub fn render_json(&self) -> String {
        format!(
            "{}\n",
            serde_json::to_string_pretty(self).expect("lockfile is serializable")
        )
    }

    pub fn parse(source: &str, path_label: &str) -> Result<Self, Vec<Diagnostic>> {
        let lockfile: Self = serde_json::from_str(source).map_err(|error| {
            vec![Diagnostic::error(
                "DADL_INVALID_LOCKFILE",
                path_label,
                format!("invalid lockfile JSON: {error}"),
            )]
        })?;
        let diagnostics = lockfile.validate(path_label);
        if diagnostics.is_empty() {
            Ok(lockfile)
        } else {
            Err(diagnostics)
        }
    }

    pub fn load(path: &Path, path_label: &str) -> Result<Self, Vec<Diagnostic>> {
        let source = fs::read_to_string(path).map_err(|error| {
            vec![Diagnostic::error(
                "DADL_INVALID_LOCKFILE",
                path_label,
                format!("cannot read lockfile `{}`: {error}", path.display()),
            )]
        })?;
        Self::parse(&source, path_label)
    }

    pub fn validate(&self, path_label: &str) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        let mut invalid = |field: &str, message: String| {
            diagnostics.push(Diagnostic::error(
                "DADL_INVALID_LOCKFILE",
                format!("{path_label}.{field}"),
                message,
            ));
        };
        if self.lock_version != LOCKFILE_SCHEMA_VERSION {
            invalid(
                "lock_version",
                format!(
                    "unsupported lockfile version {} (supported {LOCKFILE_SCHEMA_VERSION})",
                    self.lock_version
                ),
            );
        }
        if self.platform_version != PLATFORM_VERSION {
            invalid(
                "platform_version",
                format!(
                    "lockfile platform version `{}` does not match current platform `{PLATFORM_VERSION}`",
                    self.platform_version
                ),
            );
        }
        if self.host_abi_version != HOST_ABI_VERSION {
            invalid(
                "host_abi_version",
                format!(
                    "lockfile host ABI `{}` does not match current host ABI `{HOST_ABI_VERSION}`",
                    self.host_abi_version
                ),
            );
        }
        if self.manifest_schema_version != MANIFEST_SCHEMA_VERSION {
            invalid(
                "manifest_schema_version",
                format!(
                    "lockfile manifest schema {} does not match current schema {MANIFEST_SCHEMA_VERSION}",
                    self.manifest_schema_version
                ),
            );
        }
        let mut seen = BTreeSet::new();
        for (index, plugin) in self.plugins.iter().enumerate() {
            if plugin.id.trim().is_empty() {
                invalid(
                    &format!("plugins.{index}.id"),
                    "locked plugin id must not be empty".to_string(),
                );
            } else if !seen.insert(plugin.id.clone()) {
                invalid(
                    &format!("plugins.{index}.id"),
                    format!("duplicate locked plugin id `{}`", plugin.id),
                );
            }
        }
        let expected_hash = lock_hash_from_lines(&lock_lines_from_plugins(&self.plugins));
        if self.lock_hash != expected_hash {
            invalid(
                "lock_hash",
                format!(
                    "lockfile lock_hash `{}` does not match entries hash `{expected_hash}`",
                    self.lock_hash
                ),
            );
        }
        diagnostics
    }

    pub fn verify_resolved(&self, resolved: &ResolvedPlugins, path_label: &str) -> Vec<Diagnostic> {
        let mut diagnostics = self.validate(path_label);
        if !diagnostics.is_empty() {
            return diagnostics;
        }
        let expected = Self::from_resolved(resolved);
        if self.platform_version != expected.platform_version {
            diagnostics.push(Diagnostic::error(
                "DADL_LOCKFILE_MISMATCH",
                format!("{path_label}.platform_version"),
                format!(
                    "lockfile platform version `{}` differs from resolved `{}`",
                    self.platform_version, expected.platform_version
                ),
            ));
        }
        if self.host_abi_version != expected.host_abi_version {
            diagnostics.push(Diagnostic::error(
                "DADL_LOCKFILE_MISMATCH",
                format!("{path_label}.host_abi_version"),
                format!(
                    "lockfile host ABI `{}` differs from resolved `{}`",
                    self.host_abi_version, expected.host_abi_version
                ),
            ));
        }
        if self.lock_hash != expected.lock_hash {
            diagnostics.push(Diagnostic::error(
                "DADL_LOCKFILE_MISMATCH",
                format!("{path_label}.lock_hash"),
                format!(
                    "lockfile lock_hash `{}` is stale; resolved plugins produce `{}`",
                    self.lock_hash, expected.lock_hash
                ),
            ));
        }
        if self.plugins != expected.plugins {
            if self.plugins.len() != expected.plugins.len()
                || self
                    .plugins
                    .iter()
                    .zip(&expected.plugins)
                    .any(|(left, right)| left.id != right.id)
            {
                diagnostics.push(Diagnostic::error(
                    "DADL_LOCKFILE_MISMATCH",
                    format!("{path_label}.plugins"),
                    format!(
                        "lockfile plugins [{}] differ from resolved plugins [{}]",
                        self.plugins
                            .iter()
                            .map(|plugin| plugin.id.as_str())
                            .collect::<Vec<_>>()
                            .join(", "),
                        expected
                            .plugins
                            .iter()
                            .map(|plugin| plugin.id.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                ));
            } else {
                for (index, (locked, resolved_plugin)) in
                    self.plugins.iter().zip(&expected.plugins).enumerate()
                {
                    if locked != resolved_plugin {
                        diagnostics.push(Diagnostic::error(
                            "DADL_LOCKFILE_MISMATCH",
                            format!("{path_label}.plugins.{index}"),
                            format!(
                                "locked plugin `{}` differs from resolved plugin (version/dadl/abi/manifest/deps/config/permissions/entry/integrity)",
                                locked.id
                            ),
                        ));
                    }
                }
            }
        }
        diagnostics
    }

    pub fn verify_model(&self, model: &ApplicationModel, path_label: &str) -> Vec<Diagnostic> {
        let mut diagnostics = self.validate(path_label);
        if !diagnostics.is_empty() {
            return diagnostics;
        }
        match model.plugin_lock.as_deref() {
            Some(plugin_lock) if plugin_lock == self.lock_hash => {}
            Some(plugin_lock) => diagnostics.push(Diagnostic::error(
                "DADL_LOCKFILE_MISMATCH",
                format!("{path_label}.lock_hash"),
                format!(
                    "lockfile lock_hash `{}` does not match model plugin_lock `{plugin_lock}`",
                    self.lock_hash
                ),
            )),
            None => diagnostics.push(Diagnostic::error(
                "DADL_LOCKFILE_MISMATCH",
                format!("{path_label}.plugins"),
                "model has no plugin lock but lockfile lists plugins".to_string(),
            )),
        }
        let locked_ids: Vec<&str> = self
            .plugins
            .iter()
            .map(|plugin| plugin.id.as_str())
            .collect();
        let model_ids: Vec<&str> = model.plugins.iter().map(String::as_str).collect();
        if locked_ids != model_ids {
            diagnostics.push(Diagnostic::error(
                "DADL_LOCKFILE_MISMATCH",
                format!("{path_label}.plugins"),
                format!(
                    "lockfile plugins [{}] do not match model plugins [{}]",
                    locked_ids.join(", "),
                    model_ids.join(", ")
                ),
            ));
        }
        diagnostics
    }
}

/// Default lockfile location: `dadl.lock` next to the model file.
pub fn default_lockfile_path(model_path: &Path) -> PathBuf {
    model_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("dadl.lock")
}

fn canonical_json(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut fields: Vec<String> = map
                .iter()
                .map(|(key, value)| {
                    format!(
                        "{}:{}",
                        serde_json::to_string(key).expect("string serialization"),
                        canonical_json(value)
                    )
                })
                .collect();
            fields.sort();
            format!("{{{}}}", fields.join(","))
        }
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(canonical_json).collect();
            format!("[{}]", parts.join(","))
        }
        other => serde_json::to_string(other).expect("JSON value serialization"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PluginDeclaration, PluginManifest, PluginRegistry};

    fn registry() -> PluginRegistry {
        let mut registry = PluginRegistry::new();
        registry
            .register(
                PluginManifest::standard("test/data", "Data", &["entities"])
                    .with_platform_requires(&[]),
            )
            .unwrap();
        registry
            .register(
                PluginManifest::standard("test/preset", "Preset", &[])
                    .with_platform_includes(&["test/data"]),
            )
            .unwrap();
        registry
    }

    fn resolved() -> ResolvedPlugins {
        registry()
            .resolve_declarations(&[PluginDeclaration {
                id: "test/preset".to_string(),
                version: None,
                config: Some(serde_json::json!({"b": 2, "a": 1})),
            }])
            .expect("resolve")
    }

    #[test]
    fn lockfile_builds_renders_and_validates_deterministically() {
        let resolved = resolved();
        let lock = Lockfile::from_resolved(&resolved);
        assert_eq!(lock.lock_version, LOCKFILE_SCHEMA_VERSION);
        assert_eq!(lock.platform_version, PLATFORM_VERSION);
        assert_eq!(lock.host_abi_version, HOST_ABI_VERSION);
        assert_eq!(lock.manifest_schema_version, MANIFEST_SCHEMA_VERSION);
        assert_eq!(
            lock.plugins
                .iter()
                .map(|plugin| plugin.id.as_str())
                .collect::<Vec<_>>(),
            vec!["test/data", "test/preset"]
        );
        let rendered = lock.render_json();
        let again = lock.render_json();
        assert_eq!(rendered, again);
        let parsed = Lockfile::parse(&rendered, "dadl.lock").expect("parse lock");
        assert_eq!(parsed, lock);
        assert!(lock.verify_resolved(&resolved, "dadl.lock").is_empty());
        assert_eq!(
            default_lockfile_path(Path::new("/tmp/app/dadl.yaml")),
            Path::new("/tmp/app/dadl.lock")
        );
    }

    #[test]
    fn lockfile_rejects_invalid_tampered_and_stale_entries() {
        let resolved = resolved();
        let lock = Lockfile::from_resolved(&resolved);
        assert!(
            Lockfile::parse("{", "dadl.lock")
                .expect_err("malformed json")
                .iter()
                .any(|diagnostic| diagnostic.code == "DADL_INVALID_LOCKFILE")
        );

        let mut bad_version = lock.clone();
        bad_version.lock_version = 99;
        assert!(bad_version.validate("dadl.lock").iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_LOCKFILE"
                && diagnostic.path == "dadl.lock.lock_version"
        }));

        let mut bad_platform = lock.clone();
        bad_platform.platform_version = "9.9.9".to_string();
        assert!(bad_platform.validate("dadl.lock").iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_LOCKFILE"
                && diagnostic.path == "dadl.lock.platform_version"
        }));

        let mut tampered = lock.clone();
        tampered.plugins[0].version = "9.9.9".to_string();
        assert!(tampered.validate("dadl.lock").iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_LOCKFILE" && diagnostic.path == "dadl.lock.lock_hash"
        }));

        let mut stale = lock.clone();
        stale.lock_hash = "sha256:stale".to_string();
        assert!(stale.validate("dadl.lock").iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_LOCKFILE" && diagnostic.path == "dadl.lock.lock_hash"
        }));

        let mut different_resolution = resolved.clone();
        different_resolution.plugins.reverse();
        let mismatches = lock.verify_resolved(&different_resolution, "dadl.lock");
        assert!(
            mismatches
                .iter()
                .any(|diagnostic| diagnostic.code == "DADL_LOCKFILE_MISMATCH")
        );
    }
}
