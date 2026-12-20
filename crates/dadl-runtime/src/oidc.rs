use crate::security::SecurityOptions;
use crate::token::{TOKEN_TYPE_ACCESS, TokenClaims, base64url_decode, unix_now};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use uuid::Uuid;

const HTTP_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_HTTP_BODY_BYTES: usize = 1024 * 1024;

type HttpResponseParts = (u16, Vec<(String, String)>, Vec<u8>);

#[derive(Default)]
pub(crate) struct OidcState {
    cache: Mutex<Option<CachedJwks>>,
    discovery_cache: Mutex<Option<CachedDiscovery>>,
}

struct CachedJwks {
    jwks_json: String,
    fetched_at: Instant,
}

struct CachedDiscovery {
    document: String,
    fetched_at: Instant,
}

pub(crate) struct OidcLoginEndpoints {
    pub issuer: Option<String>,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
}

impl OidcState {
    pub(crate) fn jwks_json(
        &self,
        security: &SecurityOptions,
        force_refresh: bool,
    ) -> Result<String, String> {
        if let Some(path) = security.oidc_jwks_file.as_deref() {
            return std::fs::read_to_string(path).map_err(|error| {
                format!("cannot read OIDC JWKS file `{}`: {error}", path.display())
            });
        }
        let ttl = Duration::from_secs(security.oidc_jwks_cache_seconds);
        if !force_refresh && !ttl.is_zero() {
            let cache = self
                .cache
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(entry) = cache.as_ref()
                && entry.fetched_at.elapsed() < ttl
            {
                return Ok(entry.jwks_json.clone());
            }
        }
        let jwks_url = self.resolve_jwks_url(security, force_refresh)?;
        let jwks_json = http_get(&jwks_url)?;
        parse_jwks(&jwks_json)?;
        let mut cache = self
            .cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *cache = Some(CachedJwks {
            jwks_json: jwks_json.clone(),
            fetched_at: Instant::now(),
        });
        Ok(jwks_json)
    }

    fn discovery_document(
        &self,
        security: &SecurityOptions,
        force_refresh: bool,
    ) -> Result<String, String> {
        let discovery_url = security
            .oidc_discovery_url
            .as_deref()
            .ok_or_else(|| "no OIDC discovery URL configured".to_string())?;
        let ttl = Duration::from_secs(security.oidc_jwks_cache_seconds);
        if !force_refresh && !ttl.is_zero() {
            let cache = self
                .discovery_cache
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(entry) = cache.as_ref()
                && entry.fetched_at.elapsed() < ttl
            {
                return Ok(entry.document.clone());
            }
        }
        let document = http_get(discovery_url)?;
        let discovery: Value = serde_json::from_str(&document)
            .map_err(|error| format!("OIDC discovery document is not valid JSON: {error}"))?;
        if let Some(expected_issuer) = security.oidc_issuer.as_deref()
            && discovery.get("issuer").and_then(Value::as_str) != Some(expected_issuer)
        {
            return Err("OIDC discovery issuer does not match configured issuer".to_string());
        }
        let mut cache = self
            .discovery_cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *cache = Some(CachedDiscovery {
            document: document.clone(),
            fetched_at: Instant::now(),
        });
        Ok(document)
    }

    fn resolve_jwks_url(
        &self,
        security: &SecurityOptions,
        force_refresh: bool,
    ) -> Result<String, String> {
        if let Some(url) = security.oidc_jwks_url.as_deref() {
            return Ok(url.to_string());
        }
        let document = self.discovery_document(security, force_refresh)?;
        let discovery: Value = serde_json::from_str(&document)
            .map_err(|error| format!("OIDC discovery document is not valid JSON: {error}"))?;
        let jwks_uri = discovery
            .get("jwks_uri")
            .and_then(Value::as_str)
            .ok_or_else(|| "OIDC discovery document is missing `jwks_uri`".to_string())?;
        parse_url(jwks_uri)?;
        Ok(jwks_uri.to_string())
    }

    pub(crate) fn login_endpoints(
        &self,
        security: &SecurityOptions,
        force_refresh: bool,
    ) -> Result<OidcLoginEndpoints, String> {
        let mut issuer = security.oidc_issuer.clone();
        let mut authorization_endpoint = security.oidc_authorization_endpoint.clone();
        let mut token_endpoint = security.oidc_token_endpoint.clone();
        if authorization_endpoint.is_none() || token_endpoint.is_none() {
            let document = self.discovery_document(security, force_refresh)?;
            let discovery: Value = serde_json::from_str(&document)
                .map_err(|error| format!("OIDC discovery document is not valid JSON: {error}"))?;
            if issuer.is_none() {
                issuer = discovery
                    .get("issuer")
                    .and_then(Value::as_str)
                    .map(str::to_string);
            }
            if authorization_endpoint.is_none() {
                authorization_endpoint = discovery
                    .get("authorization_endpoint")
                    .and_then(Value::as_str)
                    .map(str::to_string);
            }
            if token_endpoint.is_none() {
                token_endpoint = discovery
                    .get("token_endpoint")
                    .and_then(Value::as_str)
                    .map(str::to_string);
            }
        }
        let authorization_endpoint = authorization_endpoint.ok_or_else(|| {
            "OIDC login requires `authorization_endpoint` or a discovery document with it"
                .to_string()
        })?;
        let token_endpoint = token_endpoint.ok_or_else(|| {
            "OIDC login requires `token_endpoint` or a discovery document with it".to_string()
        })?;
        parse_url(&authorization_endpoint)?;
        parse_url(&token_endpoint)?;
        Ok(OidcLoginEndpoints {
            issuer,
            authorization_endpoint,
            token_endpoint,
        })
    }

