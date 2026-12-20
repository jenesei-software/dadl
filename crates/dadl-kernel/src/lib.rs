//! Plugin-first DADL kernel: manifests, capability resolution, and lock metadata.

mod external;
mod lockfile;

use dadl_model::{
    ApplicationModel, Diagnostic, EntityModel, PermissionsModel, ViewsModel, WorkflowModel,
};
use dadl_parser::RawValue;
use semver::{Version, VersionReq};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

pub use external::{
    ExternalPluginPackage, load_external_plugin_dir, load_external_plugin_manifest,
    sha256_integrity,
};
pub use lockfile::{LOCKFILE_SCHEMA_VERSION, LockedPlugin, Lockfile, default_lockfile_path};

/// DADL platform/kernel release version (single source of truth from the crate version).
pub const PLATFORM_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Backward-compatible alias for the kernel version checked against manifest `dadl` ranges.
pub const KERNEL_VERSION: &str = PLATFORM_VERSION;
/// Supported external manifest schema version.
pub const MANIFEST_SCHEMA_VERSION: u32 = 1;
/// Host plugin ABI version checked against manifest `abi` ranges.
pub const HOST_ABI_VERSION: &str = "1.0.0";

fn caret_requirement(version: &str) -> String {
    let parsed = Version::parse(version).expect("platform/ABI version is valid semver");
    format!("^{}.{}", parsed.major, parsed.minor)
}

/// Semver requirement matching the current platform/kernel minor line.
pub fn platform_requirement() -> String {
    caret_requirement(PLATFORM_VERSION)
}

/// Semver requirement matching the current host plugin ABI major line.
pub fn host_abi_requirement() -> String {
    caret_requirement(HOST_ABI_VERSION)
}

fn default_manifest_version() -> u32 {
    MANIFEST_SCHEMA_VERSION
}

fn default_abi_requirement() -> String {
    host_abi_requirement()
}

/// Capability descriptor for a plugin manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginCapabilities {
    #[serde(default)]
    pub sections: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub providers: Vec<String>,
}

/// Declared external-plugin permissions. Host imports must be granted by these lists.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginPermissions {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filesystem: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub network: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub environment: Vec<String>,
}

impl PluginPermissions {
    pub fn is_empty(&self) -> bool {
        self.filesystem.is_empty() && self.network.is_empty() && self.environment.is_empty()
    }

    /// Canonical lock representation used in plugin lock lines.
    pub fn lock_value(&self) -> String {
        fn sorted(items: &[String]) -> String {
            let mut sorted: Vec<&str> = items.iter().map(String::as_str).collect();
            sorted.sort_unstable();
            sorted.dedup();
            sorted.join(",")
        }
        format!(
            "filesystem[{}];network[{}];environment[{}]",
            sorted(&self.filesystem),
            sorted(&self.network),
            sorted(&self.environment)
        )
    }
}

impl PluginCapabilities {
    pub fn sections(sections: &[&str]) -> Self {
        Self {
            sections: sections.iter().map(|section| section.to_string()).collect(),
            components: Vec::new(),
            commands: Vec::new(),
            providers: Vec::new(),
        }
    }
}

/// Plugin dependency reference with an optional semver requirement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginDependency {
    pub id: String,
    pub version: Option<String>,
}

impl PluginDependency {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            version: None,
        }
    }

    pub fn with_version(id: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            version: Some(version.into()),
        }
    }

    pub fn label(&self) -> String {
        match &self.version {
            Some(version) => format!("{}@{}", self.id, version),
            None => self.id.clone(),
        }
    }
}

impl Serialize for PluginDependency {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match &self.version {
            None => serializer.serialize_str(&self.id),
            Some(version) => {
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("id", &self.id)?;
                map.serialize_entry("version", version)?;
                map.end()
            }
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DetailedPluginDependency {
    id: String,
    #[serde(default)]
    version: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum PluginDependencyRepr {
    Id(String),
    Detailed(DetailedPluginDependency),
}

impl<'de> Deserialize<'de> for PluginDependency {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match PluginDependencyRepr::deserialize(deserializer)? {
            PluginDependencyRepr::Id(id) => Ok(Self::new(id)),
            PluginDependencyRepr::Detailed(detailed) => Ok(Self {
                id: detailed.id,
                version: detailed.version,
            }),
        }
    }
}

/// Static plugin manifest registered in the kernel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub version: String,
    pub dadl: String,
    #[serde(default = "default_manifest_version")]
    pub manifest_version: u32,
    #[serde(default = "default_abi_requirement")]
    pub abi: String,
    pub description: String,
    #[serde(flatten)]
    pub capabilities: PluginCapabilities,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub includes: Vec<PluginDependency>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<PluginDependency>,
    #[serde(default, skip_serializing_if = "PluginPermissions::is_empty")]
    pub permissions: PluginPermissions,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integrity: Option<String>,
}

impl PluginManifest {
    pub fn new(
        id: impl Into<String>,
        version: impl Into<String>,
        dadl: impl Into<String>,
        description: impl Into<String>,
        sections: &[&str],
    ) -> Self {
        Self {
            id: id.into(),
            version: version.into(),
            dadl: dadl.into(),
            manifest_version: MANIFEST_SCHEMA_VERSION,
            abi: host_abi_requirement(),
            description: description.into(),
            capabilities: PluginCapabilities::sections(sections),
            includes: Vec::new(),
            requires: Vec::new(),
            permissions: PluginPermissions::default(),
            entry: None,
            integrity: None,
        }
    }

