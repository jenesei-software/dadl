//! Sandboxed WASM plugin host for external DADL plugin packages.

use dadl_kernel::{
    ComponentAsset, ComponentRender, ExternalPluginPackage, Plugin, PluginManifest,
    PluginPermissions,
};
use dadl_model::Diagnostic;
use dadl_parser::RawValue;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use wasmi::{Caller, Config, Engine, Linker, Module, Store, StoreLimitsBuilder, TypedFunc};

const INPUT_OFFSET: usize = 1024;
const MAX_INPUT_BYTES: usize = 8 * 1024;
const HOST_OUTPUT_OFFSET: usize = 16 * 1024;
const MAX_HOST_RETURN_BYTES: usize = 16 * 1024;
const MAX_RESPONSE_BYTES: usize = 256 * 1024;
const MAX_MEMORY_BYTES: usize = 1024 * 1024;
const FUEL_LIMIT: u64 = 1_000_000;

/// External plugin implemented by a sandboxed WebAssembly module.
#[derive(Debug, Clone)]
pub struct WasmPlugin {
    manifest: PluginManifest,
    wasm_bytes: Vec<u8>,
    manifest_dir: PathBuf,
    permissions: PluginPermissions,
}

struct HostState {
    permissions: PluginPermissions,
    manifest_dir: PathBuf,
    limits: wasmi::StoreLimits,
}

impl WasmPlugin {
    /// Compile/validate an external package and construct its plugin instance.
    pub fn new(package: ExternalPluginPackage) -> Result<Self, Vec<Diagnostic>> {
        let manifest_label = package
            .manifest_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("manifest.json");
        let engine = Engine::default();
        if let Err(error) = Module::new(&engine, &mut &package.wasm_bytes[..]) {
            return Err(vec![Diagnostic::error(
                "DADL_INVALID_PLUGIN",
                format!("external.{manifest_label}.entry"),
                format!("invalid external wasm plugin module: {error}"),
            )]);
        }
        let manifest_dir = package
            .manifest_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        let permissions = package.manifest.permissions.clone();
        Ok(Self {
            manifest: package.manifest,
            wasm_bytes: package.wasm_bytes,
            manifest_dir,
            permissions,
        })
    }

    fn invoke(&self, export: &str, input: &Value) -> Result<Value, String> {
        let input_bytes = serde_json::to_vec(input)
            .map_err(|error| format!("input serialization failed: {error}"))?;
        if input_bytes.len() > MAX_INPUT_BYTES {
            return Err(format!(
                "WASM plugin input exceeds limit of {MAX_INPUT_BYTES} bytes"
            ));
        }
        let mut config = Config::default();
        config.consume_fuel(true);
        let engine = Engine::new(&config);
        let module = Module::new(&engine, &mut &self.wasm_bytes[..])
            .map_err(|error| format!("module compilation failed: {error}"))?;
        let limits = StoreLimitsBuilder::new()
            .memory_size(MAX_MEMORY_BYTES)
            .build();
        let state = HostState {
            permissions: self.permissions.clone(),
            manifest_dir: self.manifest_dir.clone(),
            limits,
        };
        let mut store = Store::new(&engine, state);
        store.limiter(|state| &mut state.limits);
        store
            .add_fuel(FUEL_LIMIT)
            .map_err(|error| format!("cannot initialize fuel: {error}"))?;
        let mut linker = <Linker<HostState>>::new(&engine);
        linker
            .func_wrap("dadl", "env_read", host_env_read)
            .map_err(|error| format!("cannot define env_read import: {error}"))?;
        linker
            .func_wrap("dadl", "fs_read", host_fs_read)
            .map_err(|error| format!("cannot define fs_read import: {error}"))?;
        let instance = linker
            .instantiate(&mut store, &module)
            .map_err(|error| format!("module instantiation failed: {error}"))?
            .start(&mut store)
            .map_err(|error| format!("module start failed: {error}"))?;
        let memory = instance
            .get_memory(&store, "memory")
            .ok_or_else(|| "module does not export `memory`".to_string())?;
        {
            let data = memory.data_mut(&mut store);
            let end = INPUT_OFFSET + input_bytes.len();
            if end > data.len() {
                return Err("guest memory is too small for input".to_string());
            }
            data[INPUT_OFFSET..end].copy_from_slice(&input_bytes);
        }
        let function: TypedFunc<(i32, i32), i64> =
            instance.get_typed_func(&store, export).map_err(|error| {
                format!("module does not export `{export}(i32, i32) -> i64`: {error}")
            })?;
        let packed = function
            .call(&mut store, (INPUT_OFFSET as i32, input_bytes.len() as i32))
            .map_err(|error| format!("hook execution failed: {error}"))?;
        let bits = packed as u64;
        let pointer = (bits >> 32) as usize;
        let length = (bits & 0xffff_ffff) as usize;
        if length > MAX_RESPONSE_BYTES {
            return Err(format!(
                "WASM plugin response exceeds limit of {MAX_RESPONSE_BYTES} bytes"
            ));
        }
        let data = memory.data(&store);
        let end = pointer
            .checked_add(length)
            .ok_or_else(|| "WASM plugin response pointer overflow".to_string())?;
        let response_bytes = data
            .get(pointer..end)
            .ok_or_else(|| "WASM plugin response is out of memory bounds".to_string())?;
        serde_json::from_slice(response_bytes)
            .map_err(|error| format!("WASM plugin returned invalid JSON: {error}"))
    }