    pub(crate) fn login_config(&self, security: &SecurityOptions) -> Result<Value, String> {
        let Some(client_id) = security.oidc_client_id.as_deref() else {
            return Ok(serde_json::json!({"enabled": false}));
        };
        let endpoints = self.login_endpoints(security, false)?;
        let redirect_uri = security
            .oidc_redirect_uri
            .as_deref()
            .ok_or_else(|| "OIDC login requires a redirect URI".to_string())?;
        let scopes = security
            .oidc_scopes
            .as_deref()
            .unwrap_or("openid profile email");
        Ok(serde_json::json!({
            "enabled": true,
            "issuer": endpoints.issuer,
            "authorization_endpoint": endpoints.authorization_endpoint,
            "client_id": client_id,
            "redirect_uri": redirect_uri,
            "scopes": scopes,
            "response_type": "code",
            "code_challenge_method": "S256",
        }))
    }

    pub(crate) fn exchange_code(
        &self,
        security: &SecurityOptions,
        code: &str,
        code_verifier: &str,
        redirect_uri: &str,
    ) -> Result<Value, String> {
        let client_id = security
            .oidc_client_id
            .as_deref()
            .ok_or_else(|| "OIDC login is not configured".to_string())?;
        let configured_redirect = security
            .oidc_redirect_uri
            .as_deref()
            .ok_or_else(|| "OIDC login requires a redirect URI".to_string())?;
        if redirect_uri != configured_redirect {
            return Err("OIDC redirect URI does not match configured redirect URI".to_string());
        }
        let endpoints = self.login_endpoints(security, false)?;
        let mut params = vec![
            ("grant_type", "authorization_code".to_string()),
            ("code", code.to_string()),
            ("redirect_uri", configured_redirect.to_string()),
            ("client_id", client_id.to_string()),
            ("code_verifier", code_verifier.to_string()),
        ];
        if let Some(secret) = security.oidc_client_secret.as_deref() {
            params.push(("client_secret", secret.to_string()));
        }
        let form = params
            .iter()
            .map(|(key, value)| format!("{}={}", percent_encode(key), percent_encode(value)))
            .collect::<Vec<_>>()
            .join("&");
        let (status, _headers, body) = http_post_form(&endpoints.token_endpoint, &form)?;
        let response: Value = serde_json::from_slice(&body)
            .map_err(|error| format!("OIDC token response is not valid JSON: {error}"))?;
        if status != 200 {
            let error = response
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("token_exchange_failed");
            let description = response
                .get("error_description")
                .and_then(Value::as_str)
                .unwrap_or("OIDC token endpoint rejected the authorization code");
            return Err(format!(
                "OIDC token endpoint returned status {status}: {error}: {description}"
            ));
        }
        let access_token = response
            .get("access_token")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "OIDC token response is missing `access_token`".to_string())?;
        let mut output = serde_json::Map::new();
        output.insert(
            "access_token".to_string(),
            Value::String(access_token.to_string()),
        );
        for key in [
            "refresh_token",
            "id_token",
            "token_type",
            "expires_in",
            "scope",
        ] {
            if let Some(value) = response.get(key)
                && !value.is_null()
            {
                output.insert(key.to_string(), value.clone());
            }
        }
        Ok(Value::Object(output))
    }
}