    pub fn standard(
        id: impl Into<String>,
        description: impl Into<String>,
        sections: &[&str],
    ) -> Self {
        Self::new(
            id,
            PLATFORM_VERSION,
            platform_requirement(),
            description,
            sections,
        )
    }

    pub fn with_includes(mut self, includes: &[&str]) -> Self {
        self.includes = includes
            .iter()
            .map(|id| PluginDependency::new(*id))
            .collect();
        self
    }

    pub fn with_requires(mut self, requires: &[&str]) -> Self {
        self.requires = requires
            .iter()
            .map(|id| PluginDependency::new(*id))
            .collect();
        self
    }

    pub fn with_versioned_includes(mut self, includes: &[(&str, &str)]) -> Self {
        self.includes = includes
            .iter()
            .map(|(id, version)| PluginDependency::with_version(*id, *version))
            .collect();
        self
    }

    pub fn with_versioned_requires(mut self, requires: &[(&str, &str)]) -> Self {
        self.requires = requires
            .iter()
            .map(|(id, version)| PluginDependency::with_version(*id, *version))
            .collect();
        self
    }

    pub fn with_platform_includes(mut self, includes: &[&str]) -> Self {
        let requirement = platform_requirement();
        self.includes = includes
            .iter()
            .map(|id| PluginDependency::with_version(*id, requirement.clone()))
            .collect();
        self
    }

    pub fn with_platform_requires(mut self, requires: &[&str]) -> Self {
        let requirement = platform_requirement();
        self.requires = requires
            .iter()
            .map(|id| PluginDependency::with_version(*id, requirement.clone()))
            .collect();
        self
    }

    pub fn with_providers(mut self, providers: &[&str]) -> Self {
        self.capabilities.providers = providers.iter().map(|id| id.to_string()).collect();
        self
    }
}

/// Declared plugin entry in a model's `plugins` sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginDeclaration {
    pub id: String,
    pub version: Option<String>,
    pub config: Option<Value>,
}

/// One plugin resolved from a model declaration (including preset/dependency expansion).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResolvedPlugin {
    pub id: String,
    pub version: String,
    pub dadl: String,
    pub abi: String,
    pub manifest_version: u32,
    pub description: String,
    #[serde(flatten)]
    pub capabilities: PluginCapabilities,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub includes: Vec<PluginDependency>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<PluginDependency>,
    #[serde(default, skip_serializing_if = "PluginPermissions::is_empty")]
    pub permissions: PluginPermissions,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integrity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<Value>,
}

/// Result of resolving a model's plugin declarations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPlugins {
    pub plugins: Vec<ResolvedPlugin>,
    pub lock_hash: String,
    pub lock_lines: Vec<String>,
}

impl ResolvedPlugins {
    pub fn ids(&self) -> Vec<String> {
        self.plugins
            .iter()
            .map(|plugin| plugin.id.clone())
            .collect()
    }

    pub fn provides_section(&self, section: &str) -> bool {
        self.plugins
            .iter()
            .any(|plugin| plugin.capabilities.sections.iter().any(|s| s == section))
    }

    pub fn section_providers(&self, section: &str) -> Vec<String> {
        self.plugins
            .iter()
            .filter(|plugin| plugin.capabilities.sections.iter().any(|s| s == section))
            .map(|plugin| plugin.id.clone())
            .collect()
    }
}

/// Kernel resolution result including diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelResolution {
    pub resolved: ResolvedPlugins,
    pub diagnostics: Vec<Diagnostic>,
}

impl KernelResolution {
    pub fn valid(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

/// Asset emitted by a rendered plugin component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentAsset {
    pub path: String,
    pub content: Vec<u8>,
}

/// Output of rendering one plugin component node.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ComponentRender {
    pub html: String,
    pub head_html: String,
    pub assets: Vec<ComponentAsset>,
}

/// Normalized application-model section contributed by an enabled plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SectionContribution {
    Entities(BTreeMap<String, EntityModel>),
    Permissions(Option<PermissionsModel>),
    Workflows(BTreeMap<String, WorkflowModel>),
    Views(Option<ViewsModel>),
}

/// Plugin implementation contract. Section validation and component rendering default
/// to no-ops so manifest-only plugins can be registered with
/// [`PluginRegistry::register`].
pub trait Plugin: Send + Sync {
    fn manifest(&self) -> PluginManifest;

    fn validate_section(
        &self,
        _section: &str,
        _root: &RawValue,
        _diagnostics: &mut Vec<Diagnostic>,
    ) {
    }

