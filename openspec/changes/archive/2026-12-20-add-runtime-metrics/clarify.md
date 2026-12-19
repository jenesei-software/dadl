# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Collector** -> decision: new `crates/dadl-runtime/src/metrics.rs` with `Metrics` (AtomicU64 requests_total/errors_total/rate_limited_total/duration_nanos_total), `record_request(status, duration)`, `record_rate_limited()`, `render()` Prometheus lines; store in `RuntimeInner.metrics`.
- **Middleware** -> decision: add `metrics_middleware` wrapping `rate_limit_middleware` (router `.layer(rate_limit...)` then `.layer(metrics...)`); metrics middleware records status/duration after next; rate-limiter increments `record_rate_limited()` on reject; rate-limit middleware skips `/metrics` path.
- **Endpoint** -> decision: route `GET /metrics` in API router before static/web fallback, returns `(StatusCode::OK, [(CONTENT_TYPE, "text/plain; version=0.0.4; charset=utf-8")], body)` body from `runtime.inner.metrics.render()`; open/unauthenticated like `/health`.
- **Tests/docs** -> decision: add tests in security_api.rs: basic counters via `/health` 200 + `/missing` 404 then `/metrics` asserts text/counters/errors/duration/build_info; rate-limit runtime `/health` 200, `/api/model` 429, then `/metrics` 200 with rate-limited=1/requests=2/errors=1. Update docs/runtime.md observability section + roadmap R-05 done.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Storage pool/query-specific metrics | Deeper observability | Follow-up refinement; HTTP/duration/error/rate-limit covered | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