pub(crate) fn validate_oidc_config(security: &SecurityOptions) -> Result<(), String> {
    if let Some(path) = security.oidc_jwks_file.as_deref() {
        validate_jwks_file(path)?;
    }
    if let Some(url) = security.oidc_jwks_url.as_deref() {
        parse_url(url)?;
    }
    if let Some(url) = security.oidc_discovery_url.as_deref() {
        parse_url(url)?;
    }
    let configured_source = security.oidc_jwks_file.is_some()
        || security.oidc_jwks_url.is_some()
        || security.oidc_discovery_url.is_some();
    let login_configured = security.oidc_client_id.is_some()
        || security.oidc_client_secret.is_some()
        || security.oidc_redirect_uri.is_some()
        || security.oidc_scopes.is_some()
        || security.oidc_authorization_endpoint.is_some()
        || security.oidc_token_endpoint.is_some();
    if login_configured {
        if security
            .oidc_client_id
            .as_deref()
            .is_none_or(|value| value.trim().is_empty())
        {
            return Err("OIDC login requires `--oidc-client-id`".to_string());
        }
        let redirect_uri = security
            .oidc_redirect_uri
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| "OIDC login requires `--oidc-redirect-uri`".to_string())?;
        parse_url(redirect_uri)?;
        match (
            security.oidc_authorization_endpoint.as_deref(),
            security.oidc_token_endpoint.as_deref(),
            security.oidc_discovery_url.as_deref(),
        ) {
            (Some(auth), Some(token), _) => {
                parse_url(auth)?;
                parse_url(token)?;
            }
            (None, None, Some(_)) => {}
            _ => {
                return Err(
                    "OIDC login requires both `--oidc-authorization-endpoint` and `--oidc-token-endpoint`, or `--oidc-discovery-url`"
                        .to_string(),
                );
            }
        }
    }
    let any_oidc = configured_source
        || login_configured
        || security.oidc_issuer.is_some()
        || security.oidc_audience.is_some();
    if any_oidc && !configured_source {
        return Err(
            "OIDC configuration requires `--oidc-jwks-file`, `--oidc-jwks-url`, or `--oidc-discovery-url`"
                .to_string(),
        );
    }
    Ok(())
}

struct ParsedUrl {
    scheme: String,
    host: String,
    port: u16,
    path: String,
}

fn parse_url(url: &str) -> Result<ParsedUrl, String> {
    let (scheme, rest) = url
        .split_once("://")
        .ok_or_else(|| "URL must start with http:// or https://".to_string())?;
    let scheme = scheme.to_ascii_lowercase();
    let default_port = match scheme.as_str() {
        "http" => 80,
        "https" => 443,
        _ => return Err("URL scheme must be http or https".to_string()),
    };
    let (authority, path) = match rest.find('/') {
        Some(index) => (&rest[..index], rest[index..].to_string()),
        None => (rest, "/".to_string()),
    };
    if authority.is_empty() {
        return Err("URL is missing host".to_string());
    }
    let (host, port) = if let Some(stripped) = authority.strip_prefix('[') {
        let (host, remainder) = stripped
            .split_once(']')
            .ok_or_else(|| "URL has invalid IPv6 host".to_string())?;
        let port = if let Some(port_text) = remainder.strip_prefix(':') {
            port_text
                .parse::<u16>()
                .map_err(|_| "URL port is invalid".to_string())?
        } else if remainder.is_empty() {
            default_port
        } else {
            return Err("URL has invalid host suffix".to_string());
        };
        (host.to_string(), port)
    } else if let Some((host, port_text)) = authority.rsplit_once(':') {
        if host.contains(':') {
            return Err("URL has invalid host".to_string());
        }
        let port = port_text
            .parse::<u16>()
            .map_err(|_| "URL port is invalid".to_string())?;
        (host.to_string(), port)
    } else {
        (authority.to_string(), default_port)
    };
    if host.is_empty() {
        return Err("URL is missing host".to_string());
    }
    Ok(ParsedUrl {
        scheme,
        host,
        port,
        path,
    })
}

fn http_get(url: &str) -> Result<String, String> {
    let mut current = url.to_string();
    for _ in 0..=3 {
        let parsed = parse_url(&current)?;
        let stream = TcpStream::connect((parsed.host.as_str(), parsed.port))
            .map_err(|error| format!("cannot connect to `{}`: {error}", current))?;
        stream
            .set_read_timeout(Some(HTTP_TIMEOUT))
            .map_err(|error| format!("cannot set HTTP read timeout: {error}"))?;
        stream
            .set_write_timeout(Some(HTTP_TIMEOUT))
            .map_err(|error| format!("cannot set HTTP write timeout: {error}"))?;
        let (status, headers, body) = if parsed.scheme == "https" {
            let connector = native_tls::TlsConnector::new()
                .map_err(|error| format!("cannot initialize TLS connector: {error}"))?;
            let mut tls = connector
                .connect(&parsed.host, stream)
                .map_err(|error| format!("TLS connection to `{}` failed: {error}", current))?;
            read_http_response(&mut tls, &parsed, "GET", None, None)?
        } else {
            let mut stream = stream;
            read_http_response(&mut stream, &parsed, "GET", None, None)?
        };
        if matches!(status, 301 | 302 | 303 | 307 | 308)
            && let Some(location) = headers
                .iter()
                .find(|(name, _)| name == "location")
                .map(|(_, value)| value.as_str())
        {
            current = resolve_redirect(&parsed, location);
            continue;
        }
        if status != 200 {
            return Err(format!("OIDC HTTP endpoint returned status {status}"));
        }
        return String::from_utf8(body)
            .map_err(|_| "OIDC HTTP response is not valid UTF-8".to_string());
    }
    Err("too many HTTP redirects fetching OIDC metadata".to_string())
}