    fn render_component(
        &self,
        _component: &str,
        _props: Option<&RawValue>,
    ) -> Result<Option<ComponentRender>, Diagnostic> {
        Ok(None)
    }

    /// Compile/validate a declared root section into normalized application model
    /// data. Plugins that only need diagnostics may leave this as `None`.
    fn compile_section(
        &self,
        _section: &str,
        _root: &RawValue,
        _model: &ApplicationModel,
        _diagnostics: &mut Vec<Diagnostic>,
    ) -> Option<SectionContribution> {
        None
    }

    /// Validate the fully compiled application model after all sections are applied.
    fn validate_model(&self, _model: &ApplicationModel, _diagnostics: &mut Vec<Diagnostic>) {}
}

#[derive(Clone)]
struct ManifestOnlyPlugin {
    manifest: PluginManifest,
}

impl Plugin for ManifestOnlyPlugin {
    fn manifest(&self) -> PluginManifest {
        self.manifest.clone()
    }
}

/// Registry of available plugins and manifests.
#[derive(Clone, Default)]
pub struct PluginRegistry {
    manifests: BTreeMap<String, PluginManifest>,
    plugins: BTreeMap<String, Arc<dyn Plugin>>,
}

impl fmt::Debug for PluginRegistry {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PluginRegistry")
            .field("manifests", &self.manifests.keys().collect::<Vec<_>>())
            .finish()
    }
}

impl PluginRegistry {
    /// Empty registry (no implicit or standard plugins).
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a plugin manifest without custom validation hooks.
    pub fn register(&mut self, manifest: PluginManifest) -> Result<(), String> {
        let plugin = ManifestOnlyPlugin { manifest };
        self.insert_plugin(Arc::new(plugin))
    }

    /// Register a plugin implementation including its section validation hook.
    pub fn register_plugin(&mut self, plugin: Arc<dyn Plugin>) -> Result<(), String> {
        self.insert_plugin(plugin)
    }

    fn insert_plugin(&mut self, plugin: Arc<dyn Plugin>) -> Result<(), String> {
        let manifest = plugin.manifest();
        if manifest.id.trim().is_empty() {
            return Err("plugin id must not be empty".to_string());
        }
        Version::parse(&manifest.version)
            .map_err(|error| format!("plugin `{}` has invalid version: {error}", manifest.id))?;
        let kernel_version = Version::parse(KERNEL_VERSION)
            .map_err(|error| format!("invalid kernel version: {error}"))?;
        let dadl_req = VersionReq::parse(&manifest.dadl).map_err(|error| {
            format!(
                "plugin `{}` has invalid dadl requirement: {error}",
                manifest.id
            )
        })?;
        if !dadl_req.matches(&kernel_version) {
            return Err(format!(
                "plugin `{}` requires DADL `{}` which does not match kernel {}",
                manifest.id, manifest.dadl, KERNEL_VERSION
            ));
        }
        if manifest.manifest_version != MANIFEST_SCHEMA_VERSION {
            return Err(format!(
                "plugin `{}` uses unsupported manifest_version {} (supported {})",
                manifest.id, manifest.manifest_version, MANIFEST_SCHEMA_VERSION
            ));
        }
        let abi_req = VersionReq::parse(&manifest.abi).map_err(|error| {
            format!(
                "plugin `{}` has invalid host ABI requirement: {error}",
                manifest.id
            )
        })?;
        let host_abi = Version::parse(HOST_ABI_VERSION).expect("host ABI version is valid semver");
        if !abi_req.matches(&host_abi) {
            return Err(format!(
                "plugin `{}` requires host ABI `{}` which does not match host ABI {}",
                manifest.id, manifest.abi, HOST_ABI_VERSION
            ));
        }
        for dependency in manifest.includes.iter().chain(manifest.requires.iter()) {
            if dependency.id.trim().is_empty() {
                return Err(format!(
                    "plugin `{}` dependency id must not be empty",
                    manifest.id
                ));
            }
            if let Some(requirement) = &dependency.version {
                VersionReq::parse(requirement).map_err(|error| {
                    format!(
                        "plugin `{}` dependency `{}` has invalid version requirement `{requirement}`: {error}",
                        manifest.id, dependency.id
                    )
                })?;
            }
        }
        if self.manifests.contains_key(&manifest.id) {
            return Err(format!("plugin `{}` is already registered", manifest.id));
        }
        let id = manifest.id.clone();
        self.manifests.insert(manifest.id.clone(), manifest);
        self.plugins.insert(id, plugin);
        Ok(())
    }

    /// Return the registered plugin implementation for a plugin id.
    pub fn plugin(&self, id: &str) -> Option<Arc<dyn Plugin>> {
        self.plugins.get(id).cloned()
    }

    /// Dispatch a component render to the first registered plugin handling it.
    pub fn render_component(
        &self,
        component: &str,
        props: Option<&RawValue>,
    ) -> Result<Option<ComponentRender>, Diagnostic> {
        for plugin in self.plugins.values() {
            if let Some(rendered) = plugin.render_component(component, props)? {
                return Ok(Some(rendered));
            }
        }
        Ok(None)
    }

