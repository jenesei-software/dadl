//! External plugin manifest loading, permission metadata, and artifact integrity checks.

use crate::{
    HOST_ABI_VERSION, KERNEL_VERSION, MANIFEST_SCHEMA_VERSION, PluginManifest, PluginPermissions,
};
use dadl_model::Diagnostic;
use semver::{Version, VersionReq};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

/// Validated external plugin package backed by a manifest and `.wasm` artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalPluginPackage {
    pub manifest: PluginManifest,
    pub manifest_path: PathBuf,
    pub wasm_path: PathBuf,
    pub wasm_bytes: Vec<u8>,
}

/// Compute the canonical `sha256:<lowercase-hex>` integrity string for bytes.
pub fn sha256_integrity(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    format!(
        "sha256:{}",
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    )
}

fn child_path(path: &str, key: &str) -> String {
    format!("{path}.{key}")
}

fn error(diagnostics: &mut Vec<Diagnostic>, path: impl Into<String>, message: impl Into<String>) {
    diagnostics.push(Diagnostic::error("DADL_INVALID_PLUGIN", path, message));
}

fn manifest_label(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("manifest.json")
        .to_string()
}

fn is_safe_relative_path(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.contains('\\') {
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

fn valid_filesystem_permission(entry: &str) -> bool {
    let Some(target) = entry
        .strip_prefix("read:")
        .or_else(|| entry.strip_prefix("write:"))
    else {
        return false;
    };
    target == "*" || is_safe_relative_path(target)
}

fn valid_network_permission(entry: &str) -> bool {
    let Some(host) = entry.strip_prefix("http:") else {
        return false;
    };
    host == "*"
        || (!host.is_empty()
            && host
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | ':' | '_')))
}

fn valid_environment_permission(entry: &str) -> bool {
    if entry == "*" {
        return true;
    }
    let mut chars = entry.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

fn parse_permission_list(
    value: Option<&Value>,
    category: &str,
    base: &str,
    diagnostics: &mut Vec<Diagnostic>,
    valid: fn(&str) -> bool,
    invalid_message: &str,
) -> Vec<String> {
    let path = child_path(base, category);
    let Some(value) = value else {
        return Vec::new();
    };
    let Some(items) = value.as_array() else {
        error(diagnostics, &path, format!("`{category}` must be an array"));
        return Vec::new();
    };
    let mut output = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let item_path = format!("{path}.{index}");
        match item.as_str() {
            Some(entry) if valid(entry) => output.push(entry.to_string()),
            Some(entry) => error(
                diagnostics,
                &item_path,
                format!("invalid {category} permission `{entry}`: {invalid_message}"),
            ),
            None => error(diagnostics, &item_path, "permission entry must be a string"),
        }
    }
    output
}