fn percent_encode(value: &str) -> String {
    let mut output = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            output.push(char::from(byte));
        } else {
            output.push_str(&format!("%{byte:02X}"));
        }
    }
    output
}

fn http_post_form(url: &str, form: &str) -> Result<HttpResponseParts, String> {
    let parsed = parse_url(url)?;
    let stream = TcpStream::connect((parsed.host.as_str(), parsed.port))
        .map_err(|error| format!("cannot connect to `{url}`: {error}"))?;
    stream
        .set_read_timeout(Some(HTTP_TIMEOUT))
        .map_err(|error| format!("cannot set HTTP read timeout: {error}"))?;
    stream
        .set_write_timeout(Some(HTTP_TIMEOUT))
        .map_err(|error| format!("cannot set HTTP write timeout: {error}"))?;
    if parsed.scheme == "https" {
        let connector = native_tls::TlsConnector::new()
            .map_err(|error| format!("cannot initialize TLS connector: {error}"))?;
        let mut tls = connector
            .connect(&parsed.host, stream)
            .map_err(|error| format!("TLS connection to `{url}` failed: {error}"))?;
        read_http_response(
            &mut tls,
            &parsed,
            "POST",
            Some("application/x-www-form-urlencoded"),
            Some(form),
        )
    } else {
        let mut stream = stream;
        read_http_response(
            &mut stream,
            &parsed,
            "POST",
            Some("application/x-www-form-urlencoded"),
            Some(form),
        )
    }
}

fn resolve_redirect(base: &ParsedUrl, location: &str) -> String {
    if location.starts_with("http://") || location.starts_with("https://") {
        return location.to_string();
    }
    let default_port = if base.scheme == "https" { 443 } else { 80 };
    let port_suffix = if base.port == default_port {
        String::new()
    } else {
        format!(":{}", base.port)
    };
    if location.starts_with('/') {
        return format!("{}://{}{}{}", base.scheme, base.host, port_suffix, location);
    }
    let base_dir = base
        .path
        .rsplit_once('/')
        .map(|(directory, _)| directory)
        .unwrap_or("");
    format!(
        "{}://{}{}{}/{}",
        base.scheme, base.host, port_suffix, base_dir, location
    )
}

fn read_http_response<S: Read + Write>(
    stream: &mut S,
    parsed: &ParsedUrl,
    method: &str,
    content_type: Option<&str>,
    request_body: Option<&str>,
) -> Result<HttpResponseParts, String> {
    let host_header = format_host_header(parsed);
    let mut request = format!(
        "{method} {} HTTP/1.1\r\nHost: {}\r\nAccept: application/json\r\nUser-Agent: dadl-runtime\r\nConnection: close\r\n",
        parsed.path, host_header
    );
    if let Some(body) = request_body {
        request.push_str(&format!(
            "Content-Type: {}\r\nContent-Length: {}\r\n",
            content_type.unwrap_or("application/json"),
            body.len()
        ));
    }
    request.push_str("\r\n");
    if let Some(body) = request_body {
        request.push_str(body);
    }
    stream
        .write_all(request.as_bytes())
        .map_err(|error| format!("HTTP write failed: {error}"))?;
    stream
        .flush()
        .map_err(|error| format!("HTTP flush failed: {error}"))?;
    let mut raw = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        let read = stream
            .read(&mut buffer)
            .map_err(|error| format!("HTTP read failed: {error}"))?;
        if read == 0 {
            break;
        }
        raw.extend_from_slice(&buffer[..read]);
        if raw.len() > MAX_HTTP_BODY_BYTES + 64 * 1024 {
            return Err("OIDC HTTP response is too large".to_string());
        }
    }
    let header_end = raw
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| "OIDC HTTP response has no header terminator".to_string())?;
    let header_text = String::from_utf8_lossy(&raw[..header_end]);
    let mut lines = header_text.split("\r\n");
    let status_line = lines
        .next()
        .ok_or_else(|| "OIDC HTTP response is empty".to_string())?;
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse::<u16>().ok())
        .ok_or_else(|| "OIDC HTTP response status line is invalid".to_string())?;
    let mut headers = Vec::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
        }
    }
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
            return Err("OIDC HTTP response body is truncated".to_string());
        }
        body.truncate(length);
    }
    if body.len() > MAX_HTTP_BODY_BYTES {
        return Err("OIDC HTTP response body is too large".to_string());
    }
    Ok((status, headers, body))
}

fn format_host_header(parsed: &ParsedUrl) -> String {
    let default_port = if parsed.scheme == "https" { 443 } else { 80 };
    if parsed.port == default_port {
        parsed.host.clone()
    } else if parsed.host.contains(':') {
        format!("[{}]:{}", parsed.host, parsed.port)
    } else {
        format!("{}:{}", parsed.host, parsed.port)
    }
}