    pub fn manifests(&self) -> Vec<&PluginManifest> {
        self.manifests.values().collect()
    }

    pub fn manifest(&self, id: &str) -> Option<&PluginManifest> {
        self.manifests.get(id)
    }

    pub fn section_providers(&self, section: &str) -> Vec<&PluginManifest> {
        self.manifests
            .values()
            .filter(|manifest| manifest.capabilities.sections.iter().any(|s| s == section))
            .collect()
    }

    pub fn suggestions_for_section(&self, section: &str) -> Vec<String> {
        let providers: Vec<&PluginManifest> = self.section_providers(section);
        let provider_ids: BTreeSet<&str> = providers
            .iter()
            .map(|manifest| manifest.id.as_str())
            .collect();
        let mut suggestions: Vec<String> = providers
            .iter()
            .map(|manifest| manifest.id.clone())
            .collect();
        for manifest in self.manifests.values() {
            if manifest
                .includes
                .iter()
                .any(|include| provider_ids.contains(include.id.as_str()))
            {
                suggestions.push(manifest.id.clone());
            }
        }
        suggestions
    }

    /// Resolve the optional `plugins` section of a document root.
    pub fn resolve_raw(&self, root: &RawValue) -> KernelResolution {
        let mut diagnostics = Vec::new();
        let declarations = parse_declarations(root, &mut diagnostics);
        let resolved = self.resolve_declarations_inner(&declarations, &mut diagnostics);
        KernelResolution {
            resolved,
            diagnostics,
        }
    }

    /// Resolve explicit plugin declarations (useful for tests/embedders).
    pub fn resolve_declarations(
        &self,
        declarations: &[PluginDeclaration],
    ) -> Result<ResolvedPlugins, Vec<Diagnostic>> {
        let mut diagnostics = Vec::new();
        let parsed: Vec<ParsedDeclaration> = declarations
            .iter()
            .enumerate()
            .map(|(index, declaration)| ParsedDeclaration {
                path: format!("plugins.{index}"),
                id: declaration.id.clone(),
                version_req: declaration
                    .version
                    .as_ref()
                    .map(|version| {
                        VersionReq::parse(version).map_err(|error| {
                            diagnostics.push(Diagnostic::error(
                                "DADL_INVALID_PLUGIN",
                                format!("plugins.{index}.version"),
                                format!("invalid plugin version requirement `{version}`: {error}"),
                            ));
                        })
                    })
                    .transpose()
                    .ok()
                    .flatten(),
                version_invalid: false,
                config: declaration.config.clone(),
            })
            .collect();
        let resolved = self.resolve_parsed(&parsed, &mut diagnostics);
        if diagnostics.is_empty() {
            Ok(resolved)
        } else {
            Err(diagnostics)
        }
    }

