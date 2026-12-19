# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-runtime/src/security.rs, crates/dadl-runtime/src/runtime.rs, crates/dadl-runtime/src/main.rs, crates/dadl-runtime/tests/security_api.rs, docs/runtime.md, docs/roadmap.md

Planning fingerprint: `sha256:4b66bd365bed85e831b4fc893e7b063cd7de8c5e97ba99fa044e7a53fd3e706a`

Implementation fingerprint: `sha256:7ad70d0eb23f8bac51b3116e5a6aee5832b518f345a531f17699c82683428bf0`

## Acceptance criteria

- [x] `SecurityOptions.rate_limit_per_ip` / `--rate-limit-per-ip` enables per-client token buckets with proxy/peer key extraction, bounded/pruned buckets, and preserves global bucket when disabled - evidence: RateLimiter per-IP HashMap/prune, key extraction XFF/X-Real-IP/ConnectInfo; runtime flag; existing global test passes.
- [x] Runtime serves with ConnectInfo for peer IP availability - evidence: `runtime::serve` and runtime binary use `into_make_service_with_connect_info::<SocketAddr>()`; compiled and tests pass.
- [x] Per-IP isolation test verifies same IP 429 while another IP succeeds and metrics count rejects - evidence: `per_ip_rate_limit_isolates_clients` passes (200/429/200, rate_limited=1).
- [x] Docs/roadmap updated; fmt/clippy/tests/website build/OpenSpec checks pass - evidence: checks below.

## OpenSpec scenarios

### dadl-runtime-api

- [x] Per-client IP rate limiting mode / Per-IP buckets isolate clients - evidence: `per_ip_rate_limit_isolates_clients` test.
- [x] Per-client IP rate limiting mode / Global mode remains compatible - evidence: existing `rate_limit_returns_structured_429` and metrics tests pass with default `rate_limit_per_ip: false`.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (security_api 8 tests incl. per-IP isolation)
- `pnpm --dir apps/website test`: 13 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-per-ip-rate-limit --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. Distributed/shared rates across multiple runtime processes and HTTP TLS termination remain future extensions; per-IP in-process limiting is implemented and documented.

## Residual gaps

- Distributed limiter storage and in-process TLS termination remain backlog follow-ups; other backlog items remain.
