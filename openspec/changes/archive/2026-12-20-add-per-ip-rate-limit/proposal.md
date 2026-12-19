## Why

R-02: runtime rate limiting is a single global token bucket, so one noisy client can
starve all others. Add per-client-IP token buckets (in-process) with proxy-aware key
extraction to make rate limiting usable behind a reverse proxy.

## What Changes

- Add `SecurityOptions.rate_limit_per_ip: bool` (default false); CLI/runtime flag
  `--rate-limit-per-ip` alongside `--rate-limit-rps`.
- Refactor `RateLimiter` to maintain a bounded per-key bucket map when per-IP mode is
  enabled, extracting key from `X-Forwarded-For` first hop, `X-Real-IP`, then
  `ConnectInfo<SocketAddr>`, fallback `"global"`.
- Keep global bucket behavior when flag unset; prune stale buckets to bound memory.
- Serve runtime with `into_make_service_with_connect_info` for peer IP availability;
  add tests for per-IP isolation, global fallback, metrics, docs/roadmap.

## Capabilities

- `dadl-runtime-api` (added): per-client IP rate limiting mode and key extraction.

## Assumptions

- Per-IP deployment behind a proxy trusts forwarding headers from that proxy; public
  direct exposure should not trust spoofable headers, so document proxy setup.
- Distributed/shared rate-limit storage (Redis etc.) remains a future extension; this
  slice implements per-process per-IP isolation.
- Bucket map bounded/pruned (stale >300s, cap 10k entries) to avoid unbounded memory.
