//! Lightweight in-process runtime metrics rendered as Prometheus text.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

#[derive(Debug, Default)]
pub(crate) struct Metrics {
    requests_total: AtomicU64,
    errors_total: AtomicU64,
    rate_limited_total: AtomicU64,
    duration_nanos_total: AtomicU64,
}

impl Metrics {
    pub(crate) fn record_request(&self, status: u16, duration: Duration) {
        self.requests_total.fetch_add(1, Ordering::Relaxed);
        if status >= 400 {
            self.errors_total.fetch_add(1, Ordering::Relaxed);
        }
        let nanos = duration.as_nanos().min(u64::MAX as u128) as u64;
        self.duration_nanos_total
            .fetch_add(nanos, Ordering::Relaxed);
    }

    pub(crate) fn record_rate_limited(&self) {
        self.rate_limited_total.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn render(&self) -> String {
        let requests = self.requests_total.load(Ordering::Relaxed);
        let errors = self.errors_total.load(Ordering::Relaxed);
        let rate_limited = self.rate_limited_total.load(Ordering::Relaxed);
        let duration_seconds =
            self.duration_nanos_total.load(Ordering::Relaxed) as f64 / 1_000_000_000.0;
        format!(
            "# HELP dadl_http_requests_total Total HTTP requests handled\n\
             # TYPE dadl_http_requests_total counter\n\
             dadl_http_requests_total {requests}\n\
             # HELP dadl_http_errors_total Total HTTP responses with status >= 400\n\
             # TYPE dadl_http_errors_total counter\n\
             dadl_http_errors_total {errors}\n\
             # HELP dadl_http_request_duration_seconds_sum Total HTTP request duration in seconds\n\
             # TYPE dadl_http_request_duration_seconds_sum counter\n\
             dadl_http_request_duration_seconds_sum {duration_seconds:.6}\n\
             # HELP dadl_http_request_duration_seconds_count Total measured HTTP requests\n\
             # TYPE dadl_http_request_duration_seconds_count counter\n\
             dadl_http_request_duration_seconds_count {requests}\n\
             # HELP dadl_rate_limited_requests_total Total requests rejected by rate limiting\n\
             # TYPE dadl_rate_limited_requests_total counter\n\
             dadl_rate_limited_requests_total {rate_limited}\n\
             # HELP dadl_build_info Runtime build information\n\
             # TYPE dadl_build_info gauge\n\
             dadl_build_info{{runtime_version=\"{}\"}} 1\n",
            env!("CARGO_PKG_VERSION")
        )
    }
}
