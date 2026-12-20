use crate::error::{ApiError, RuntimeError};
use crate::runtime::Runtime;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderValue, Method};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Mutex;
use std::time::Instant;
use tower_http::cors::{Any, CorsLayer};

/// Runtime HTTP security configuration.
#[derive(Debug, Clone, Default)]
pub struct SecurityOptions {
    /// HMAC secret enabling signed bearer-token authentication for entity endpoints.
    pub token_secret: Option<String>,
    /// Register `/api/dev/*` local developer endpoints (default false).
    pub dev_endpoints: bool,
    /// Optional bearer token required on `/api/dev/*` when dev endpoints are enabled.
    pub dev_token: Option<String>,
    /// Allowed CORS origins; empty disables CORS, `*` allows any origin.
    pub cors_origins: Vec<String>,
    /// Token-bucket rate limit in requests per second; unset/0 disables it.
    pub rate_limit_rps: Option<u32>,
    /// Use independent rate-limit buckets per client IP instead of one global bucket.
    pub rate_limit_per_ip: bool,
    /// Use PostgreSQL-backed shared token buckets instead of process-local buckets.
    pub rate_limit_shared: bool,
    /// Optional PEM certificate chain enabling HTTPS termination on the runtime listener.
    pub tls_cert_pem: Option<std::path::PathBuf>,
    /// Optional PEM PKCS#8 private key corresponding to `tls_cert_pem`.
    pub tls_key_pem: Option<std::path::PathBuf>,
    /// Delete workflow audit entries older than this many days on runtime startup.
    pub audit_retention_days: Option<u32>,
    /// Periodic audit pruning interval in seconds when retention days are configured
    /// (0 keeps startup-only pruning).
    pub audit_retention_interval_seconds: u64,
    /// Access token lifetime in seconds (0 uses the 3600s default).
    pub token_ttl_seconds: u64,
    /// Refresh token lifetime in seconds (0 uses the 86400s default).
    pub refresh_ttl_seconds: u64,
    /// Static list of revoked raw bearer tokens or `jti` values.
    pub revoked_tokens: Vec<String>,
    /// Optional JWKS JSON file enabling OIDC RS256 bearer token verification.
    pub oidc_jwks_file: Option<std::path::PathBuf>,
    /// Optional JWKS URL fetched over HTTP(S) for OIDC verification.
    pub oidc_jwks_url: Option<String>,
    /// Optional OIDC discovery document URL (`/.well-known/openid-configuration`).
    pub oidc_discovery_url: Option<String>,
    /// Remote JWKS cache TTL in seconds (0 disables caching).
    pub oidc_jwks_cache_seconds: u64,
    /// Expected OIDC issuer claim when configured.
    pub oidc_issuer: Option<String>,
    /// Expected OIDC audience claim when configured.
    pub oidc_audience: Option<String>,
    /// Public OIDC client id enabling hosted authorization-code login.
    pub oidc_client_id: Option<String>,
    /// Optional confidential OIDC client secret kept server-side for code exchange.
    pub oidc_client_secret: Option<String>,
    /// Registered OIDC redirect URI returning to the web runtime callback.
    pub oidc_redirect_uri: Option<String>,
    /// Space-separated OIDC scopes (defaults to `openid profile email`).
    pub oidc_scopes: Option<String>,
    /// Explicit OIDC authorization endpoint (otherwise resolved via discovery).
    pub oidc_authorization_endpoint: Option<String>,
    /// Explicit OIDC token endpoint (otherwise resolved via discovery).
    pub oidc_token_endpoint: Option<String>,
}

pub(crate) struct RateLimiter {
    rate: f64,
    capacity: f64,
    per_ip: bool,
    state: Mutex<RateLimiterState>,
}

struct Bucket {
    tokens: f64,
    last: Instant,
}

struct RateLimiterState {
    global: Bucket,
    buckets: HashMap<String, Bucket>,
}

impl RateLimiter {
    pub(crate) fn new(rps: u32, per_ip: bool) -> Self {
        let rate = rps.max(1) as f64;
        let now = Instant::now();
        Self {
            rate,
            capacity: rate,
            per_ip,
            state: Mutex::new(RateLimiterState {
                global: Bucket {
                    tokens: rate,
                    last: now,
                },
                buckets: HashMap::new(),
            }),
        }
    }

    pub(crate) fn allow(&self, key: Option<&str>) -> bool {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let now = Instant::now();
        if self.per_ip {
            if state.buckets.len() >= 10_000 {
                state
                    .buckets
                    .retain(|_, bucket| now.duration_since(bucket.last).as_secs_f64() < 300.0);
            }
            let key = key.unwrap_or("global").to_string();
            let bucket = state.buckets.entry(key).or_insert_with(|| Bucket {
                tokens: self.capacity,
                last: now,
            });
            allow_bucket(bucket, self.rate, self.capacity, now)
        } else {
            allow_bucket(&mut state.global, self.rate, self.capacity, now)
        }
    }
}

