# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Limiter** -> decision: extend `RateLimiter` with `per_ip: bool`, state `{global: Bucket, buckets: HashMap<String, Bucket>}`; `allow(&self, key: Option<&str>)`; when per_ip use key.unwrap_or("global"), prune entries older than 300s when map > 10_000, insert new bucket with capacity; otherwise use global bucket. `Bucket { tokens, last }` with existing refill logic.
- **Key extraction** -> decision: helper `client_rate_key(request) -> Option<String>`: `X-Forwarded-For` first comma-separated non-empty trimmed value, then `X-Real-IP` trimmed, then `request.extensions().get::<ConnectInfo<SocketAddr>>().0.ip().to_string()`, else None. Rate middleware passes key only in per-IP mode.
- **Config** -> decision: `SecurityOptions.rate_limit_per_ip: bool` default false; runtime binary arg `--rate-limit-per-ip`; `Runtime::new` passes to `RateLimiter::new(rps, per_ip)`. Update runtime main SecurityOptions literal; `serve`/runtime main use `app.into_make_service_with_connect_info::<std::net::SocketAddr>()` so ConnectInfo available (tests oneshot unaffected). CLI dev uses default false.
- **Server** -> decision: runtime::serve and runtime main serve with connect info; confirm axum Router method compiles.
- **Docs/tests** -> decision: add security_api test with `rate_limit_per_ip: true`, rate_limit_rps 1: request with XFF 203.0.113.1 -> 200, same -> 429, XFF 203.0.113.2 -> 200, metrics rate-limited=1; existing global rate-limit test passes. Update docs/runtime.md and roadmap R-02 (per-IP done; distributed store note).

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Distributed shared limiter (Redis) | multi-instance rate limiting | Out of scope; in-process per-IP implemented | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
