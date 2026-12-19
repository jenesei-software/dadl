# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-runtime/src/lib.rs, crates/dadl-runtime/src/metrics.rs, crates/dadl-runtime/src/runtime.rs, crates/dadl-runtime/src/api.rs, crates/dadl-runtime/src/security.rs, crates/dadl-runtime/tests/security_api.rs, docs/runtime.md, docs/roadmap.md

Planning fingerprint: `sha256:b7daf83ac61e0878d31a4b02f7fb23a5fb46f41dcaec5e5b6ffde329c40c8487`

Implementation fingerprint: `sha256:91aaaea10c2785de832911ff8e817d4561157dd9a498342206307761b70c5236`

## Acceptance criteria

- [x] `GET /metrics` returns Prometheus text (`text/plain; version=0.0.4`) with request/error/duration/rate-limit/build-info counters - evidence: `Metrics::render`; handler response content-type; security_api metrics tests assert metric values.
- [x] Metrics middleware counts handled and rate-limited requests; `/metrics` remains scrapeable despite exhausted rate-limit tokens - evidence: metrics middleware wraps rate limiter; rate limiter records `rate_limited_total` and skips `/metrics`; `metrics_counts_rate_limited_requests_and_stays_scrapeable` passes (200 metrics after 429).
- [x] `/metrics` takes precedence over static web fallback (API router route) - evidence: route added to API router; existing web hosting/API precedence tests pass.
- [x] Docs/roadmap updated; fmt/clippy/tests/website build/OpenSpec checks pass - evidence: checks below.

## OpenSpec scenarios

### dadl-runtime-api

- [x] Runtime HTTP observability metrics / Metrics endpoint reports request counters - evidence: `metrics_endpoint_reports_request_counters` sends `/health` 200 + `/missing-route` 404 then asserts requests=2, errors=1, duration count=2, rate_limited=0, build_info.
- [x] Runtime HTTP observability metrics / Rate-limited requests are counted and metrics remains scrapeable - evidence: test with rate_limit_rps=1 gets 200 then 429, `/metrics` 200 with rate_limited=1, requests=2, errors=1.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (security_api 7 tests incl. 2 metrics tests, all runtime/workspace suites)
- `pnpm --dir apps/website test`: 13 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-runtime-metrics --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. Build info label uses `runtime_version` (crate version) instead of kernel version; metrics are per-process in-memory counters reset on restart.

## Residual gaps

- Pool/query-specific metrics are optional future refinements; HTTP/rate-limit observability is implemented.
