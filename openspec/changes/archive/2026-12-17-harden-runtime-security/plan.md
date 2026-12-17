# Plan

## Approach

1. **Security options and token module** (`crates/dadl-runtime/src/security.rs`,
   `token.rs`, `runtime.rs`, `error.rs`, `lib.rs`):
   - add `SecurityOptions { token_secret, dev_endpoints, cors_origins,
     rate_limit_rps }` + `Default`; add `security: SecurityOptions` to
     `RuntimeOptions`.
   - add `RuntimeError::Config(String)`; validate CORS origin `HeaderValue`s in
     `Runtime::new`, build optional `RateLimiter` in `RuntimeInner`.
   - implement base64url encode/decode, HMAC-SHA256 with `sha2`, token payload
     `sub`/`iat`/`exp`; `pub fn issue_actor_token(...) -> Result<String,
     RuntimeError>`; `verify_actor_token(secret, token) -> Result<Uuid,String>`.
   - add `RateLimiter::allow` and `rate_limit_middleware`; `cors_layer` builder;
     `ApiError::rate_limited` (429, `RATE_LIMITED`).
2. **Access/auth integration** (`access.rs`):
   - when token secret set: require `Authorization: Bearer`, verify token -> actor_id
     (no X-DADL-Actor fallback); if model permissions none return Ok(None) after auth;
     if permissions present resolve actor/role from storage by actor_id and check
     policy.
   - when token secret absent: existing X-DADL-Actor + open model behavior.
3. **Router/middleware/dev gating** (`api.rs`, `dev.rs`):
   - conditionally register `/api/dev/*` routes when `dev_endpoints`; else catch-all
     `/api/dev/{*path}` -> 404 NOT_FOUND.
   - apply rate-limit middleware and optional CORS layer to API router.
   - `dev::disabled` handler.
4. **CLI**:
   - `dadl-runtime` flags `--token-secret` (env fallback `DADL_AUTH_SECRET`),
     `--dev-endpoints`, repeated `--cors-origin` (env `DADL_CORS_ORIGINS` comma list),
     `--rate-limit-rps`; pass `SecurityOptions` into `RuntimeOptions`.
   - `dadl-cli`: `dadl token --actor <uuid> [--secret <secret|env>] [--ttl-seconds
     default 3600]` prints token; `dadl dev` sets `dev_endpoints: true`.
   - update RuntimeOptions literals in main/tests (`security: Default::default()`).
5. **Tests**:
   - `crates/dadl-runtime/tests/security_api.rs`: shared seeded permissions runtime
     helper; token auth success; tampered/wrong-secret/expired/malformed/missing and
     X-DADL-Actor-only rejection; `/api/dev/templates` 404 when disabled; CORS
     allowed/unlisted/preflight + invalid origin startup error; rate limit first 200
     second 429 RATE_LIMITED; minimal open model requires token when secret set.
   - update `dev_api.rs` RuntimeOptions to enable dev endpoints.
   - CLI `devtools_cli.rs`: `dadl token` issues signed token (stdout parseable,
     correct prefix/parts), maybe env secret.
6. **Docs**:
   - `docs/runtime.md`: production security section (bearer tokens + `dadl token` +
     example curl, dev endpoints flag default off, CORS/rate limit, error table 429,
     binary flags).
   - `docs/devtools.md`: `dadl token` command.
   - `docs/studio.md`: manual runtime command adds `--dev-endpoints`; note `dadl dev
     --ui studio` enables automatically.
   - `README.md`: production hardening flags/notes; `docs/data-engine.md` §9 update.

## Affected files and modules

- `crates/dadl-runtime/src/{lib,runtime,access,api,dev,error,security,token}.rs`
- `crates/dadl-runtime/tests/{security_api,dev_api,runtime_api}.rs`
- `crates/dadl-cli/src/main.rs`, `crates/dadl-cli/tests/devtools_cli.rs`
- `docs/runtime.md`, `docs/devtools.md`, `docs/studio.md`, `docs/data-engine.md`,
  `README.md`

## Documentation impact

- `docs/runtime.md`: security/auth/dev/CORS/rate limit/flags/429 error.
- `docs/devtools.md`: `dadl token`.
- `docs/studio.md`: dev endpoint flag note/manual command.
- `README.md`, `docs/data-engine.md`: production-hardening status/usage.

## Decisions and alternatives

- **Custom HMAC bearer token via sha2** -> satisfies signed-token requirement without
  new crypto deps; standard JWT/OIDC interop deferred.
- **Secure-by-default dev endpoints off** -> `dadl-runtime` production default safe;
  Studio dev flow via `dadl dev` or explicit `--dev-endpoints`.
- **Global in-memory rate limiter** -> lightweight abuse control with deterministic
  tests; per-IP/distributed deferred.
- **CORS allowlist exact origins** -> avoids wildcard credentials issues; `*`
  supported explicitly.

## Compatibility, risks, and rollback

- **Compatibility:** default SecurityOptions keep existing behavior except dev
  endpoints become opt-in (updated dev tests and `dadl dev`/docs); X-DADL-Actor flow
  unchanged when token secret not set.
- **Risk: token secret leakage/logging** -> secret only read from arg/env and never
  printed; tokens printed only by explicit `dadl token`.
- **Risk: auth bypass** -> token mode ignores X-DADL-Actor; tests assert 401; constant
  time byte compare for signature.
- **Risk: rate limiter false 429** -> disabled by default, configurable; token bucket
  test uses rps=1.
- **Rollback:** remove security options/token/middleware/routes/CLI flags and docs;
  behavior returns to prior runtime state.

## Open assumptions

- `clarify.md` records token format, auth precedence, dev gate, CORS/rate limit
  semantics, CLI flags/tests, and deferrals.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL`
- `cargo test -p dadl-runtime --test security_api`
- `cargo test -p dadl-cli`
- `pnpm --dir apps/web-runtime test`; `pnpm --dir apps/studio test`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
