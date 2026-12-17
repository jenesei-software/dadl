# Tasks

## 1. Implementation

- [x] 1.1 Add `SecurityOptions`, `token.rs` (HMAC bearer issue/verify), `RateLimiter`, CORS layer, `ApiError::rate_limited`, `RuntimeError::Config`, and runtime storage/validation of security options; verification: `cargo check -p dadl-runtime` succeeds.
- [x] 1.2 Integrate bearer-token auth precedence in access, dev endpoint gating/wildcard 404, rate-limit middleware, CORS layer, and `dadl-runtime`/`dadl token` CLI flags (`dadl dev` enables dev endpoints); verification: CLI/runtime compile and help shows flags.
- [x] 1.3 Add runtime security tests, update dev_api/runtime_api options, add CLI token test; verification: `cargo test -p dadl-runtime` and `-p dadl-cli` pass.
- [x] 1.4 Run full Rust/PostgreSQL/frontend/CLI regression checks; verification: all pass.

## 2. Documentation

- [x] 2.1 Update `docs/runtime.md` production security/auth/dev flags/CORS/rate limit/429 error/binary flags.
- [x] 2.2 Update `docs/devtools.md` (`dadl token`), `docs/studio.md` (`--dev-endpoints`), README production notes, and `docs/data-engine.md` §9 status.

## 3. Verification

- [x] 3.1 Run quality gate: fmt/clippy/cargo tests with PostgreSQL, CLI token/dev help, frontend tests; verification: all exit `0`.
- [x] 3.2 Run `node scripts/check-change-size.mjs`, schema validation, OpenSpec strict validation, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
