## ADDED Requirements

### Requirement: Runtime HTTP observability metrics

The runtime SHALL expose `GET /metrics` returning Prometheus text
(`text/plain; version=0.0.4`) with per-process counters for total HTTP requests,
responses with status >=400, total request duration seconds/count, rate-limited
requests, and build info. Metrics MUST update for handled/rate-limited requests and
`/metrics` MUST remain available without rate limiting and take precedence over static
web fallback.

#### Scenario: Metrics endpoint reports request counters

- **WHEN** requests are sent to `/health` and an unknown path and then `GET /metrics` runs
- **THEN** response is Prometheus text with `dadl_http_requests_total`, `dadl_http_errors_total`, duration sum/count, and build info values reflecting prior requests

#### Scenario: Rate-limited requests are counted and metrics remains scrapeable

- **WHEN** a rate-limited runtime rejects a request with 429 and `GET /metrics` is requested
- **THEN** `dadl_rate_limited_requests_total` increments and `/metrics` still returns 200 despite exhausted rate-limit tokens