fn allow_bucket(bucket: &mut Bucket, rate: f64, capacity: f64, now: Instant) -> bool {
    let elapsed = now.duration_since(bucket.last).as_secs_f64();
    bucket.last = now;
    bucket.tokens = (bucket.tokens + elapsed * rate).min(capacity);
    if bucket.tokens >= 1.0 {
        bucket.tokens -= 1.0;
        true
    } else {
        false
    }
}

pub(crate) async fn dev_auth_middleware(
    State(runtime): State<Runtime>,
    request: Request,
    next: Next,
) -> Response {
    if let Some(expected) = &runtime.inner.security.dev_token {
        let provided = request
            .headers()
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "));
        let authorized = provided.is_some_and(|token| constant_time_eq(token, expected));
        if !authorized {
            return ApiError::unauthenticated("dev endpoint requires a valid bearer token")
                .into_response();
        }
    }
    next.run(request).await
}

fn constant_time_eq(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    let mut difference = left.len() ^ right.len();
    let max = left.len().max(right.len());
    for index in 0..max {
        let a = left.get(index).copied().unwrap_or(0);
        let b = right.get(index).copied().unwrap_or(0);
        difference |= usize::from(a ^ b);
    }
    difference == 0
}

fn client_rate_key(request: &Request) -> Option<String> {
    if let Some(value) = request
        .headers()
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        && let Some(first) = value
            .split(',')
            .map(str::trim)
            .find(|candidate| !candidate.is_empty())
    {
        return Some(first.to_string());
    }
    if let Some(value) = request
        .headers()
        .get("x-real-ip")
        .and_then(|value| value.to_str().ok())
    {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(address)| address.ip().to_string())
}

pub(crate) fn validate_cors_origins(origins: &[String]) -> Result<(), RuntimeError> {
    for origin in origins {
        if origin == "*" {
            continue;
        }
        if !(origin.starts_with("http://") || origin.starts_with("https://")) {
            return Err(RuntimeError::Config(format!(
                "invalid CORS origin `{origin}`: expected http:// or https:// origin"
            )));
        }
        if origin.chars().any(char::is_whitespace) {
            return Err(RuntimeError::Config(format!(
                "invalid CORS origin `{origin}`: must not contain whitespace"
            )));
        }
        HeaderValue::from_str(origin).map_err(|error| {
            RuntimeError::Config(format!("invalid CORS origin `{origin}`: {error}"))
        })?;
    }
    Ok(())
}

pub(crate) fn cors_layer(origins: &[String]) -> Option<CorsLayer> {
    if origins.is_empty() {
        return None;
    }
    let layer = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers(Any);
    if origins.iter().any(|origin| origin == "*") {
        Some(layer.allow_origin(Any))
    } else {
        let values: Vec<HeaderValue> = origins
            .iter()
            .filter_map(|origin| HeaderValue::from_str(origin).ok())
            .collect();
        Some(layer.allow_origin(values))
    }
}

pub(crate) async fn metrics_middleware(
    State(runtime): State<Runtime>,
    request: Request,
    next: Next,
) -> Response {
    let started = Instant::now();
    let response = next.run(request).await;
    runtime
        .inner
        .metrics
        .record_request(response.status().as_u16(), started.elapsed());
    response
}

pub(crate) async fn rate_limit_middleware(
    State(runtime): State<Runtime>,
    request: Request,
    next: Next,
) -> Response {
    if request.uri().path() == "/metrics" {
        return next.run(request).await;
    }
    if let Some(rps) = runtime.inner.security.rate_limit_rps.filter(|rps| *rps > 0) {
        let key = if runtime.inner.security.rate_limit_per_ip {
            client_rate_key(&request)
        } else {
            None
        };
        if runtime.inner.security.rate_limit_shared {
            let bucket = key.clone().unwrap_or_else(|| "global".to_string());
            let result = {
                let mut lease = runtime.storage_lease().await;
                lease
                    .as_port()
                    .take_rate_limit(&bucket, f64::from(rps), f64::from(rps))
                    .await
            };
            match result {
                Ok(Some(true)) => {}
                Ok(Some(false)) => {
                    runtime.inner.metrics.record_rate_limited();
                    return ApiError::rate_limited("rate limit exceeded").into_response();
                }
                Ok(None) => {
                    if let Some(limiter) = &runtime.inner.rate_limiter
                        && !limiter.allow(key.as_deref())
                    {
                        runtime.inner.metrics.record_rate_limited();
                        return ApiError::rate_limited("rate limit exceeded").into_response();
                    }
                }
                Err(error) => return ApiError::from_data_error(error).into_response(),
            }
        } else if let Some(limiter) = &runtime.inner.rate_limiter
            && !limiter.allow(key.as_deref())
        {
            runtime.inner.metrics.record_rate_limited();
            return ApiError::rate_limited("rate limit exceeded").into_response();
        }
    }
    next.run(request).await
}