    fn resolve_declarations_inner(
        &self,
        declarations: &[ParsedDeclaration],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> ResolvedPlugins {
        self.resolve_parsed(declarations, diagnostics)
    }

    fn resolve_parsed(
        &self,
        declarations: &[ParsedDeclaration],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> ResolvedPlugins {
        let mut state = ResolveState::default();
        let mut seen = BTreeSet::new();
        for declaration in declarations {
            if declaration.version_invalid {
                continue;
            }
            if !seen.insert(declaration.id.clone()) {
                diagnostics.push(Diagnostic::error(
                    "DADL_INVALID_PLUGIN",
                    &declaration.path,
                    format!("duplicate plugin declaration `{}`", declaration.id),
                ));
                continue;
            }
            self.resolve_one(
                &declaration.id,
                declaration.version_req.clone(),
                declaration.config.clone(),
                &declaration.path,
                &mut state,
                diagnostics,
            );
        }
        finalize_resolution(state)
    }

    fn resolve_one(
        &self,
        id: &str,
        version_req: Option<VersionReq>,
        config: Option<Value>,
        path: &str,
        state: &mut ResolveState,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> bool {
        if let Some(existing) = state.plugins.iter().position(|plugin| plugin.id == id) {
            if let Some(req) = &version_req {
                let version = Version::parse(&state.plugins[existing].version)
                    .expect("registered manifest version is valid semver");
                if !req.matches(&version) {
                    diagnostics.push(Diagnostic::error(
                        "DADL_INVALID_PLUGIN",
                        path,
                        format!(
                            "plugin `{id}` requires version `{req}` but available version is `{}`",
                            state.plugins[existing].version
                        ),
                    ));
                    return false;
                }
            }
            if state.plugins[existing].config.is_none() {
                state.plugins[existing].config = config;
            }
            return true;
        }
        let Some(manifest) = self.manifests.get(id) else {
            let available: Vec<&str> = self.manifests.keys().map(String::as_str).collect();
            diagnostics.push(Diagnostic::error(
                "DADL_UNKNOWN_PLUGIN",
                path,
                format!(
                    "unknown plugin `{id}`; available plugins: {}",
                    available.join(", ")
                ),
            ));
            return false;
        };
        if let Some(req) = &version_req {
            let version = Version::parse(&manifest.version).expect("manifest version validated");
            if !req.matches(&version) {
                diagnostics.push(Diagnostic::error(
                    "DADL_INVALID_PLUGIN",
                    path,
                    format!(
                        "plugin `{id}` requires version `{req}` but available version is `{}`",
                        manifest.version
                    ),
                ));
                return false;
            }
        }
        if state.visiting.iter().any(|visiting| visiting == id) {
            let id_string = id.to_string();
            let cycle = state
                .visiting
                .iter()
                .chain(std::iter::once(&id_string))
                .cloned()
                .collect::<Vec<_>>()
                .join(" -> ");
            diagnostics.push(Diagnostic::error(
                "DADL_INVALID_PLUGIN",
                path,
                format!("plugin dependency cycle: {cycle}"),
            ));
            return false;
        }
        state.visiting.push(id.to_string());
        let mut deps_ok = true;
        for dependency in manifest.includes.iter().chain(manifest.requires.iter()) {
            let version_req = match &dependency.version {
                Some(raw) => match VersionReq::parse(raw) {
                    Ok(requirement) => Some(requirement),
                    Err(error) => {
                        diagnostics.push(Diagnostic::error(
                            "DADL_INVALID_PLUGIN",
                            path,
                            format!(
                                "plugin `{}` dependency `{}` has invalid version requirement `{raw}`: {error}",
                                manifest.id, dependency.id
                            ),
                        ));
                        deps_ok = false;
                        continue;
                    }
                },
                None => None,
            };
            if !self.resolve_one(&dependency.id, version_req, None, path, state, diagnostics) {
                deps_ok = false;
            }
        }
        state.visiting.pop();
        if !deps_ok {
            return false;
        }
        state.plugins.push(ResolvedPlugin {
            id: manifest.id.clone(),
            version: manifest.version.clone(),
            dadl: manifest.dadl.clone(),
            abi: manifest.abi.clone(),
            manifest_version: manifest.manifest_version,
            description: manifest.description.clone(),
            capabilities: manifest.capabilities.clone(),
            includes: manifest.includes.clone(),
            requires: manifest.requires.clone(),
            permissions: manifest.permissions.clone(),
            entry: manifest.entry.clone(),
            integrity: manifest.integrity.clone(),
            config,
        });
        true
    }
}

#[derive(Debug, Clone)]
struct ParsedDeclaration {
    path: String,
    id: String,
    version_req: Option<VersionReq>,
    version_invalid: bool,
    config: Option<Value>,
}

#[derive(Default)]
struct ResolveState {
    plugins: Vec<ResolvedPlugin>,
    visiting: Vec<String>,
}

pub(crate) fn lock_lines_from_plugins(plugins: &[LockedPlugin]) -> Vec<String> {
    plugins.iter().map(LockedPlugin::lock_line).collect()
}

pub(crate) fn lock_hash_from_lines(lock_lines: &[String]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(
        format!(
            "platform={PLATFORM_VERSION}\nabi={HOST_ABI_VERSION}\nmanifest_schema={MANIFEST_SCHEMA_VERSION}\n"
        )
        .as_bytes(),
    );
    hasher.update(lock_lines.join("\n").as_bytes());
    let digest = hasher.finalize();
    format!(
        "sha256:{}",
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    )
}

fn finalize_resolution(state: ResolveState) -> ResolvedPlugins {
    let lock_lines: Vec<String> = state
        .plugins
        .iter()
        .map(|plugin| {
            let mut line = format!(
                "{}@{}#dadl={}#abi={}#manifest_version={}",
                plugin.id, plugin.version, plugin.dadl, plugin.abi, plugin.manifest_version
            );
            if !plugin.includes.is_empty() {
                line.push_str(&format!(
                    "#includes={}",
                    plugin
                        .includes
                        .iter()
                        .map(PluginDependency::label)
                        .collect::<Vec<_>>()
                        .join(",")
                ));
            }
            if !plugin.requires.is_empty() {
                line.push_str(&format!(
                    "#requires={}",
                    plugin
                        .requires
                        .iter()
                        .map(PluginDependency::label)
                        .collect::<Vec<_>>()
                        .join(",")
                ));
            }
            if let Some(config) = &plugin.config {
                line.push_str(&format!("#config={}", canonical_json(config)));
            }
            if !plugin.permissions.is_empty() {
                line.push_str(&format!("#permissions={}", plugin.permissions.lock_value()));
            }
            if let Some(integrity) = &plugin.integrity {
                line.push_str(&format!("#integrity={integrity}"));
            }
            line
        })
        .collect();
    let lock_hash = lock_hash_from_lines(&lock_lines);
    ResolvedPlugins {
        plugins: state.plugins,
        lock_hash,
        lock_lines,
    }
}

fn parse_declarations(
    root: &RawValue,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<ParsedDeclaration> {
    let Some(raw_plugins) = root.get("plugins") else {
        return Vec::new();
    };
    let Some(items) = raw_plugins.as_sequence() else {
        diagnostics.push(Diagnostic::error(
            "DADL_INVALID_PLUGIN",
            "plugins",
            "`plugins` must be a sequence of plugin ids or mappings",
        ));
        return Vec::new();
    };
    let mut declarations = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let path = format!("plugins.{index}");
        match item {
            RawValue::String { value, .. } if !value.trim().is_empty() => {
                declarations.push(ParsedDeclaration {
                    path,
                    id: value.clone(),
                    version_req: None,
                    version_invalid: false,
                    config: None,
                });
            }
            RawValue::String { .. } => diagnostics.push(Diagnostic::error(
                "DADL_INVALID_PLUGIN",
                &path,
                "plugin id must not be empty",
            )),
            RawValue::Mapping(entries) => {
                let mut id = None;
                let mut version_req = None;
                let mut version_invalid = false;
                let mut config = None;
                for (key, value) in entries {
                    match key.as_str() {
                        "id" => match value {
                            RawValue::String { value, .. } if !value.trim().is_empty() => {
                                id = Some(value.clone())
                            }
                            _ => diagnostics.push(Diagnostic::error(
                                "DADL_INVALID_PLUGIN",
                                format!("{path}.id"),
                                "plugin `id` must be a non-empty string",
                            )),
                        },
                        "version" => match value {
                            RawValue::String { value, .. } if !value.trim().is_empty() => {
                                match VersionReq::parse(value) {
                                    Ok(parsed) => version_req = Some(parsed),
                                    Err(error) => {
                                        version_invalid = true;
                                        diagnostics.push(Diagnostic::error(
                                            "DADL_INVALID_PLUGIN",
                                            format!("{path}.version"),
                                            format!(
                                                "invalid plugin version requirement `{value}`: {error}"
                                            ),
                                        ));
                                    }
                                }
                            }
                            _ => {
                                version_invalid = true;
                                diagnostics.push(Diagnostic::error(
                                    "DADL_INVALID_PLUGIN",
                                    format!("{path}.version"),
                                    "plugin `version` must be a non-empty semver requirement string",
                                ));
                            }
                        },
                        "config" => {
                            config = Some(raw_to_json(value));
                        }
                        other => diagnostics.push(Diagnostic::error(
                            "DADL_UNKNOWN_PROPERTY",
                            format!("{path}.{other}"),
                            format!("unknown plugin property `{other}`"),
                        )),
                    }
                }
                match id {
                    Some(id) => declarations.push(ParsedDeclaration {
                        path,
                        id,
                        version_req,
                        version_invalid,
                        config,
                    }),
                    None => diagnostics.push(Diagnostic::error(
                        "DADL_INVALID_PLUGIN",
                        &path,
                        "plugin mapping requires a non-empty string `id`",
                    )),
                }
            }
            _ => diagnostics.push(Diagnostic::error(
                "DADL_INVALID_PLUGIN",
                &path,
                "plugin entry must be a plugin id string or mapping",
            )),
        }
    }
    declarations
}

fn raw_to_json(value: &RawValue) -> Value {
    match value {
        RawValue::Null => Value::Null,
        RawValue::Bool(value) => Value::Bool(*value),
        RawValue::Integer(value) => Value::Number((*value).into()),
        RawValue::Decimal(value) => {
            serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.clone()))
        }
        RawValue::String { value, .. } => Value::String(value.clone()),
        RawValue::Sequence(items) => Value::Array(items.iter().map(raw_to_json).collect()),
        RawValue::Mapping(entries) => {
            let mut map = Map::new();
            let sorted: BTreeMap<&String, &RawValue> =
                entries.iter().map(|(key, value)| (key, value)).collect();
            for (key, value) in sorted {
                map.insert(key.clone(), raw_to_json(value));
            }
            Value::Object(map)
        }
    }
}

fn canonical_json(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<&String, &Value> = map.iter().collect();
            let fields: Vec<String> = sorted
                .into_iter()
                .map(|(key, value)| {
                    format!(
                        "{}:{}",
                        serde_json::to_string(key).expect("string serialization"),
                        canonical_json(value)
                    )
                })
                .collect();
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
    use dadl_parser::{DocumentFormat, parse_document};

    fn test_registry() -> PluginRegistry {
        let mut registry = PluginRegistry::new();
        let manifests =
            [
                PluginManifest::new("test/data", "0.1.0", "^0.1", "Data", &["entities"]),
                PluginManifest::new("test/perms", "0.1.0", "^0.1", "Perms", &["permissions"])
                    .with_requires(&["test/data"]),
                PluginManifest::new(
                    "test/workflows",
                    "0.1.0",
                    "^0.1",
                    "Workflows",
                    &["workflows"],
                )
                .with_requires(&["test/data"]),
                PluginManifest::new("test/preset", "0.1.0", "^0.1", "Preset", &[])
                    .with_includes(&["test/data", "test/perms", "test/workflows"]),
            ];
        for manifest in manifests {
            registry.register(manifest).expect("valid test manifest");
        }
        registry
    }

    fn resolve_source(source: &str) -> KernelResolution {
        let root = parse_document(source, DocumentFormat::Yaml).expect("parse");
        test_registry().resolve_raw(&root)
    }

    #[test]
    fn empty_registry_has_no_implicit_plugins() {
        let registry = PluginRegistry::new();
        assert!(registry.manifests().is_empty());
        let root = parse_document(
            "version: 1\nplugins:\n  - missing/preset\n",
            DocumentFormat::Yaml,
        )
        .expect("parse");
        let resolution = registry.resolve_raw(&root);
        assert!(
            resolution
                .diagnostics
                .iter()
                .any(|d| { d.code == "DADL_UNKNOWN_PLUGIN" && d.path == "plugins.0" })
        );
    }

    #[test]
    fn registry_lists_capabilities_and_presets() {
        let registry = test_registry();
        assert!(!registry.section_providers("entities").is_empty());
        assert!(
            registry
                .suggestions_for_section("entities")
                .contains(&"test/preset".to_string())
        );
    }

    #[test]
    fn resolves_preset_dependencies_and_stable_lock() {
        let first = resolve_source("version: 1\nplugins:\n  - test/preset\n");
        assert!(first.valid(), "{:?}", first.diagnostics);
        assert_eq!(
            first.resolved.ids(),
            vec!["test/data", "test/perms", "test/workflows", "test/preset"]
        );
        let second = resolve_source("version: 1\nplugins:\n  - test/preset\n");
        assert_eq!(first.resolved.lock_hash, second.resolved.lock_hash);
        assert!(first.resolved.lock_hash.starts_with("sha256:"));
        assert!(first.resolved.provides_section("entities"));
        assert!(first.resolved.provides_section("permissions"));
    }

    #[test]
    fn resolves_mapping_entries_with_version_and_config() {
        let resolution = resolve_source(
            "version: 1\nplugins:\n  - id: test/workflows\n    version: \"^0.1\"\n    config:\n      z: 1\n      a: true\n",
        );
        assert!(resolution.valid(), "{:?}", resolution.diagnostics);
        assert_eq!(
            resolution.resolved.ids(),
            vec!["test/data", "test/workflows"]
        );
        let with_config = resolution
            .resolved
            .plugins
            .iter()
            .find(|plugin| plugin.id == "test/workflows")
            .unwrap();
        assert_eq!(
            with_config.config,
            Some(serde_json::json!({"a": true, "z": 1}))
        );
        assert!(
            resolution
                .resolved
                .lock_lines
                .iter()
                .any(|line| line.contains("#config={\"a\":true,\"z\":1}"))
        );
    }

    #[test]
    fn reports_invalid_unknown_duplicate_and_version_diagnostics() {
        let malformed =
            resolve_source("version: 1\nplugins:\n  - id: test/data\n    extra: 1\n  - 42\n");
        assert!(!malformed.valid());
        assert!(
            malformed
                .diagnostics
                .iter()
                .any(|d| { d.code == "DADL_UNKNOWN_PROPERTY" && d.path == "plugins.0.extra" })
        );
        assert!(
            malformed
                .diagnostics
                .iter()
                .any(|d| { d.code == "DADL_INVALID_PLUGIN" && d.path == "plugins.1" })
        );

        let unknown = resolve_source("version: 1\nplugins:\n  - test/missing\n");
        assert!(
            unknown
                .diagnostics
                .iter()
                .any(|d| { d.code == "DADL_UNKNOWN_PLUGIN" && d.path == "plugins.0" })
        );

        let duplicate = resolve_source("version: 1\nplugins:\n  - test/data\n  - test/data\n");
        assert!(
            duplicate
                .diagnostics
                .iter()
                .any(|d| { d.code == "DADL_INVALID_PLUGIN" && d.path == "plugins.1" })
        );

        let version =
            resolve_source("version: 1\nplugins:\n  - id: test/data\n    version: \"^9.0\"\n");
        assert!(
            version
                .diagnostics
                .iter()
                .any(|d| { d.code == "DADL_INVALID_PLUGIN" && d.path == "plugins.0" })
        );
    }

    #[test]
    fn rejects_dependency_cycles_and_invalid_registration() {
        let mut registry = PluginRegistry::new();
        registry
            .register(
                PluginManifest::new("plugin-a", "0.1.0", "^0.1", "A", &[])
                    .with_requires(&["plugin-b"]),
            )
            .unwrap();
        registry
            .register(
                PluginManifest::new("plugin-b", "0.1.0", "^0.1", "B", &[])
                    .with_requires(&["plugin-a"]),
            )
            .unwrap();
        let root =
            parse_document("version: 1\nplugins:\n  - plugin-a\n", DocumentFormat::Yaml).unwrap();
        let resolution = registry.resolve_raw(&root);
        assert!(
            resolution
                .diagnostics
                .iter()
                .any(|d| d.code == "DADL_INVALID_PLUGIN" && d.message.contains("cycle"))
        );

        assert!(
            registry
                .register(PluginManifest::new(
                    "bad-version",
                    "nope",
                    "^0.1",
                    "Bad",
                    &[],
                ))
                .is_err()
        );
        assert!(
            registry
                .register(PluginManifest::new("bad-dadl", "0.1.0", "^9.0", "Bad", &[],))
                .is_err()
        );
        let mut bad_schema = PluginManifest::new("bad-schema", "0.1.0", "^0.1", "Bad", &[]);
        bad_schema.manifest_version = MANIFEST_SCHEMA_VERSION + 1;
        assert!(registry.register(bad_schema).is_err());
        let mut bad_abi = PluginManifest::new("bad-abi", "0.1.0", "^0.1", "Bad", &[]);
        bad_abi.abi = "^2.0".to_string();
        assert!(registry.register(bad_abi).is_err());
        let mut bad_dependency = PluginManifest::new("bad-dep", "0.1.0", "^0.1", "Bad", &[])
            .with_requires(&["plugin-a"]);
        bad_dependency.requires[0].version = Some("not-semver".to_string());
        assert!(registry.register(bad_dependency).is_err());
        assert_eq!(PLATFORM_VERSION, KERNEL_VERSION);
        assert_eq!(platform_requirement(), "^0.1");
        assert_eq!(host_abi_requirement(), "^1.0");
    }

    #[test]
    fn resolves_versioned_dependency_constraints_and_rejects_conflicts() {
        let mut registry = PluginRegistry::new();
        registry
            .register(PluginManifest::new(
                "test/data",
                "0.1.0",
                "^0.1",
                "Data",
                &["entities"],
            ))
            .unwrap();
        registry
            .register(
                PluginManifest::new("test/ok-dep", "0.1.0", "^0.1", "Ok", &[])
                    .with_versioned_requires(&[("test/data", "^0.1")]),
            )
            .unwrap();
        registry
            .register(
                PluginManifest::new("test/bad-dep", "0.1.0", "^0.1", "Bad", &[])
                    .with_versioned_requires(&[("test/data", "^0.2")]),
            )
            .unwrap();
        registry
            .register(
                PluginManifest::new("test/parent", "0.1.0", "^0.1", "Parent", &[])
                    .with_versioned_includes(&[("test/ok-dep", "^0.1")]),
            )
            .unwrap();

        let ok_root = parse_document(
            "version: 1\nplugins:\n  - test/parent\n",
            DocumentFormat::Yaml,
        )
        .expect("parse");
        let ok = registry.resolve_raw(&ok_root);
        assert!(ok.valid(), "{:?}", ok.diagnostics);
        assert_eq!(
            ok.resolved.ids(),
            vec!["test/data", "test/ok-dep", "test/parent"]
        );

        let bad_root = parse_document(
            "version: 1\nplugins:\n  - test/bad-dep\n",
            DocumentFormat::Yaml,
        )
        .expect("parse");
        let bad = registry.resolve_raw(&bad_root);
        assert!(!bad.valid());
        assert!(bad.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_PLUGIN"
                && diagnostic.path == "plugins.0"
                && diagnostic.message.contains("requires version `^0.2`")
        }));
    }

    struct TestComponentPlugin;

    impl Plugin for TestComponentPlugin {
        fn manifest(&self) -> PluginManifest {
            PluginManifest::new("test/component", "0.1.0", "^0.1", "Component", &[])
        }

        fn render_component(
            &self,
            component: &str,
            props: Option<&RawValue>,
        ) -> Result<Option<ComponentRender>, Diagnostic> {
            match component {
                "badge" => Ok(Some(ComponentRender {
                    html: format!(
                        "<span class=\"badge\">{}</span>",
                        props
                            .and_then(|props| props.get("label"))
                            .and_then(RawValue::as_str)
                            .unwrap_or("")
                    ),
                    head_html: "<meta name=\"badge\" content=\"1\">".to_string(),
                    assets: vec![ComponentAsset {
                        path: "assets/badge.css".to_string(),
                        content: b".badge{}".to_vec(),
                    }],
                })),
                "explode" => Err(Diagnostic::error(
                    "DADL_TEST_COMPONENT",
                    "props",
                    "component exploded",
                )),
                _ => Ok(None),
            }
        }
    }

    #[test]
    fn dispatches_component_rendering_and_propagates_errors() {
        let mut registry = PluginRegistry::new();
        registry
            .register_plugin(Arc::new(TestComponentPlugin))
            .expect("register component plugin");
        let root = parse_document("label: Hello\n", DocumentFormat::Yaml).expect("parse props");
        let rendered = registry
            .render_component("badge", Some(&root))
            .expect("render")
            .expect("badge handled");
        assert_eq!(rendered.html, "<span class=\"badge\">Hello</span>");
        assert_eq!(rendered.head_html, "<meta name=\"badge\" content=\"1\">");
        assert_eq!(
            rendered.assets,
            vec![ComponentAsset {
                path: "assets/badge.css".to_string(),
                content: b".badge{}".to_vec(),
            }]
        );
        assert!(
            registry
                .render_component("unknown", Some(&root))
                .expect("unknown component is not an error")
                .is_none()
        );
        let error = registry
            .render_component("explode", Some(&root))
            .expect_err("renderer error propagates");
        assert_eq!(error.code, "DADL_TEST_COMPONENT");
        assert_eq!(error.path, "props");
    }
}
