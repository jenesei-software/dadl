//! Lightweight in-process runtime metrics rendered as Prometheus text.

use dadl_data::PoolStats;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

const ENTITY_OPERATIONS: [&str; 6] = ["create", "read", "update", "delete", "list", "query"];

#[derive(Debug)]
pub(crate) struct Metrics {
    requests_total: AtomicU64,
    errors_total: AtomicU64,
    rate_limited_total: AtomicU64,
    duration_nanos_total: AtomicU64,
    entity_operation_ok: [AtomicU64; 6],
    entity_operation_error: [AtomicU64; 6],
    policy_decisions: Mutex<BTreeMap<(String, String, String), u64>>,
}

impl Default for Metrics {
    fn default() -> Self {
        Self {
            requests_total: AtomicU64::new(0),
            errors_total: AtomicU64::new(0),
            rate_limited_total: AtomicU64::new(0),
            duration_nanos_total: AtomicU64::new(0),
            entity_operation_ok: std::array::from_fn(|_| AtomicU64::new(0)),
            entity_operation_error: std::array::from_fn(|_| AtomicU64::new(0)),
            policy_decisions: Mutex::new(BTreeMap::new()),
        }
    }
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

    pub(crate) fn record_entity_operation(&self, operation: &str, success: bool) {
        let Some(index) = ENTITY_OPERATIONS
            .iter()
            .position(|candidate| *candidate == operation)
        else {
            return;
        };
        let counters = if success {
            &self.entity_operation_ok
        } else {
            &self.entity_operation_error
        };
        counters[index].fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn record_policy_decision(&self, entity: &str, action: &str, result: &str) {
        let mut counters = self
            .policy_decisions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *counters
            .entry((entity.to_string(), action.to_string(), result.to_string()))
            .or_insert(0) += 1;
    }

    pub(crate) fn render(&self, pool: Option<PoolStats>) -> String {
        let requests = self.requests_total.load(Ordering::Relaxed);
        let errors = self.errors_total.load(Ordering::Relaxed);
        let rate_limited = self.rate_limited_total.load(Ordering::Relaxed);
        let duration_seconds =
            self.duration_nanos_total.load(Ordering::Relaxed) as f64 / 1_000_000_000.0;
        let mut output = format!(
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
             # HELP dadl_entity_operations_total Total entity storage operations by outcome\n\
             # TYPE dadl_entity_operations_total counter\n"
        );
        for (index, operation) in ENTITY_OPERATIONS.iter().enumerate() {
            output.push_str(&format!(
                "dadl_entity_operations_total{{operation=\"{operation}\",result=\"ok\"}} {}\n",
                self.entity_operation_ok[index].load(Ordering::Relaxed)
            ));
            output.push_str(&format!(
                "dadl_entity_operations_total{{operation=\"{operation}\",result=\"error\"}} {}\n",
                self.entity_operation_error[index].load(Ordering::Relaxed)
            ));
        }
        output.push_str(
            "# HELP dadl_policy_decisions_total Permission authorization decisions by entity/action/outcome\n\
             # TYPE dadl_policy_decisions_total counter\n",
        );
        {
            let counters = self
                .policy_decisions
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            for ((entity, action, result), count) in counters.iter() {
                let entity = entity.replace('\\', "\\\\").replace('"', "\\\"");
                let action = action.replace('\\', "\\\\").replace('"', "\\\"");
                output.push_str(&format!(
                    "dadl_policy_decisions_total{{entity=\"{entity}\",action=\"{action}\",result=\"{result}\"}} {count}\n"
                ));
            }
        }
        let pool = pool.unwrap_or_default();
        let in_use = pool.size.saturating_sub(pool.available);
        output.push_str(&format!(
            "# HELP dadl_storage_pool_connections Storage pool connection counts\n\
             # TYPE dadl_storage_pool_connections gauge\n\
             dadl_storage_pool_connections{{state=\"available\"}} {}\n\
             dadl_storage_pool_connections{{state=\"in_use\"}} {in_use}\n\
             dadl_storage_pool_connections{{state=\"max\"}} {}\n\
             # HELP dadl_storage_pool_waiting_requests Requests waiting for a pooled connection\n\
             # TYPE dadl_storage_pool_waiting_requests gauge\n\
             dadl_storage_pool_waiting_requests {}\n\
             # HELP dadl_build_info Runtime build information\n\
             # TYPE dadl_build_info gauge\n\
             dadl_build_info{{runtime_version=\"{}\"}} 1\n",
            pool.available,
            pool.max_size,
            pool.waiting,
            env!("CARGO_PKG_VERSION")
        ));
        output
    }
}