    fn component_error(&self, component: &str, message: String) -> Diagnostic {
        Diagnostic::error(
            "DADL_WASM_PLUGIN_ERROR",
            "component",
            format!(
                "wasm plugin `{}` component `{component}` failed: {message}",
                self.manifest.id
            ),
        )
    }
}

impl Plugin for WasmPlugin {
    fn manifest(&self) -> PluginManifest {
        self.manifest.clone()
    }

    fn validate_section(&self, section: &str, root: &RawValue, diagnostics: &mut Vec<Diagnostic>) {
        if !self
            .manifest
            .capabilities
            .sections
            .iter()
            .any(|candidate| candidate == section)
        {
            return;
        }
        let input = json!({
            "section": section,
            "root": raw_to_json(root),
        });
        match self.invoke("dadl_validate", &input) {
            Ok(value) => match serde_json::from_value::<ValidateOutput>(value) {
                Ok(output) => {
                    for diagnostic in output.diagnostics {
                        let code = if diagnostic.code.trim().is_empty() {
                            "DADL_WASM_DIAGNOSTIC".to_string()
                        } else {
                            diagnostic.code
                        };
                        let path = if diagnostic.path.trim().is_empty() {
                            section.to_string()
                        } else {
                            diagnostic.path
                        };
                        diagnostics.push(Diagnostic::error(code, path, diagnostic.message));
                    }
                }
                Err(error) => diagnostics.push(Diagnostic::error(
                    "DADL_WASM_PLUGIN_ERROR",
                    section,
                    format!(
                        "wasm plugin `{}` returned invalid validation response: {error}",
                        self.manifest.id
                    ),
                )),
            },
            Err(message) => diagnostics.push(Diagnostic::error(
                "DADL_WASM_PLUGIN_ERROR",
                section,
                format!("wasm plugin `{}` failed: {message}", self.manifest.id),
            )),
        }
    }

    fn render_component(
        &self,
        component: &str,
        props: Option<&RawValue>,
    ) -> Result<Option<ComponentRender>, Diagnostic> {
        if !self
            .manifest
            .capabilities
            .components
            .iter()
            .any(|candidate| candidate == component)
        {
            return Ok(None);
        }
        let input = json!({
            "component": component,
            "props": props.map(raw_to_json),
        });
        let value = self
            .invoke("dadl_render_component", &input)
            .map_err(|message| self.component_error(component, message))?;
        let output: RenderOutput = serde_json::from_value(value).map_err(|error| {
            self.component_error(component, format!("invalid render response: {error}"))
        })?;
        if !output.handled {
            return Ok(None);
        }
        let assets = output
            .assets
            .into_iter()
            .map(|asset| ComponentAsset {
                path: asset.path,
                content: asset.content.into_bytes(),
            })
            .collect();
        Ok(Some(ComponentRender {
            html: output.html,
            head_html: output.head_html,
            assets,
        }))
    }
}

#[derive(Deserialize)]
struct ValidateOutput {
    #[serde(default)]
    diagnostics: Vec<PluginDiagnostic>,
}

#[derive(Deserialize)]
struct PluginDiagnostic {
    #[serde(default)]
    code: String,
    #[serde(default)]
    path: String,
    #[serde(default)]
    message: String,
}

#[derive(Deserialize)]
struct RenderOutput {
    #[serde(default)]
    handled: bool,
    #[serde(default)]
    html: String,
    #[serde(default)]
    head_html: String,
    #[serde(default)]
    assets: Vec<RenderAsset>,
}

#[derive(Deserialize)]
struct RenderAsset {
    #[serde(default)]
    path: String,
    #[serde(default)]
    content: String,
}