fn decode_chunked(mut data: &[u8]) -> Result<Vec<u8>, String> {
    let mut output = Vec::new();
    loop {
        let line_end = data
            .windows(2)
            .position(|window| window == b"\r\n")
            .ok_or_else(|| "chunked HTTP body is malformed".to_string())?;
        let line = std::str::from_utf8(&data[..line_end])
            .map_err(|_| "chunk size is not UTF-8".to_string())?;
        let size_text = line.split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(size_text, 16)
            .map_err(|_| "chunk size is invalid".to_string())?;
        data = &data[line_end + 2..];
        if size == 0 {
            break;
        }
        if data.len() < size + 2 {
            return Err("chunked HTTP body is truncated".to_string());
        }
        output.extend_from_slice(&data[..size]);
        if &data[size..size + 2] != b"\r\n" {
            return Err("chunked HTTP body is malformed".to_string());
        }
        data = &data[size + 2..];
        if output.len() > MAX_HTTP_BODY_BYTES {
            return Err("OIDC HTTP response body is too large".to_string());
        }
    }
    Ok(output)
}

/// Validate and load a local JWKS file (RSA keys only) so startup fails early on
/// missing/malformed configuration.
pub(crate) fn validate_jwks_file(path: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read OIDC JWKS file `{}`: {error}", path.display()))?;
    parse_jwks(&text).map(|_| ())
}

/// Verify an OIDC RS256 JWT against a JWKS document.
pub(crate) fn verify_oidc_token(
    token: &str,
    jwks_json: &str,
    issuer: Option<&str>,
    audience: Option<&str>,
) -> Result<TokenClaims, String> {
    let mut parts = token.split('.');
    let header_part = parts.next().ok_or_else(|| "malformed JWT".to_string())?;
    let payload_part = parts.next().ok_or_else(|| "malformed JWT".to_string())?;
    let signature_part = parts.next().ok_or_else(|| "malformed JWT".to_string())?;
    if parts.next().is_some() {
        return Err("malformed JWT".to_string());
    }
    let header_bytes =
        base64url_decode(header_part).ok_or_else(|| "JWT header is not base64url".to_string())?;
    let payload_bytes =
        base64url_decode(payload_part).ok_or_else(|| "JWT payload is not base64url".to_string())?;
    let signature = base64url_decode(signature_part)
        .ok_or_else(|| "JWT signature is not base64url".to_string())?;
    let header: Value = serde_json::from_slice(&header_bytes)
        .map_err(|_| "JWT header is not valid JSON".to_string())?;
    if header.get("alg").and_then(Value::as_str) != Some("RS256") {
        return Err("unsupported JWT algorithm; only RS256 is accepted".to_string());
    }
    let kid = header.get("kid").and_then(Value::as_str);
    let payload: Value = serde_json::from_slice(&payload_bytes)
        .map_err(|_| "JWT payload is not valid JSON".to_string())?;
    let now = unix_now()?;
    let exp = payload
        .get("exp")
        .and_then(Value::as_u64)
        .ok_or_else(|| "JWT is missing numeric `exp`".to_string())?;
    if exp <= now {
        return Err("token has expired".to_string());
    }
    if let Some(nbf) = payload.get("nbf") {
        let nbf = nbf
            .as_u64()
            .ok_or_else(|| "JWT `nbf` must be numeric".to_string())?;
        if nbf > now {
            return Err("token is not valid yet".to_string());
        }
    }
    if let Some(expected_issuer) = issuer
        && payload.get("iss").and_then(Value::as_str) != Some(expected_issuer)
    {
        return Err("token issuer does not match configured issuer".to_string());
    }
    if let Some(expected_audience) = audience {
        let matches = match payload.get("aud") {
            Some(Value::String(value)) => value == expected_audience,
            Some(Value::Array(values)) => values
                .iter()
                .any(|value| value.as_str() == Some(expected_audience)),
            _ => false,
        };
        if !matches {
            return Err("token audience does not match configured audience".to_string());
        }
    }
    let subject = payload
        .get("sub")
        .and_then(Value::as_str)
        .ok_or_else(|| "token is missing `sub`".to_string())?;
    let actor_id =
        Uuid::parse_str(subject).map_err(|_| "token `sub` must be a UUID".to_string())?;
    let token_id = payload
        .get("jti")
        .and_then(Value::as_str)
        .map(str::to_string);

    let keys = parse_jwks(jwks_json)?;
    let signing_input = format!("{header_part}.{payload_part}");
    let mut verified = false;
    let mut last_error = "no matching JWKS key".to_string();
    for key in keys {
        if let Some(kid) = kid
            && key.kid.as_deref() != Some(kid)
        {
            continue;
        }
        match verify_rs256_signature(&key, signing_input.as_bytes(), &signature) {
            Ok(()) => {
                verified = true;
                break;
            }
            Err(error) => last_error = error,
        }
    }
    if !verified {
        return Err(format!("JWT signature verification failed: {last_error}"));
    }
    Ok(TokenClaims {
        actor_id,
        token_id,
        token_type: TOKEN_TYPE_ACCESS.to_string(),
    })
}