fn parse_permissions(
    value: Option<&Value>,
    base: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> PluginPermissions {
    let Some(value) = value else {
        return PluginPermissions::default();
    };
    let path = child_path(base, "permissions");
    let Some(entries) = value.as_object() else {
        error(diagnostics, &path, "`permissions` must be a JSON object");
        return PluginPermissions::default();
    };
    for key in entries.keys() {
        if !matches!(key.as_str(), "filesystem" | "network" | "environment") {
            error(
                diagnostics,
                child_path(&path, key),
                format!("unknown permission category `{key}`"),
            );
        }
    }
    let filesystem = parse_permission_list(
        entries.get("filesystem"),
        "filesystem",
        &path,
        diagnostics,
        valid_filesystem_permission,
        "expected `read:<relative-path|*>` or `write:<relative-path|*>`",
    );
    let network = parse_permission_list(
        entries.get("network"),
        "network",
        &path,
        diagnostics,
        valid_network_permission,
        "expected `http:<host|*>`",
    );
    let environment = parse_permission_list(
        entries.get("environment"),
        "environment",
        &path,
        diagnostics,
        valid_environment_permission,
        "expected an environment variable name or `*`",
    );
    PluginPermissions {
        filesystem,
        network,
        environment,
    }
}

fn validate_identity(manifest: &PluginManifest, base: &str, diagnostics: &mut Vec<Diagnostic>) {
    if manifest.id.trim().is_empty() {
        error(
            diagnostics,
            child_path(base, "id"),
            "external plugin `id` must not be empty",
        );
    }
    if let Err(parse_error) = Version::parse(&manifest.version) {
        error(
            diagnostics,
            child_path(base, "version"),
            format!("external plugin `version` is not valid semver: {parse_error}"),
        );
    }
    if manifest.manifest_version != MANIFEST_SCHEMA_VERSION {
        error(
            diagnostics,
            child_path(base, "manifest_version"),
            format!(
                "external plugin `manifest_version` {} is unsupported (supported {MANIFEST_SCHEMA_VERSION})",
                manifest.manifest_version
            ),
        );
    }
    match VersionReq::parse(&manifest.abi) {
        Err(parse_error) => error(
            diagnostics,
            child_path(base, "abi"),
            format!("external plugin `abi` requirement is invalid: {parse_error}"),
        ),
        Ok(requirement) => {
            let host_abi =
                Version::parse(HOST_ABI_VERSION).expect("host ABI version is valid semver");
            if !requirement.matches(&host_abi) {
                error(
                    diagnostics,
                    child_path(base, "abi"),
                    format!(
                        "external plugin requires host ABI `{}` which does not match host ABI {}",
                        manifest.abi, HOST_ABI_VERSION
                    ),
                );
            }
        }
    }
    match VersionReq::parse(&manifest.dadl) {
        Err(parse_error) => error(
            diagnostics,
            child_path(base, "dadl"),
            format!("external plugin `dadl` requirement is invalid: {parse_error}"),
        ),
        Ok(requirement) => {
            let kernel = Version::parse(KERNEL_VERSION).expect("kernel version is valid semver");
            if !requirement.matches(&kernel) {
                error(
                    diagnostics,
                    child_path(base, "dadl"),
                    format!(
                        "external plugin requires DADL `{}` which does not match kernel {}",
                        manifest.dadl, KERNEL_VERSION
                    ),
                );
            }
        }
    }
    for (category, dependencies) in [
        ("includes", &manifest.includes),
        ("requires", &manifest.requires),
    ] {
        for (index, dependency) in dependencies.iter().enumerate() {
            let path = format!("{base}.{category}.{index}");
            if dependency.id.trim().is_empty() {
                error(
                    diagnostics,
                    child_path(&path, "id"),
                    "external plugin dependency `id` must not be empty",
                );
            }
            if let Some(requirement) = &dependency.version
                && let Err(parse_error) = VersionReq::parse(requirement)
            {
                error(
                    diagnostics,
                    child_path(&path, "version"),
                    format!(
                        "external plugin dependency `{}` has invalid version requirement `{requirement}`: {parse_error}",
                        dependency.id
                    ),
                );
            }
        }
    }
}

fn valid_integrity(value: &str) -> bool {
    let Some(hex) = value.strip_prefix("sha256:") else {
        return false;
    };
    hex.len() == 64
        && hex
            .chars()
            .all(|ch| ch.is_ascii_digit() || matches!(ch, 'a'..='f'))
}

/// Load and validate one external plugin manifest and its referenced `.wasm` artifact.
pub fn load_external_plugin_manifest(
    path: &Path,
) -> Result<ExternalPluginPackage, Vec<Diagnostic>> {
    let base = format!("external.{}", manifest_label(path));
    let mut diagnostics = Vec::new();
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(io_error) => {
            error(
                &mut diagnostics,
                &base,
                format!(
                    "cannot read external plugin manifest `{}`: {io_error}",
                    path.display()
                ),
            );
            return Err(diagnostics);
        }
    };
    let value: Value = match serde_json::from_str(&source) {
        Ok(value) => value,
        Err(parse_error) => {
            error(
                &mut diagnostics,
                &base,
                format!("invalid external plugin manifest JSON: {parse_error}"),
            );
            return Err(diagnostics);
        }
    };
    let Some(object) = value.as_object() else {
        error(
            &mut diagnostics,
            &base,
            "external plugin manifest must be a JSON object",
        );
        return Err(diagnostics);
    };
    const ALLOWED_KEYS: &[&str] = &[
        "id",
        "version",
        "dadl",
        "manifest_version",
        "abi",
        "description",
        "sections",
        "components",
        "commands",
        "includes",
        "requires",
        "permissions",
        "entry",
        "integrity",
    ];
    for key in object.keys() {
        if !ALLOWED_KEYS.contains(&key.as_str()) {
            error(
                &mut diagnostics,
                child_path(&base, key),
                format!("unknown external manifest property `{key}`"),
            );
        }
    }
    for (field, message) in [
        (
            "manifest_version",
            "external plugin manifest requires `manifest_version`",
        ),
        ("abi", "external plugin manifest requires `abi`"),
    ] {
        if object.get(field).is_none() {
            error(&mut diagnostics, child_path(&base, field), message);
        }
    }
    let permissions = parse_permissions(object.get("permissions"), &base, &mut diagnostics);
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    let mut manifest: PluginManifest = match serde_json::from_value(value) {
        Ok(manifest) => manifest,
        Err(deserialize_error) => {
            error(
                &mut diagnostics,
                &base,
                format!("invalid external plugin manifest: {deserialize_error}"),
            );
            return Err(diagnostics);
        }
    };
    manifest.permissions = permissions;
    validate_identity(&manifest, &base, &mut diagnostics);

    let entry = match manifest.entry.clone() {
        Some(entry) if !entry.trim().is_empty() => entry,
        Some(_) => {
            error(
                &mut diagnostics,
                child_path(&base, "entry"),
                "external plugin `entry` must not be empty",
            );
            String::new()
        }
        None => {
            error(
                &mut diagnostics,
                child_path(&base, "entry"),
                "external plugin manifest requires `entry`",
            );
            String::new()
        }
    };
    if !entry.is_empty()
        && (!entry.to_ascii_lowercase().ends_with(".wasm") || !is_safe_relative_path(&entry))
    {
        error(
            &mut diagnostics,
            child_path(&base, "entry"),
            format!("external plugin `entry` `{entry}` must be a safe relative `.wasm` path"),
        );
    }
    let expected_integrity = match manifest.integrity.clone() {
        Some(integrity) if valid_integrity(&integrity) => Some(integrity),
        Some(integrity) => {
            error(
                &mut diagnostics,
                child_path(&base, "integrity"),
                format!(
                    "external plugin `integrity` `{integrity}` must be `sha256:<64 lowercase hex>`"
                ),
            );
            None
        }
        None => {
            error(
                &mut diagnostics,
                child_path(&base, "integrity"),
                "external plugin manifest requires `integrity`",
            );
            None
        }
    };
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    let manifest_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let wasm_path = manifest_dir.join(&entry);
    let wasm_bytes = match fs::read(&wasm_path) {
        Ok(bytes) => bytes,
        Err(io_error) => {
            error(
                &mut diagnostics,
                child_path(&base, "entry"),
                format!(
                    "cannot read external plugin artifact `{}`: {io_error}",
                    wasm_path.display()
                ),
            );
            return Err(diagnostics);
        }
    };
    let actual_integrity = sha256_integrity(&wasm_bytes);
    let expected_integrity = expected_integrity.expect("validated integrity");
    if actual_integrity != expected_integrity {
        error(
            &mut diagnostics,
            child_path(&base, "integrity"),
            format!(
                "external plugin artifact integrity mismatch: expected `{expected_integrity}`, got `{actual_integrity}`"
            ),
        );
        return Err(diagnostics);
    }
    manifest.entry = Some(entry);
    manifest.integrity = Some(actual_integrity);
    Ok(ExternalPluginPackage {
        manifest,
        manifest_path: path.to_path_buf(),
        wasm_path,
        wasm_bytes,
    })
}