fn pack(pointer: usize, length: usize) -> i64 {
    (((pointer as u64) << 32) | (length as u64)) as i64
}

fn read_guest(caller: &Caller<'_, HostState>, pointer: i32, length: i32) -> Option<Vec<u8>> {
    let pointer = usize::try_from(pointer).ok()?;
    let length = usize::try_from(length).ok()?;
    if length > MAX_HOST_RETURN_BYTES {
        return None;
    }
    let memory = caller.get_export("memory")?.into_memory()?;
    let data = memory.data(caller);
    let end = pointer.checked_add(length)?;
    data.get(pointer..end).map(|slice| slice.to_vec())
}

fn write_guest(caller: &mut Caller<'_, HostState>, bytes: &[u8]) -> i64 {
    if bytes.len() > MAX_HOST_RETURN_BYTES {
        return 0;
    }
    let Some(memory) = caller
        .get_export("memory")
        .and_then(|export| export.into_memory())
    else {
        return 0;
    };
    let data = memory.data_mut(caller);
    let Some(end) = HOST_OUTPUT_OFFSET.checked_add(bytes.len()) else {
        return 0;
    };
    if end > data.len() {
        return 0;
    }
    data[HOST_OUTPUT_OFFSET..end].copy_from_slice(bytes);
    pack(HOST_OUTPUT_OFFSET, bytes.len())
}