struct RsaJwk {
    kid: Option<String>,
    modulus: BigUint,
    exponent: BigUint,
}

fn parse_jwks(jwks_json: &str) -> Result<Vec<RsaJwk>, String> {
    let document: Value =
        serde_json::from_str(jwks_json).map_err(|error| format!("invalid JWKS JSON: {error}"))?;
    let keys = document
        .get("keys")
        .and_then(Value::as_array)
        .ok_or_else(|| "JWKS is missing `keys` array".to_string())?;
    let mut parsed = Vec::new();
    for key in keys {
        if key.get("kty").and_then(Value::as_str) != Some("RSA") {
            continue;
        }
        let n = key
            .get("n")
            .and_then(Value::as_str)
            .ok_or_else(|| "RSA JWK is missing `n`".to_string())?;
        let e = key
            .get("e")
            .and_then(Value::as_str)
            .ok_or_else(|| "RSA JWK is missing `e`".to_string())?;
        let n_bytes =
            base64url_decode(n).ok_or_else(|| "RSA JWK `n` is not base64url".to_string())?;
        let e_bytes =
            base64url_decode(e).ok_or_else(|| "RSA JWK `e` is not base64url".to_string())?;
        let modulus = BigUint::from_be_bytes(&n_bytes);
        let exponent = BigUint::from_be_bytes(&e_bytes);
        if modulus.is_zero() || exponent.is_zero() {
            return Err("RSA JWK has zero modulus or exponent".to_string());
        }
        parsed.push(RsaJwk {
            kid: key.get("kid").and_then(Value::as_str).map(str::to_string),
            modulus,
            exponent,
        });
    }
    if parsed.is_empty() {
        return Err("JWKS contains no RSA keys".to_string());
    }
    Ok(parsed)
}

fn verify_rs256_signature(
    key: &RsaJwk,
    signing_input: &[u8],
    signature: &[u8],
) -> Result<(), String> {
    let modulus_len = key.modulus.bit_len().div_ceil(8);
    if signature.is_empty() || signature.len() > modulus_len {
        return Err("signature length is invalid for modulus".to_string());
    }
    let signature_int = BigUint::from_be_bytes(signature);
    if signature_int.cmp(&key.modulus) != Ordering::Less {
        return Err("signature integer is not below modulus".to_string());
    }
    let recovered = mod_pow(&signature_int, &key.exponent, &key.modulus)?;
    let recovered_bytes = recovered.to_be_bytes_padded(modulus_len);

    const DIGEST_INFO_PREFIX: &[u8] = &[
        0x30, 0x31, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01,
        0x05, 0x00, 0x04, 0x20,
    ];
    let digest = Sha256::digest(signing_input);
    let digest_info_len = DIGEST_INFO_PREFIX.len() + digest.len();
    if modulus_len < digest_info_len + 11 {
        return Err("RSA modulus is too small".to_string());
    }
    let padding_len = modulus_len - digest_info_len - 3;
    let mut expected = Vec::with_capacity(modulus_len);
    expected.push(0x00);
    expected.push(0x01);
    expected.extend(std::iter::repeat_n(0xff, padding_len));
    expected.push(0x00);
    expected.extend_from_slice(DIGEST_INFO_PREFIX);
    expected.extend_from_slice(&digest);
    if recovered_bytes.len() != expected.len()
        || !recovered_bytes
            .iter()
            .zip(expected.iter())
            .fold(0u8, |diff, (a, b)| diff | (a ^ b))
            .eq(&0)
    {
        return Err("signature digest mismatch".to_string());
    }
    Ok(())
}

