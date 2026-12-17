# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Token format** -> decision: compact `dadl1.<base64url(payload-json)>.<base64url(hmac-sha256)>`; payload `{"sub":"<uuid>","iat":unix,"exp":unix?}`; HMAC-SHA256 implemented with existing `sha2` crate; base64url no padding; verify signature constant-time-ish byte compare, `sub` UUID, `exp` present must be `> now` (exp <= now rejected); secret non-empty.
- **Token issuing** -> decision: public `dadl_runtime::issue_actor_token(secret, Uuid, Option<u64> ttl)` helper; CLI `dadl token --actor <uuid> [--secret <secret|env DADL_AUTH_SECRET>] [--ttl-seconds <u64 default 3600>]` prints raw token; TTL 0 issues immediately expired token.
- **Auth precedence** -> decision: `SecurityOptions.token_secret` Some -> entity endpoints require Bearer token even if model has no permissions; `X-DADL-Actor` ignored (cannot bypass); token subject resolved through permissions user/role records when permissions exist; `/health` and `/api/model` open; no secret -> existing actor-header/open-model behavior unchanged.
- **Dev endpoint gating** -> decision: `SecurityOptions.dev_endpoints` default false; CLI `--dev-endpoints` enables; `dadl dev` sets true (Studio needs dev API); disabled adds catch-all `/api/dev/{*path}` returning 404 NOT_FOUND JSON; dev_api tests opt in.
- **CORS** -> decision: `SecurityOptions.cors_origins` Vec<String>; non-empty adds tower-http CorsLayer with methods GET/POST/PATCH/DELETE/OPTIONS, allow headers Any, no credentials; origins exact HeaderValue list or `*` Any; invalid origin strings fail Runtime::new with RuntimeError::Config.
- **Rate limiting** -> decision: global per-runtime token bucket using std::sync::Mutex; rate=rps, capacity=rps (min 1), refill elapsed*rate; middleware before handlers; over limit 429 `RATE_LIMITED` JSON `{error:{code,message}}`; `rate_limit_rps=Some(0)` treated disabled; none disabled.
- **CLI runtime flags/env** -> decision: `--token-secret` fallback env `DADL_AUTH_SECRET`, `--dev-endpoints`, repeated `--cors-origin` fallback env `DADL_CORS_ORIGINS` comma-separated, `--rate-limit-rps`; RuntimeOptions literal updated in main/tests.
- **Tests** -> decision: new `crates/dadl-runtime/tests/security_api.rs` covers token success/tamper/wrong secret/expired/header-bypass, dev endpoints 404 disabled (dev_api enables), CORS listed/unlisted/OPTIONS preflight and invalid origin startup error, rate limit 429; CLI token test; update dev_api RuntimeOptions; update runtime_api RuntimeOptions literal.
- **Out of scope** -> decision: OIDC/JWKS/full JWT library interop, refresh/revocation, login UI, TLS termination, per-IP/Redis rate limiting, Postgres pooling/TLS/OpenAPI follow-ups.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| OIDC/JWKS & revocation | Enterprise identity | Custom HMAC bearer tokens + shared secret in this slice | architect |
| Per-IP/distributed rate limit | Abuse protection scale | Global in-memory bucket | architect |
| Postgres pooling/TLS | DB resilience | Separate follow-up | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