fn host_env_read(mut caller: Caller<'_, HostState>, key_ptr: i32, key_len: i32) -> i64 {
    let Some(key_bytes) = read_guest(&caller, key_ptr, key_len) else {
        return 0;
    };
    let Ok(key) = String::from_utf8(key_bytes) else {
        return 0;
    };
    let allowed = caller
        .data()
        .permissions
        .environment
        .iter()
        .any(|permission| permission == "*" || permission == &key);
    if !allowed {
        return 0;
    }
    let Ok(value) = std::env::var(&key) else {
        return 0;
    };
    write_guest(&mut caller, value.as_bytes())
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

fn host_fs_read(mut caller: Caller<'_, HostState>, path_ptr: i32, path_len: i32) -> i64 {
    let Some(path_bytes) = read_guest(&caller, path_ptr, path_len) else {
        return 0;
    };
    let Ok(path) = String::from_utf8(path_bytes) else {
        return 0;
    };
    if !is_safe_relative_path(&path) {
        return 0;
    }
    let allowed = caller
        .data()
        .permissions
        .filesystem
        .iter()
        .any(|permission| {
            permission
                .strip_prefix("read:")
                .is_some_and(|target| target == "*" || target == path)
        });
    if !allowed {
        return 0;
    }
    let base_dir = caller.data().manifest_dir.clone();
    let Ok(base) = std::fs::canonicalize(&base_dir) else {
        return 0;
    };
    let Ok(target) = std::fs::canonicalize(base.join(&path)) else {
        return 0;
    };
    if !target.starts_with(&base) || !target.is_file() {
        return 0;
    }
    let Ok(metadata) = std::fs::metadata(&target) else {
        return 0;
    };
    if metadata.len() > MAX_HOST_RETURN_BYTES as u64 {
        return 0;
    }
    let Ok(bytes) = std::fs::read(&target) else {
        return 0;
    };
    write_guest(&mut caller, &bytes)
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

#[cfg(test)]
mod tests {
    use super::*;
    use dadl_kernel::sha256_integrity;
    use dadl_parser::{DocumentFormat, parse_document};
    use std::time::{SystemTime, UNIX_EPOCH};

    const RESPONSE_OFFSET: usize = 40 * 1024;

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!("dadl-wasm-{label}-{}-{nanos}", std::process::id()))
    }

    fn wat_string(value: &str) -> String {
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
    }

    fn package(manifest: Value, wasm: Vec<u8>, dir: PathBuf) -> ExternalPluginPackage {
        let manifest: PluginManifest = serde_json::from_value(manifest).expect("manifest");
        ExternalPluginPackage {
            manifest,
            manifest_path: dir.join("plugin.json"),
            wasm_path: dir.join("plugin.wasm"),
            wasm_bytes: wasm,
        }
    }

    fn validate_package(response: &str, dir: PathBuf) -> WasmPlugin {
        let data = wat_string(response);
        let packed = pack(RESPONSE_OFFSET, response.len());
        let wat = format!(
            r#"(module
  (memory (export "memory") 2)
  (data (i32.const {RESPONSE_OFFSET}) "{data}")
  (func (export "dadl_validate") (param i32 i32) (result i64)
    (i64.const {packed})))"#
        );
        let wasm = wat::parse_str(wat).expect("valid wat");
        let manifest = serde_json::json!({
            "id": "@acme/plugin-wasm",
            "version": "0.1.0",
            "dadl": "^0.1",
            "description": "WASM test plugin",
            "sections": ["extra"],
            "components": ["extra_widget"],
            "entry": "plugin.wasm",
            "integrity": sha256_integrity(&wasm)
        });
        WasmPlugin::new(package(manifest, wasm, dir)).expect("compile wasm plugin")
    }

    #[test]
    fn runs_validate_and_render_hooks_with_diagnostics_and_assets() {
        let dir = temp_dir("hooks");
        let response = r#"{"diagnostics":[{"code":"DADL_WASM_TEST","path":"extra.bad","message":"bad value"}]}"#;
        let plugin = validate_package(response, dir);
        let root = parse_document("value: 1\n", DocumentFormat::Yaml).expect("parse");
        let mut diagnostics = Vec::new();
        plugin.validate_section("extra", &root, &mut diagnostics);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].code, "DADL_WASM_TEST");
        assert_eq!(diagnostics[0].path, "extra.bad");
        assert_eq!(diagnostics[0].message, "bad value");
        // Undeclared section/component are ignored without invoking the module.
        let mut ignored = Vec::new();
        plugin.validate_section("other", &root, &mut ignored);
        assert!(ignored.is_empty());

        let render_response = r#"{"handled":true,"html":"<span class=\"w\">ok</span>","head_html":"<meta name=\"w\" content=\"1\">","assets":[{"path":"assets/w.css","content":".w{}"}]}"#;
        let data = wat_string(render_response);
        let packed = pack(RESPONSE_OFFSET, render_response.len());
        let wat = format!(
            r#"(module
  (memory (export "memory") 2)
  (data (i32.const {RESPONSE_OFFSET}) "{data}")
  (func (export "dadl_render_component") (param i32 i32) (result i64)
    (i64.const {packed})))"#
        );
        let wasm = wat::parse_str(wat).expect("valid wat");
        let manifest = serde_json::json!({
            "id": "@acme/plugin-render",
            "version": "0.1.0",
            "dadl": "^0.1",
            "description": "WASM render plugin",
            "sections": [],
            "components": ["extra_widget"],
            "entry": "plugin.wasm",
            "integrity": sha256_integrity(&wasm)
        });
        let plugin = WasmPlugin::new(package(manifest, wasm, temp_dir("render"))).expect("compile");
        let props = parse_document("label: test\n", DocumentFormat::Yaml).expect("props");
        let rendered = plugin
            .render_component("extra_widget", Some(&props))
            .expect("render")
            .expect("handled");
        assert_eq!(rendered.html, "<span class=\"w\">ok</span>");
        assert_eq!(rendered.head_html, "<meta name=\"w\" content=\"1\">");
        assert_eq!(rendered.assets.len(), 1);
        assert_eq!(rendered.assets[0].path, "assets/w.css");
        assert_eq!(rendered.assets[0].content, b".w{}");
        assert!(
            plugin
                .render_component("unknown", Some(&props))
                .expect("unknown")
                .is_none()
        );
    }

    #[test]
    fn rejects_invalid_modules_traps_and_loops() {
        let dir = temp_dir("invalid");
        let manifest = serde_json::json!({
            "id": "@acme/plugin-bad",
            "version": "0.1.0",
            "dadl": "^0.1",
            "description": "Bad module",
            "sections": ["extra"],
            "entry": "plugin.wasm",
            "integrity": "sha256:0000000000000000000000000000000000000000000000000000000000000000"
        });
        let errors = WasmPlugin::new(package(manifest, b"not wasm".to_vec(), dir.clone()))
            .expect_err("invalid module");
        assert!(errors.iter().any(|diagnostic| {
            diagnostic.code == "DADL_INVALID_PLUGIN"
                && diagnostic.path == "external.plugin.json.entry"
        }));

        let wat = r#"(module
  (memory (export "memory") 2)
  (func (export "dadl_validate") (param i32 i32) (result i64)
    (loop (br 0))
    (i64.const 0)))"#;
        let wasm = wat::parse_str(wat).expect("valid wat");
        let manifest = serde_json::json!({
            "id": "@acme/plugin-loop",
            "version": "0.1.0",
            "dadl": "^0.1",
            "description": "Loop module",
            "sections": ["extra"],
            "entry": "plugin.wasm",
            "integrity": sha256_integrity(&wasm)
        });
        let plugin = WasmPlugin::new(package(manifest, wasm, dir.clone())).expect("compile");
        let root = parse_document("value: 1\n", DocumentFormat::Yaml).expect("parse");
        let mut diagnostics = Vec::new();
        plugin.validate_section("extra", &root, &mut diagnostics);
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_WASM_PLUGIN_ERROR" && diagnostic.path == "extra"
        }));

        // A module requesting more memory than the sandbox limit fails safely.
        let wat = r#"(module
  (memory (export "memory") 100)
  (func (export "dadl_validate") (param i32 i32) (result i64) (i64.const 0)))"#;
        let wasm = wat::parse_str(wat).expect("valid wat");
        let manifest = serde_json::json!({
            "id": "@acme/plugin-memory",
            "version": "0.1.0",
            "dadl": "^0.1",
            "description": "Memory module",
            "sections": ["extra"],
            "entry": "plugin.wasm",
            "integrity": sha256_integrity(&wasm)
        });
        let plugin = WasmPlugin::new(package(manifest, wasm, temp_dir("memory"))).expect("compile");
        let mut diagnostics = Vec::new();
        plugin.validate_section("extra", &root, &mut diagnostics);
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_WASM_PLUGIN_ERROR" && diagnostic.path == "extra"
        }));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn enforces_env_and_fs_read_permissions() {
        let dir = temp_dir("permissions");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("data.txt"), "file-secret").unwrap();
        let env_key = "DADL_WASM_TEST_TOKEN";
        let env_len = env_key.len();
        let path = "data.txt";
        let path_len = path.len();
        let ok_response = r#"{"diagnostics":[]}"#;
        let denied_response =
            r#"{"diagnostics":[{"code":"DADL_WASM_DENIED","path":"extra","message":"denied"}]}"#;
        let ok_offset = RESPONSE_OFFSET;
        let denied_offset = RESPONSE_OFFSET + 200;
        let ok_packed = pack(ok_offset, ok_response.len());
        let denied_packed = pack(denied_offset, denied_response.len());
        let wat = format!(
            r#"(module
  (import "dadl" "env_read" (func $env_read (param i32 i32) (result i64)))
  (import "dadl" "fs_read" (func $fs_read (param i32 i32) (result i64)))
  (memory (export "memory") 2)
  (data (i32.const 40000) "{}")
  (data (i32.const 40100) "{}")
  (data (i32.const {ok_offset}) "{}")
  (data (i32.const {denied_offset}) "{}")
  (func (export "dadl_validate") (param i32 i32) (result i64)
    (if (result i64)
      (i32.and
        (i64.ne (call $env_read (i32.const 40000) (i32.const {env_len})) (i64.const 0))
        (i64.ne (call $fs_read (i32.const 40100) (i32.const {path_len})) (i64.const 0)))
      (then (i64.const {ok_packed}))
      (else (i64.const {denied_packed})))))"#,
            wat_string(env_key),
            wat_string(path),
            wat_string(ok_response),
            wat_string(denied_response),
        );
        let wasm = wat::parse_str(wat).expect("valid wat");
        let make = |permissions: Value| {
            let manifest = serde_json::json!({
                "id": "@acme/plugin-permissions",
                "version": "0.1.0",
                "dadl": "^0.1",
                "description": "Permission module",
                "sections": ["extra"],
                "permissions": permissions,
                "entry": "plugin.wasm",
                "integrity": sha256_integrity(&wasm)
            });
            WasmPlugin::new(package(manifest, wasm.clone(), dir.clone())).expect("compile")
        };
        let root = parse_document("value: 1\n", DocumentFormat::Yaml).expect("parse");

        unsafe {
            std::env::set_var(env_key, "env-secret");
        }
        let allowed = make(serde_json::json!({
            "environment": [env_key],
            "filesystem": ["read:data.txt"]
        }));
        let mut diagnostics = Vec::new();
        allowed.validate_section("extra", &root, &mut diagnostics);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");

        let denied = make(serde_json::json!({}));
        let mut diagnostics = Vec::new();
        denied.validate_section("extra", &root, &mut diagnostics);
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "DADL_WASM_DENIED" && diagnostic.path == "extra"
        }));

        let wrong_path = make(serde_json::json!({
            "environment": [env_key],
            "filesystem": ["read:other.txt"]
        }));
        let mut diagnostics = Vec::new();
        wrong_path.validate_section("extra", &root, &mut diagnostics);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "DADL_WASM_DENIED")
        );
        unsafe {
            std::env::remove_var(env_key);
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