fn mod_pow(base: &BigUint, exponent: &BigUint, modulus: &BigUint) -> Result<BigUint, String> {
    if modulus.is_zero() {
        return Err("modulus is zero".to_string());
    }
    if base.cmp(modulus) != Ordering::Less {
        return Err("base is not below modulus".to_string());
    }
    let mut result = BigUint::from_be_bytes(&[1]);
    let mut base = base.clone();
    for bit_index in 0..exponent.bit_len() {
        if exponent.bit(bit_index) {
            result = result.mul_mod(&base, modulus);
        }
        base = base.mul_mod(&base, modulus);
    }
    Ok(result)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BigUint(Vec<u32>);

impl BigUint {
    fn zero() -> Self {
        Self(Vec::new())
    }

    fn from_be_bytes(bytes: &[u8]) -> Self {
        let mut limbs = Vec::new();
        for (index, byte) in bytes.iter().rev().enumerate() {
            let limb = index / 4;
            if limbs.len() <= limb {
                limbs.push(0);
            }
            limbs[limb] |= u32::from(*byte) << ((index % 4) * 8);
        }
        let mut value = Self(limbs);
        value.trim();
        value
    }

    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    fn bit_len(&self) -> usize {
        match self.0.last() {
            None => 0,
            Some(last) => (self.0.len() - 1) * 32 + (32 - last.leading_zeros() as usize),
        }
    }

    fn bit(&self, index: usize) -> bool {
        let limb = index / 32;
        let offset = index % 32;
        self.0
            .get(limb)
            .is_some_and(|value| (value >> offset) & 1 == 1)
    }

    fn cmp(&self, other: &Self) -> Ordering {
        match self.0.len().cmp(&other.0.len()) {
            Ordering::Equal => {
                for (left, right) in self.0.iter().rev().zip(other.0.iter().rev()) {
                    match left.cmp(right) {
                        Ordering::Equal => continue,
                        other => return other,
                    }
                }
                Ordering::Equal
            }
            other => other,
        }
    }

    fn add(&self, other: &Self) -> Self {
        let len = self.0.len().max(other.0.len());
        let mut limbs = Vec::with_capacity(len + 1);
        let mut carry = 0u64;
        for index in 0..len {
            let left = self.0.get(index).copied().unwrap_or(0) as u64;
            let right = other.0.get(index).copied().unwrap_or(0) as u64;
            let sum = left + right + carry;
            limbs.push(sum as u32);
            carry = sum >> 32;
        }
        if carry != 0 {
            limbs.push(carry as u32);
        }
        let mut value = Self(limbs);
        value.trim();
        value
    }

    fn sub(&self, other: &Self) -> Self {
        debug_assert!(self.cmp(other) != Ordering::Less);
        let mut limbs = Vec::with_capacity(self.0.len());
        let mut borrow = 0i64;
        for (index, limb) in self.0.iter().enumerate() {
            let left = *limb as i64;
            let right = other.0.get(index).copied().unwrap_or(0) as i64;
            let diff = left - right - borrow;
            if diff < 0 {
                limbs.push((diff + (1i64 << 32)) as u32);
                borrow = 1;
            } else {
                limbs.push(diff as u32);
                borrow = 0;
            }
        }
        let mut value = Self(limbs);
        value.trim();
        value
    }

    fn add_mod(&self, other: &Self, modulus: &Self) -> Self {
        let mut sum = self.add(other);
        if sum.cmp(modulus) != Ordering::Less {
            sum = sum.sub(modulus);
        }
        sum
    }

    fn mul_mod(&self, other: &Self, modulus: &Self) -> Self {
        let mut result = Self::zero();
        let mut addend = self.clone();
        for index in 0..other.bit_len() {
            if other.bit(index) {
                result = result.add_mod(&addend, modulus);
            }
            addend = addend.add_mod(&addend, modulus);
        }
        result
    }

    fn to_be_bytes_padded(&self, length: usize) -> Vec<u8> {
        let mut bytes = Vec::new();
        for limb in self.0.iter().rev() {
            bytes.extend_from_slice(&limb.to_be_bytes());
        }
        let first_non_zero = bytes
            .iter()
            .position(|byte| *byte != 0)
            .unwrap_or(bytes.len());
        let bytes = &bytes[first_non_zero..];
        if bytes.len() > length {
            return Vec::new();
        }
        let mut output = vec![0u8; length];
        output[length - bytes.len()..].copy_from_slice(bytes);
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn biguint_arithmetic_and_mod_pow() {
        let modulus = BigUint::from_be_bytes(&[0x01, 0x00, 0x01]);
        let base = BigUint::from_be_bytes(&[0x02]);
        let exponent = BigUint::from_be_bytes(&[0x00, 0x05]);
        assert_eq!(
            mod_pow(&base, &exponent, &modulus).unwrap(),
            BigUint::from_be_bytes(&[32])
        );
        let a = BigUint::from_be_bytes(&[0xff, 0xff, 0xff, 0xff, 0x01]);
        let b = BigUint::from_be_bytes(&[0x01]);
        assert_eq!(
            a.add(&b).to_be_bytes_padded(8),
            vec![0, 0, 0, 0xff, 0xff, 0xff, 0xff, 0x02]
        );
        assert_eq!(
            a.sub(&b).to_be_bytes_padded(5),
            vec![0xff, 0xff, 0xff, 0xff, 0x00]
        );
    }

    const TEST_JWKS: &str = r#"{"keys":[{"kty":"RSA","kid":"test-key","n":"rtvIF9bArlKuFvREEuVcq3Ifs2yR8bm7fTsMuCVWA33jHbJgaoa1cnRtPVmHMo0EL5dM5P-bVVRFTKKIL55PFBmyINDDqHljlqVKtqOPsMPf5TAl6roREum3ZXcw-AgEkhQ4DKkGDHYx-367Qgaa7RScDFMjhM4mF0CrTxXNp8imFMwZavGXWBHq3ZMwPPqPshPHJL_iFtXWWR7rkixOhqisvZE8K2ELtZgF4Rg-MbsgVSUG0aOVracaeFbix5ATe3ZkGi8UQ3Jn9cWz683-qVVY06rvLfNkJbou3LXVGtCa1sI0dxX7uFZBc9RpMKlTYdVw5YuNZLiIHLVwVI7Pbw","e":"AQAB"},{"kty":"RSA","kid":"expired-key","n":"yw4B3s1km5PsTOz6gXAzoMJc5vVhME5Gk6EFh6dQi00UBw1_eJh4fJfursfFQ8flhGvw28Nmgw0lhdvoMeFXLFci9mZeT9IAFik1NjcJgsKj6pH_zKtj_HFZHaZWujxG7f2BrrgDxlCO0Q0jmJA1xBXsNDrgCI-Z9YB-2JvxGZXvhGY7-eemkFrWUH9lwsgUGORNYgs4k_aqTo64OV-oRnnPERPWJhBN6e-8Pt9pEXJBne5QARCNhso64x-F0HrGAluKD8BMZtG_exqsePlIFtusM79ph8ijmZIoP51le7eNigTfFf0BrG7_x3zlyiexE75mfhmWF4JduwgYDVUmjQ","e":"AQAB"}]}"#;
    const VALID_JWT: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6InRlc3Qta2V5In0.eyJzdWIiOiIzMzMzMzMzMy0zMzMzLTMzMzMtMzMzMy0zMzMzMzMzMzMzMzMiLCJpc3MiOiJodHRwczovL2lzc3Vlci50ZXN0IiwiYXVkIjoiZGFkbC1ydW50aW1lIiwiZXhwIjo5OTk5OTk5OTk5LCJpYXQiOjE3MDAwMDAwMDAsImp0aSI6Im9pZGMtanRpLTEifQ.oDAwZF0AR96CJb6n8u6fGxTo0FE3os23lVFI469BdR9SNgX9ohW30xLFz1Woo4e1z9-zgbK7nV-yO5VjHsh-HWZ6-7uTt6l8L2iut881-tT7-Bb0vFtmLBwX1mKMhmMFOjiFPNdUfWs6-KEXsH3S6HAXkvT0MVfC9yo2dy5YcoWzwTFRZ11oU1zH_PKS8DaqXD18d3uDW6sPM2TslVebcjrIQAg-wjkPaSDX78yWrfExpi5_rXTF3l8VjtmCv4yL7EPP6F6RpN74xOdmEPSS2nqcuOT1q6GFuSUe02njnyKAtZ4TrdelznVmaQ2zlaP5B6-NwaEeM7sK-fkdMquV2A";
    const EXPIRED_JWT: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6ImV4cGlyZWQta2V5In0.eyJzdWIiOiIzMzMzMzMzMy0zMzMzLTMzMzMtMzMzMy0zMzMzMzMzMzMzMzMiLCJpc3MiOiJodHRwczovL2lzc3Vlci50ZXN0IiwiYXVkIjoiZGFkbC1ydW50aW1lIiwiZXhwIjoxLCJpYXQiOjF9.M3j_J7LJNwZl4coCYi3E4F2D9lCtWXVeXB1k9c6FBQwv_yOES7VNdmX7CJi2oME7gkCUlVSkb4odbW9u5q8jEvDftETme5VWiBUgjvf_PxyOj1WrMuK-lYxBgobVlDz5bxAb5TTwvqVkmrNC-JQ2m6kuupaQ2fXsHLFsLGIvG7983al88je_l_sfyKQbjBLfqh9CjE0H6QGPNbfdmBnuBQGEsrtk4t5YJQguL-SIZQrZqGpXbpZOoxlww0EiZII-vWsDXEcXpyBSHHVxge1WCNi5nnrQxQbbXvOz-CDdt4_1L-sKVtkj_KPv5TtT2ArKy7Ovwz212aRsMg7mv-E6Cg";

    #[test]
    fn verifies_rs256_jwks_tokens_and_rejects_invalid_claims() {
        let claims = verify_oidc_token(
            VALID_JWT,
            TEST_JWKS,
            Some("https://issuer.test"),
            Some("dadl-runtime"),
        )
        .unwrap();
        assert_eq!(
            claims.actor_id.to_string(),
            "33333333-3333-3333-3333-333333333333"
        );
        assert_eq!(claims.token_id.as_deref(), Some("oidc-jti-1"));
        assert!(verify_oidc_token(VALID_JWT, TEST_JWKS, Some("https://wrong"), None).is_err());
        assert!(verify_oidc_token(VALID_JWT, TEST_JWKS, None, Some("wrong-aud")).is_err());
        assert!(verify_oidc_token(EXPIRED_JWT, TEST_JWKS, None, None).is_err());
        let tampered = format!("{VALID_JWT}x");
        assert!(verify_oidc_token(&tampered, TEST_JWKS, None, None).is_err());
        assert!(verify_rs256_signature(&parse_jwks(TEST_JWKS).unwrap()[0], b"x", b"bad").is_err());
    }
}
