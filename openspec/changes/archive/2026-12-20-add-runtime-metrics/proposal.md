## Why

R-05: runtime currently offers only startup errors/logs with no backend metrics.
Operators need a lightweight, dependency-free observability endpoint covering HTTP
traffic, errors, latency, and rate-limit rejections.

## What Changes

- Add runtime metrics collector (`AtomicU64` counters) rendered as Prometheus text on
  `GET /metrics` (`text/plain; version=0.0.4; charset=utf-8`):
  - `dadl_http_requests_total`;
  - `dadl_http_errors_total` (status >=400);
  - `dadl_http_request_duration_seconds_sum`/`_count`;
  - `dadl_rate_limited_requests_total`;
  - `dadl_build_info{kernel_version="0.1.0"} 1`.
- Add metrics middleware around rate limiting; exempt `/metrics` from rate limiting so
  scrape remains available; API/static web precedence keeps `/metrics` on API router.
- Add tests/docs/roadmap update.

## Capabilities

- `dadl-runtime-api` (added): runtime HTTP metrics endpoint and counters.

## Assumptions

- Metrics are per-runtime-process in-memory counters (reset on restart; no external
  Prometheus client dependency).
- `/metrics` is unauthenticated like `/health`/`/api/model` (deployment should firewall
  as appropriate) and not rate-limited.
- Observability covers HTTP/rate-limit counters now; pool/query-level metrics remain
  future refinements if needed.
