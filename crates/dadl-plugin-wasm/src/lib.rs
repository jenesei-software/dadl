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
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::Duration;
use wasmi::{Caller, Config, Engine, Linker, Module, Store, StoreLimitsBuilder, TypedFunc};

const INPUT_OFFSET: usize = 1024;
const MAX_INPUT_BYTES: usize = 8 * 1024;
const HOST_OUTPUT_OFFSET: usize = 16 * 1024;
const MAX_HOST_RETURN_BYTES: usize = 16 * 1024;
const MAX_RESPONSE_BYTES: usize = 256 * 1024;
const MAX_MEMORY_BYTES: usize = 1024 * 1024;
const FUEL_LIMIT: u64 = 1_000_000;
const HTTP_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_HTTP_READ_BYTES: usize = 64 * 1024;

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
        linker
            .func_wrap("dadl", "http_get", host_http_get)
            .map_err(|error| format!("cannot define http_get import: {error}"))?;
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

fn parse_http_url(url: &str) -> Option<(String, String, u16, String)> {
    let (scheme, rest) = url.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    let default_port = match scheme.as_str() {
        "http" => 80,
        "https" => 443,
        _ => return None,
    };
    let (authority, path) = match rest.find('/') {
        Some(index) => (&rest[..index], rest[index..].to_string()),
        None => (rest, "/".to_string()),
    };
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let (host, port) = if let Some(stripped) = authority.strip_prefix('[') {
        let (host, remainder) = stripped.split_once(']')?;
        let port = if let Some(port_text) = remainder.strip_prefix(':') {
            port_text.parse::<u16>().ok()?
        } else if remainder.is_empty() {
            default_port
        } else {
            return None;
        };
        (host.to_string(), port)
    } else if let Some((host, port_text)) = authority.rsplit_once(':') {
        if host.contains(':') {
            return None;
        }
        (host.to_string(), port_text.parse::<u16>().ok()?)
    } else {
        (authority.to_string(), default_port)
    };
    if host.is_empty() {
        return None;
    }
    Some((scheme, host, port, path))
}

fn decode_chunked(mut data: &[u8]) -> Result<Vec<u8>, String> {
    let mut output = Vec::new();
    loop {
        let line_end = data
            .windows(2)
            .position(|window| window == b"\r\n")
            .ok_or_else(|| "chunked response malformed".to_string())?;
        let line = std::str::from_utf8(&data[..line_end])
            .map_err(|_| "chunk size is not utf-8".to_string())?;
        let size_text = line.split(';').next().unwrap_or("").trim();
        let size =
            usize::from_str_radix(size_text, 16).map_err(|_| "chunk size invalid".to_string())?;
        data = &data[line_end + 2..];
        if size == 0 {
            break;
        }
        if data.len() < size + 2 || &data[size..size + 2] != b"\r\n" {
            return Err("chunked response truncated".to_string());
        }
        output.extend_from_slice(&data[..size]);
        if output.len() > MAX_HOST_RETURN_BYTES {
            return Err("HTTP response body too large".to_string());
        }
        data = &data[size + 2..];
    }
    Ok(output)
}

fn fetch_http(url: &str) -> Result<Vec<u8>, String> {
    let (scheme, host, port, path) =
        parse_http_url(url).ok_or_else(|| "invalid URL".to_string())?;
    let stream = TcpStream::connect((host.as_str(), port))
        .map_err(|error| format!("connect failed: {error}"))?;
    stream
        .set_read_timeout(Some(HTTP_TIMEOUT))
        .map_err(|error| format!("read timeout setup failed: {error}"))?;
    stream
        .set_write_timeout(Some(HTTP_TIMEOUT))
        .map_err(|error| format!("write timeout setup failed: {error}"))?;
    let default_port = if scheme == "https" { 443 } else { 80 };
    let host_header = if port == default_port {
        host.clone()
    } else if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    };
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {host_header}\r\nUser-Agent: dadl-wasm-plugin\r\nConnection: close\r\n\r\n"
    );
    let raw = if scheme == "https" {
        let connector = native_tls::TlsConnector::new()
            .map_err(|error| format!("TLS setup failed: {error}"))?;
        let mut tls = connector
            .connect(&host, stream)
            .map_err(|error| format!("TLS connect failed: {error}"))?;
        exchange_http(&mut tls, request.as_bytes())?
    } else {
        let mut plain = stream;
        exchange_http(&mut plain, request.as_bytes())?
    };
    let header_end = raw
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| "response header missing terminator".to_string())?;
    let header_text = String::from_utf8_lossy(&raw[..header_end]);
    let mut lines = header_text.split("\r\n");
    let status_line = lines.next().ok_or_else(|| "empty response".to_string())?;
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse::<u16>().ok())
        .ok_or_else(|| "invalid status line".to_string())?;
    if !(200..300).contains(&status) {
        return Err(format!("HTTP status {status}"));
    }
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
        .collect();
    let mut body = raw[header_end + 4..].to_vec();
    if headers.iter().any(|(name, value)| {
        name == "transfer-encoding" && value.to_ascii_lowercase().contains("chunked")
    }) {
        body = decode_chunked(&body)?;
    } else if let Some(length) = headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .and_then(|(_, value)| value.parse::<usize>().ok())
    {
        if body.len() < length {
            return Err("response body truncated".to_string());
        }
        body.truncate(length);
    }
    if body.len() > MAX_HOST_RETURN_BYTES {
        return Err("HTTP response body too large".to_string());
    }
    Ok(body)
}

