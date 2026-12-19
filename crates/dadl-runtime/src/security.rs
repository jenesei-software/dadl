use crate::error::{ApiError, RuntimeError};
use crate::runtime::Runtime;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, Method};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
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
    /// Allowed CORS origins; empty disables CORS, `*` allows any origin.
    pub cors_origins: Vec<String>,
    /// Global token-bucket rate limit in requests per second; unset/0 disables it.
    pub rate_limit_rps: Option<u32>,
}

pub(crate) struct RateLimiter {
    rate: f64,
    capacity: f64,
    state: Mutex<RateLimiterState>,
}

struct RateLimiterState {
    tokens: f64,
    last: Instant,
}

impl RateLimiter {
    pub(crate) fn new(rps: u32) -> Self {
        let rate = rps.max(1) as f64;
        Self {
            rate,
            capacity: rate,
            state: Mutex::new(RateLimiterState {
                tokens: rate,
                last: Instant::now(),
            }),
        }
    }

    pub(crate) fn allow(&self) -> bool {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let now = Instant::now();
        let elapsed = now.duration_since(state.last).as_secs_f64();
        state.last = now;
        state.tokens = (state.tokens + elapsed * self.rate).min(self.capacity);
        if state.tokens >= 1.0 {
            state.tokens -= 1.0;
            true
        } else {
            false
        }
    }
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
    if let Some(limiter) = &runtime.inner.rate_limiter
        && !limiter.allow()
    {
        runtime.inner.metrics.record_rate_limited();
        return ApiError::rate_limited("rate limit exceeded").into_response();
    }
    next.run(request).await
}