/// Load all external plugin manifests (`*.json`) from a directory in deterministic order.
pub fn load_external_plugin_dir(dir: &Path) -> Result<Vec<ExternalPluginPackage>, Vec<Diagnostic>> {
    if !dir.is_dir() {
        return Err(vec![Diagnostic::error(
            "DADL_INVALID_PLUGIN",
            "external.plugin_dir",
            format!(
                "external plugin directory `{}` does not exist or is not a directory",
                dir.display()
            ),
        )]);
    }
    let read_dir = fs::read_dir(dir).map_err(|io_error| {
        vec![Diagnostic::error(
            "DADL_IO_ERROR",
            "external.plugin_dir",
            format!(
                "cannot read external plugin directory `{}`: {io_error}",
                dir.display()
            ),
        )]
    })?;
    let mut manifest_paths: Vec<PathBuf> = Vec::new();
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.is_file()
            && path
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
        {
            manifest_paths.push(path);
        }
    }
    manifest_paths.sort();
    let mut packages = Vec::new();
    let mut diagnostics = Vec::new();
    for manifest_path in manifest_paths {
        match load_external_plugin_manifest(&manifest_path) {
            Ok(package) => packages.push(package),
            Err(errors) => diagnostics.extend(errors),
        }
    }
    if diagnostics.is_empty() {
        Ok(packages)
    } else {
        Err(diagnostics)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PluginDeclaration;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "dadl-external-{label}-{}-{nanos}",
            std::process::id()
        ))
    }

    fn write_package(dir: &Path, wasm: &[u8], mutate: impl FnOnce(&mut Value)) -> PathBuf {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("plugin.wasm"), wasm).unwrap();
        let mut manifest = serde_json::json!({
            "id": "@acme/plugin-extra",
            "version": "0.1.0",
            "dadl": "^0.1",
          "manifest_version": 1,
          "abi": "^1.0",
            "description": "External test plugin",
            "sections": ["extra"],
            "components": ["extra_widget"],
            "permissions": {
                "filesystem": ["read:data/config.txt", "write:out/file.txt"],
                "network": ["http:api.example.com:443"],
                "environment": ["DADL_TEST_TOKEN"]
            },
            "entry": "plugin.wasm",
            "integrity": sha256_integrity(wasm)
        });
        mutate(&mut manifest);
        fs::write(
            dir.join("plugin.json"),
            serde_json::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();
        dir.join("plugin.json")
    }

    #[test]
    fn loads_external_manifest_and_checks_integrity() {
        let dir = temp_dir("valid");
        let wasm = b"\0asm\x01\0\0\0";
        let manifest_path = write_package(&dir, wasm, |_| {});
        let package = load_external_plugin_manifest(&manifest_path).expect("load package");
        assert_eq!(package.manifest.id, "@acme/plugin-extra");
        assert_eq!(package.manifest.capabilities.sections, vec!["extra"]);
        assert_eq!(
            package.manifest.capabilities.components,
            vec!["extra_widget"]
        );
        assert_eq!(package.manifest.integrity, Some(sha256_integrity(wasm)));
        assert_eq!(
            package.manifest.permissions.environment,
            vec!["DADL_TEST_TOKEN"]
        );
        assert_eq!(package.wasm_bytes, wasm);

        let mut registry = crate::PluginRegistry::new();
        registry
            .register(package.manifest.clone())
            .expect("register external manifest");
        let resolved = registry
            .resolve_declarations(&[PluginDeclaration {
                id: "@acme/plugin-extra".to_string(),
                version: None,
                config: None,
            }])
            .expect("resolve external plugin");
        assert_eq!(resolved.ids(), vec!["@acme/plugin-extra"]);
        let line = &resolved.lock_lines[0];
        assert!(line.contains("#permissions=filesystem[read:data/config.txt,write:out/file.txt];network[http:api.example.com:443];environment[DADL_TEST_TOKEN]"));
        assert!(line.contains(&format!("#integrity={}", sha256_integrity(wasm))));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn rejects_tampered_artifact_and_invalid_manifest_fields() {
        let dir = temp_dir("tamper");
        let wasm = b"\0asm\x01\0\0\0";
        let manifest_path = write_package(&dir, wasm, |manifest| {
            manifest["integrity"] = Value::String(
                "sha256:0000000000000000000000000000000000000000000000000000000000000000"
                    .to_string(),
            );
        });
        let errors = load_external_plugin_manifest(&manifest_path).expect_err("digest mismatch");
        assert!(errors.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_PLUGIN"
                && diagnostic.path == "external.plugin.json.integrity"
                && diagnostic.message.contains("integrity mismatch")
        }));
        let _ = fs::remove_dir_all(dir);

        let dir = temp_dir("invalid");
        let bad_permissions = write_package(&dir, wasm, |manifest| {
            manifest["permissions"]["filesystem"] = serde_json::json!(["read:../escape"]);
            manifest["permissions"]["environment"] = serde_json::json!(["1BAD"]);
            manifest["unknown"] = serde_json::json!(true);
            manifest["entry"] = serde_json::json!("../escape.wasm");
        });
        let errors = load_external_plugin_manifest(&bad_permissions).expect_err("invalid fields");
        for path in [
            "external.plugin.json.unknown",
            "external.plugin.json.permissions.filesystem.0",
            "external.plugin.json.permissions.environment.0",
        ] {
            assert!(
                errors
                    .iter()
                    .any(|diagnostic| diagnostic.code == "DADL_INVALID_PLUGIN"
                        && diagnostic.path == path),
                "missing diagnostic at {path}: {errors:?}"
            );
        }
        let _ = fs::remove_dir_all(dir);

        let dir = temp_dir("unsafe-entry");
        let unsafe_entry = write_package(&dir, wasm, |manifest| {
            manifest["entry"] = serde_json::json!("../escape.wasm");
        });
        let errors = load_external_plugin_manifest(&unsafe_entry).expect_err("unsafe entry");
        assert!(errors.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_PLUGIN"
                && diagnostic.path == "external.plugin.json.entry"
        }));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn rejects_missing_or_invalid_contract_and_dependency_fields() {
        let wasm = b"\0asm\x01\0\0\0";
        let dir = temp_dir("contract-missing");
        let path = write_package(&dir, wasm, |manifest| {
            manifest.as_object_mut().unwrap().remove("manifest_version");
            manifest.as_object_mut().unwrap().remove("abi");
        });
        let errors = load_external_plugin_manifest(&path).expect_err("missing contract fields");
        for expected_path in [
            "external.plugin.json.manifest_version",
            "external.plugin.json.abi",
        ] {
            assert!(
                errors.iter().any(|diagnostic| {
                    diagnostic.code == "DADL_INVALID_PLUGIN" && diagnostic.path == expected_path
                }),
                "missing diagnostic at {expected_path}: {errors:?}"
            );
        }
        let _ = fs::remove_dir_all(dir);

        let dir = temp_dir("contract-invalid");
        let path = write_package(&dir, wasm, |manifest| {
            manifest["manifest_version"] = serde_json::json!(2);
            manifest["abi"] = serde_json::json!("^2.0");
            manifest["requires"] = serde_json::json!([
                {"id": "@acme/other", "version": "nope"}
            ]);
        });
        let errors = load_external_plugin_manifest(&path).expect_err("invalid contract fields");
        for expected_path in [
            "external.plugin.json.manifest_version",
            "external.plugin.json.abi",
            "external.plugin.json.requires.0.version",
        ] {
            assert!(
                errors.iter().any(|diagnostic| {
                    diagnostic.code == "DADL_INVALID_PLUGIN" && diagnostic.path == expected_path
                }),
                "missing diagnostic at {expected_path}: {errors:?}"
            );
        }
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn loads_directory_in_sorted_order_and_reports_missing_dir() {
        let root = temp_dir("dir");
        fs::create_dir_all(&root).unwrap();
        let wasm = b"\0asm\x01\0\0\0";
        write_package(&root.join("a"), wasm, |manifest| {
            manifest["id"] = serde_json::json!("@acme/a");
        });
        write_package(&root.join("b"), wasm, |manifest| {
            manifest["id"] = serde_json::json!("@acme/b");
        });
        // Manifest scans only the top-level directory; create flattened manifests for both.
        let a_dir = root.join("a");
        let b_dir = root.join("b");
        let mut a_manifest: Value =
            serde_json::from_str(&fs::read_to_string(a_dir.join("plugin.json")).unwrap()).unwrap();
        a_manifest["entry"] = serde_json::json!("a.wasm");
        fs::rename(a_dir.join("plugin.wasm"), root.join("a.wasm")).unwrap();
        fs::write(
            root.join("a.json"),
            serde_json::to_string_pretty(&a_manifest).unwrap(),
        )
        .unwrap();
        let mut b_manifest: Value =
            serde_json::from_str(&fs::read_to_string(b_dir.join("plugin.json")).unwrap()).unwrap();
        b_manifest["entry"] = serde_json::json!("b.wasm");
        fs::rename(b_dir.join("plugin.wasm"), root.join("b.wasm")).unwrap();
        fs::write(
            root.join("b.json"),
            serde_json::to_string_pretty(&b_manifest).unwrap(),
        )
        .unwrap();
        let packages = load_external_plugin_dir(&root).expect("load dir");
        let ids: Vec<String> = packages
            .into_iter()
            .map(|package| package.manifest.id)
            .collect();
        assert_eq!(ids, vec!["@acme/a", "@acme/b"]);

        let missing = temp_dir("missing-dir");
        let errors = load_external_plugin_dir(&missing).expect_err("missing dir");
        assert!(errors.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_PLUGIN" && diagnostic.path == "external.plugin_dir"
        }));
        let _ = fs::remove_dir_all(root);
    }
}