fn exchange_http<S: Read + Write>(stream: &mut S, request: &[u8]) -> Result<Vec<u8>, String> {
    stream
        .write_all(request)
        .map_err(|error| format!("HTTP write failed: {error}"))?;
    stream
        .flush()
        .map_err(|error| format!("HTTP flush failed: {error}"))?;
    let mut raw = Vec::new();
    let mut buffer = [0u8; 4096];
    loop {
        let read = stream
            .read(&mut buffer)
            .map_err(|error| format!("HTTP read failed: {error}"))?;
        if read == 0 {
            break;
        }
        raw.extend_from_slice(&buffer[..read]);
        if raw.len() > MAX_HTTP_READ_BYTES {
            return Err("HTTP response too large".to_string());
        }
    }
    Ok(raw)
}

fn host_http_get(mut caller: Caller<'_, HostState>, url_ptr: i32, url_len: i32) -> i64 {
    let Some(url_bytes) = read_guest(&caller, url_ptr, url_len) else {
        return 0;
    };
    let Ok(url) = String::from_utf8(url_bytes) else {
        return 0;
    };
    let Some((_, host, _, _)) = parse_http_url(&url) else {
        return 0;
    };
    let allowed = caller.data().permissions.network.iter().any(|permission| {
        permission
            .strip_prefix("http:")
            .is_some_and(|target| target == "*" || target.eq_ignore_ascii_case(host.as_str()))
    });
    if !allowed {
        return 0;
    }
    let Ok(body) = fetch_http(&url) else {
        return 0;
    };
    write_guest(&mut caller, &body)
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
          "manifest_version": 1,
          "abi": "^1.0",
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
          "manifest_version": 1,
          "abi": "^1.0",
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
          "manifest_version": 1,
          "abi": "^1.0",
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
          "manifest_version": 1,
          "abi": "^1.0",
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
          "manifest_version": 1,
          "abi": "^1.0",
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
            "manifest_version": 1,
            "abi": "^1.0",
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

    #[test]
    fn http_get_host_import_requires_network_permission() {
        use std::io::{Read, Write};
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind fixture");
        listener.set_nonblocking(true).expect("nonblocking");
        let port = listener.local_addr().expect("addr").port();
        let request_count = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let count_thread = request_count.clone();
        let stop_thread = stop.clone();
        let response_body = r#"{"handled":true,"html":"from network"}"#;
        let response_body_owned = response_body.to_string();
        let server = std::thread::spawn(move || {
            while !stop_thread.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        count_thread.fetch_add(1, Ordering::Relaxed);
                        let _ = stream.set_nonblocking(false);
                        let mut buffer = [0u8; 4096];
                        let _ = stream.read(&mut buffer);
                        let response = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            response_body_owned.len(),
                            response_body_owned
                        );
                        let _ = stream.write_all(response.as_bytes());
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });

        let url = format!("http://127.0.0.1:{port}/fetch");
        let url_len = url.len();
        let data = wat_string(&url);
        let wat = format!(
            r#"(module
  (import "dadl" "http_get" (func $http_get (param i32 i32) (result i64)))
  (memory (export "memory") 2)
  (data (i32.const 4096) "{data}")
  (func (export "dadl_render_component") (param i32 i32) (result i64)
    (call $http_get (i32.const 4096) (i32.const {url_len}))))"#
        );
        let wasm = wat::parse_str(wat).expect("valid wat");
        let make = |permissions: Value| {
            let manifest = serde_json::json!({
                  "id": "@acme/plugin-http",
                  "version": "0.1.0",
                  "dadl": "^0.1",
            "manifest_version": 1,
            "abi": "^1.0",
                  "description": "HTTP test plugin",
                  "sections": [],
                  "components": ["extra_widget"],
                  "permissions": permissions,
                  "entry": "plugin.wasm",
                  "integrity": sha256_integrity(&wasm)
              });
            WasmPlugin::new(package(manifest, wasm.clone(), temp_dir("http"))).expect("compile")
        };

        let allowed = make(serde_json::json!({"network": ["http:127.0.0.1"]}));
        let rendered = allowed
            .render_component("extra_widget", None)
            .expect("render allowed")
            .expect("handled");
        assert_eq!(rendered.html, "from network");
        assert_eq!(request_count.load(Ordering::Relaxed), 1);

        let denied = make(serde_json::json!({"network": ["http:api.example.test"]}));
        let error = denied
            .render_component("extra_widget", None)
            .expect_err("denied network must fail render");
        assert_eq!(error.code, "DADL_WASM_PLUGIN_ERROR");
        assert_eq!(
            request_count.load(Ordering::Relaxed),
            1,
            "denied host must not connect"
        );
        stop.store(true, Ordering::Relaxed);
        let _ = server.join();
    }
}
