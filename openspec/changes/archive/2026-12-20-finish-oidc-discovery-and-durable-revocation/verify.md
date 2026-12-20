# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-runtime/Cargo.toml, crates/dadl-runtime/src/{oidc,access,api,runtime,security,main}.rs, crates/dadl-runtime/tests/security_api.rs, crates/dadl-data/src/{port,lib,memory}.rs, crates/dadl-data-postgres/src/storage.rs, crates/dadl-data-postgres/tests/postgres_conformance.rs, docs/{runtime,roadmap}.md

Planning fingerprint: `sha256:33db93eba7281f2eb3dd913b94f1c2f7d358a24943304a9685e8c6b4ace7971d`

Implementation fingerprint: `sha256:b02c9e8a91d41eb8911f9abd4c0f8bcd42726926c4ce97d1dd3e5ac83aceb3ec`

## Acceptance criteria

- [x] Remote OIDC discovery + JWKS fetch/caching/forced-refresh retry and URL config validation - evidence: `oidc_discovery_and_jwks_url_fetch_is_cached` serves discovery/JWKS on local HTTP: two valid requests -> 200 with request count 2 (cached), invalid token -> 401 and count 4 (forced refresh), malformed ftp discovery URL -> startup Config error.
- [x] Durable storage-backed revocation persisted through memory/PostgreSQL and checked on auth/refresh/revoke - evidence: `durable_revocation_survives_runtime_restart` revokes via API then new runtime sharing storage rejects token 401; `postgres_revoked_tokens_persist_across_reconnect` reconnect checks hash/jti; PostgreSQL bootstrap table list updated.
- [x] Docs/roadmap updated - evidence: docs/runtime.md OIDC URL/cache flags, durable revocation behavior, limitations; docs/roadmap.md R-01 note.

## OpenSpec scenarios

### dadl-runtime-security

- [x] Remote OIDC discovery and cached JWKS / Discovery and JWKS fetch are cached - evidence: local HTTP request counter 2 after two authorized requests.
- [x] Remote OIDC discovery and cached JWKS / Key rotation refresh and bad config - evidence: invalid token forced refresh counter 4 and 401; malformed URL startup Config error.
- [x] Durable storage-backed token revocation / Revocation survives runtime restart and Postgres reconnect - evidence: runtime restart shared-storage test + PostgreSQL reconnect test.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/web-runtime test`: 10 passed; build passed
- `pnpm --dir apps/website test`: 13 passed; build passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate finish-oidc-discovery-and-durable-revocation --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.sh check` / `node scripts/sdd-state.mjs check`: passed after archive

## Specification deviations

- Remote fetch is a minimal blocking HTTP(S) GET with 5s timeout/redirect/chunked support via native-tls; JWKS cache TTL is configured by `oidc_jwks_cache_seconds` (CLI default 300, library 0 disables caching).
- Fetch/parse failures return `503 OIDC_PROVIDER_ERROR`; token verification failures return `401 UNAUTHENTICATED`.

## Residual gaps

- Hosted-IdP authorization-code redirect in the web runtime remains an R-04 UI follow-up.
