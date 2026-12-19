# Plan

## Approach

1. Add `Metrics` module and `RuntimeInner.metrics`.
2. Add `metrics_middleware`, call from router around rate limiter; record rate-limited
   rejects; skip `/metrics` in rate-limit middleware.
3. Add `/metrics` route/handler with Prometheus content type.
4. Add tests in `security_api.rs`; update `docs/runtime.md`, `docs/roadmap.md`.

## Affected files

- `crates/dadl-runtime/src/lib.rs`, `metrics.rs` (new), `runtime.rs`, `api.rs`,
  `security.rs`
- `crates/dadl-runtime/tests/security_api.rs`
- `docs/runtime.md`, `docs/roadmap.md`

## Documentation impact

- `docs/runtime.md`: metrics endpoint, counters, rate-limit exemption, security notes.
- `docs/roadmap.md`: mark R-05 done.

## Decisions and alternatives

- In-process atomics/Prometheus text avoids adding external metrics SDK/dependency.
- `/metrics` exempt from rate limiting ensures scrape works under load; open endpoint
  documented.
- Middleware wraps rate limiter so both done requests and rejected 429s are counted.

## Compatibility, risks, rollback

- Additive endpoint/middleware; existing API behavior unchanged except `/metrics`
  bypasses rate limiter (new route).
- Counters reset on process restart (documented).
- Rollback: remove module/middleware/route/tests/docs.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `pnpm --dir apps/website test` and build
- OpenSpec/SDD checks
