# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: apps/web-runtime/src/api.ts, App.tsx, App.test.tsx, docs/web-runtime.md, docs/roadmap.md

Planning fingerprint: `sha256:5ab08c0ee7c5cc6051f589cf07c484d162564621ff36d8bc28d1a94ff8536107`

Implementation fingerprint: `sha256:0c3569c46802fb9862331537a3e8e14b04d076a45b7e4f03563c73312bbc9e49`

## Acceptance criteria

- [x] `DadlApi` sends `Authorization: Bearer <token>` when token set, otherwise existing `X-DADL-Actor` behavior - evidence: api request header logic; web-runtime tests existing actor test and new token test pass.
- [x] Web runtime provides Bearer token input plus `?token=`/`localStorage["dadl.token"]` persistence, Apply stores/clears actor+token, credential change remounts views - evidence: App initialToken/applyCredentials/UI/keys; Vitest test enters token, applies, asserts localStorage/Authorization/actor null, remounts with stored token.
- [x] Docs/roadmap updated; checks pass - evidence: docs/web-runtime, docs/roadmap, test/build/fmt/clippy/workspace checks below.

## OpenSpec scenarios

### dadl-web-runtime

- [x] Web runtime bearer token credentials / Token header is sent from UI input - evidence: `uses bearer token from input or localStorage instead of actor header` enters token, clicks Apply, asserts localStorage and query `Authorization: Bearer admin-token`/actor null.
- [x] Web runtime bearer token credentials / Token from storage/query works and actor fallback remains - evidence: same test renders with stored token and succeeds; existing first actor test asserts X-DADL-Actor fallback.

## Checks

- `pnpm --dir apps/web-runtime test`: 8 passed (including token test)
- `pnpm --dir apps/web-runtime build`: passed
- `pnpm --dir apps/website test`: 13 passed; build passed
- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-web-runtime-token-auth --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. Token is stored in localStorage (documented); OIDC/JWKS refresh/login UI remains future.

## Residual gaps

- Browser E2E automation and OIDC refresh/login flows remain; R-03 audit retention/export/UI and D-02 implementation follow-up remain.
