//! Plugin author scaffolding: external WASM plugin templates and WAT rebuild helper.

use dadl_kernel::{
    MANIFEST_SCHEMA_VERSION, PLATFORM_VERSION, host_abi_requirement, platform_requirement,
    sha256_integrity,
};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

const VALIDATE_OFFSET: usize = 40_960;
const RENDER_OFFSET: usize = 41_100;
const VALIDATE_RESPONSE: &str = r#"{"diagnostics":[]}"#;

/// One file emitted by plugin scaffolding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScaffoldFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// Result of recompiling a plugin's WAT source and refreshing manifest integrity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginBuildReport {
    pub wat_path: PathBuf,
    pub wasm_path: PathBuf,
    pub manifest_path: PathBuf,
    pub integrity: String,
    pub wasm_bytes: usize,
}

fn wat_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn pack(offset: usize, length: usize) -> i64 {
    (((offset as u64) << 32) | (length as u64)) as i64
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

/// Return the WAT source for the default external plugin scaffold.
pub fn plugin_scaffold_wat() -> String {
    let render_response = serde_json::json!({
        "handled": true,
        "html": "<div class=\"example-widget\">Rendered by wasm plugin</div>",
        "head_html": "<style>.example-widget{padding:1rem;border:1px solid #7cc2f5;border-radius:8px}</style>",
        "assets": []
    })
    .to_string();
    let validate_packed = pack(VALIDATE_OFFSET, VALIDATE_RESPONSE.len());
    let render_packed = pack(RENDER_OFFSET, render_response.len());
    format!(
        r#";; Example DADL external WASM plugin.
;; Export memory plus dadl_validate/dadl_render_component hooks returning JSON
;; via the packed (ptr << 32) | len i64 ABI.
(module
  (memory (export "memory") 2)
  (data (i32.const {VALIDATE_OFFSET}) "{}")
  (data (i32.const {RENDER_OFFSET}) "{}")
  (func (export "dadl_validate") (param i32 i32) (result i64)
    (i64.const {validate_packed}))
  (func (export "dadl_render_component") (param i32 i32) (result i64)
    (i64.const {render_packed}))
)
"#,
        wat_escape(VALIDATE_RESPONSE),
        wat_escape(&render_response)
    )
}

/// Generate all scaffold files for an external WASM plugin id.
pub fn plugin_scaffold_files(id: &str) -> Result<Vec<ScaffoldFile>, String> {
    let id = id.trim();
    if id.is_empty() {
        return Err("plugin id must not be empty".to_string());
    }
    if id.chars().any(|ch| ch.is_control()) {
        return Err("plugin id must not contain control characters".to_string());
    }
    let wat = plugin_scaffold_wat();
    let wasm =
        wat::parse_str(&wat).map_err(|error| format!("cannot compile scaffold WAT: {error}"))?;
    let integrity = sha256_integrity(&wasm);
    let manifest = serde_json::json!({
        "id": id,
        "version": PLATFORM_VERSION,
        "dadl": platform_requirement(),
        "manifest_version": MANIFEST_SCHEMA_VERSION,
        "abi": host_abi_requirement(),
        "description": "Example external DADL wasm plugin",
        "sections": ["example"],
        "components": ["example_widget"],
        "entry": "plugin.wasm",
        "integrity": integrity
    });
    let manifest_text = format!(
        "{}\n",
        serde_json::to_string_pretty(&manifest).expect("manifest serializable")
    );
    let quoted_id = serde_json::to_string(id).expect("id serializable");
    let model = format!(
        r#"version: 1
application:
  id: plugin-example-app
  name: Plugin Example App
plugins:
  - {quoted_id}
  - "@dadl/preset-site"
example:
  enabled: true
site:
  title: Plugin Example
  pages:
    home:
      body:
        - element: main
          children:
            - component: example_widget
  routes:
    - path: /
      page: home
"#
    );
    let readme = format!(
        r#"# DADL External WASM Plugin Scaffold

Generated plugin: `{id}`

## Files

- `manifest.json` - plugin manifest (`sections: [example]`,
  `components: [example_widget]`, `entry: plugin.wasm`, SHA-256 `integrity`).
- `plugin.wat` - WebAssembly text source implementing `dadl_validate` and
  `dadl_render_component` hooks.
- `plugin.wasm` - compiled artifact pinned by manifest integrity.
- `model.yaml` - example model that enables this plugin (`example:` section) and
  renders `example_widget` through `@dadl/preset-site`.
- `README.md` - this file.

## Try it

```bash
cargo run -p dadl-cli -- plugins --plugin-dir .
cargo run -p dadl-cli -- check model.yaml --plugin-dir .
cargo run -p dadl-cli -- plugins --model model.yaml --plugin-dir . --format json
cargo run -p dadl-cli -- build model.yaml --out dist --plugin-dir .
```

## Edit and rebuild

Modify `plugin.wat`, then recompile the artifact and refresh `manifest.json`
`integrity`:

```bash
cargo run -p dadl-cli -- plugin build .
```

The WASM host ABI, response JSON shapes, limits, and permission-gated host imports
are documented in `docs/plugin-authoring.md` in the DADL repository.
"#
    );
    Ok(vec![
        ScaffoldFile {
            path: "manifest.json".to_string(),
            bytes: manifest_text.into_bytes(),
        },
        ScaffoldFile {
            path: "plugin.wat".to_string(),
            bytes: wat.into_bytes(),
        },
        ScaffoldFile {
            path: "plugin.wasm".to_string(),
            bytes: wasm,
        },
        ScaffoldFile {
            path: "model.yaml".to_string(),
            bytes: model.into_bytes(),
        },
        ScaffoldFile {
            path: "README.md".to_string(),
            bytes: readme.into_bytes(),
        },
    ])
}

/// Write a plugin scaffold into `directory`, refusing to overwrite any target file.
pub fn write_plugin_scaffold(directory: &Path, id: &str) -> Result<Vec<String>, String> {
    if directory.exists() && !directory.is_dir() {
        return Err(format!(
            "`{}` exists and is not a directory",
            directory.display()
        ));
    }
    let files = plugin_scaffold_files(id)?;
    for file in &files {
        let target = directory.join(&file.path);
        if target.exists() {
            return Err(format!(
                "`{}` already exists; refusing to overwrite",
                target.display()
            ));
        }
    }
    fs::create_dir_all(directory)
        .map_err(|error| format!("cannot create `{}`: {error}", directory.display()))?;
    let mut written = Vec::with_capacity(files.len());
    for file in files {
        let target = directory.join(&file.path);
        fs::write(&target, &file.bytes)
            .map_err(|error| format!("cannot write `{}`: {error}", target.display()))?;
        written.push(target.display().to_string());
    }
    Ok(written)
}

/// Compile `<dir>/plugin.wat` into the manifest entry artifact and refresh integrity.
pub fn build_plugin_wat(directory: &Path) -> Result<PluginBuildReport, String> {
    let wat_path = directory.join("plugin.wat");
    let manifest_path = directory.join("manifest.json");
    let wat_source = fs::read_to_string(&wat_path)
        .map_err(|error| format!("cannot read `{}`: {error}", wat_path.display()))?;
    let wasm = wat::parse_str(&wat_source)
        .map_err(|error| format!("cannot compile `{}`: {error}", wat_path.display()))?;
    let manifest_text = fs::read_to_string(&manifest_path)
        .map_err(|error| format!("cannot read `{}`: {error}", manifest_path.display()))?;
    let mut manifest: Value = serde_json::from_str(&manifest_text)
        .map_err(|error| format!("invalid `{}`: {error}", manifest_path.display()))?;
    let Some(object) = manifest.as_object_mut() else {
        return Err(format!(
            "`{}` must contain a JSON object",
            manifest_path.display()
        ));
    };
    let entry = object
        .get("entry")
        .and_then(Value::as_str)
        .unwrap_or("plugin.wasm")
        .to_string();
    if !is_safe_relative_path(&entry) || !entry.to_ascii_lowercase().ends_with(".wasm") {
        return Err(format!(
            "manifest `entry` `{entry}` must be a safe relative `.wasm` path"
        ));
    }
    let integrity = sha256_integrity(&wasm);
    object.insert("integrity".to_string(), Value::String(integrity.clone()));
    let wasm_path = directory.join(&entry);
    if let Some(parent) = wasm_path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(format!("cannot create `{}`: {error}", parent.display()));
    }
    fs::write(&wasm_path, &wasm)
        .map_err(|error| format!("cannot write `{}`: {error}", wasm_path.display()))?;
    let updated = format!(
        "{}\n",
        serde_json::to_string_pretty(&manifest).expect("manifest serializable")
    );
    fs::write(&manifest_path, updated)
        .map_err(|error| format!("cannot write `{}`: {error}", manifest_path.display()))?;
    Ok(PluginBuildReport {
        wat_path,
        wasm_path,
        manifest_path,
        integrity,
        wasm_bytes: wasm.len(),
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
        std::env::temp_dir().join(format!(
            "dadl-plugin-scaffold-{label}-{}-{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn scaffold_files_have_matching_integrity_and_metadata() {
        let files = plugin_scaffold_files("@acme/demo").expect("scaffold");
        let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(
            paths,
            vec![
                "manifest.json",
                "plugin.wat",
                "plugin.wasm",
                "model.yaml",
                "README.md"
            ]
        );
        let wasm = files
            .iter()
            .find(|file| file.path == "plugin.wasm")
            .unwrap();
        let manifest: Value = serde_json::from_slice(
            &files
                .iter()
                .find(|file| file.path == "manifest.json")
                .unwrap()
                .bytes,
        )
        .unwrap();
        assert_eq!(manifest["id"], "@acme/demo");
        assert_eq!(manifest["version"], PLATFORM_VERSION);
        assert_eq!(manifest["dadl"], platform_requirement());
        assert_eq!(manifest["manifest_version"], MANIFEST_SCHEMA_VERSION);
        assert_eq!(manifest["abi"], host_abi_requirement());
        assert_eq!(manifest["entry"], "plugin.wasm");
        assert_eq!(manifest["integrity"], sha256_integrity(&wasm.bytes));
        assert_eq!(manifest["sections"][0], "example");
        assert_eq!(manifest["components"][0], "example_widget");
        assert!(plugin_scaffold_files("  ").is_err());
    }

    #[test]
    fn write_scaffold_refuses_overwrite_and_build_refreshes_integrity() {
        let dir = temp_dir("build");
        let written = write_plugin_scaffold(&dir, "@acme/demo").expect("write scaffold");
        assert_eq!(written.len(), 5);
        assert!(
            write_plugin_scaffold(&dir, "@acme/demo")
                .expect_err("no overwrite")
                .contains("refusing to overwrite")
        );

        let manifest_path = dir.join("manifest.json");
        let mut manifest: Value =
            serde_json::from_str(&fs::read_to_string(&manifest_path).unwrap()).unwrap();
        manifest["integrity"] = Value::String(
            "sha256:0000000000000000000000000000000000000000000000000000000000000000".to_string(),
        );
        fs::write(
            &manifest_path,
            serde_json::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();
        let report = build_plugin_wat(&dir).expect("rebuild plugin");
        assert_eq!(
            report.integrity,
            sha256_integrity(&fs::read(&report.wasm_path).unwrap())
        );
        let refreshed: Value =
            serde_json::from_str(&fs::read_to_string(&manifest_path).unwrap()).unwrap();
        assert_eq!(refreshed["integrity"], report.integrity);

        fs::remove_file(dir.join("plugin.wat")).unwrap();
        assert!(build_plugin_wat(&dir).is_err());
        let _ = fs::remove_dir_all(dir);
    }
}
