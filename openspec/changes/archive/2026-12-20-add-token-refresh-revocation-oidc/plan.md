# Plan

## Approach

1. Extend token.rs claims/issuance/verification and add oidc.rs RS256/JWKS verifier.
2. Extend SecurityOptions/CLI/runtime security (revocation set, refresh/revoke
   endpoints, OIDC config) and access resolution.
3. Add web runtime refresh/sign-out API methods/UI/tests.
4. Update docs/runtime.md, docs/web-runtime.md, docs/roadmap.md.

## Affected files

- `crates/dadl-runtime/src/{token,oidc,access,api,runtime,security,main,lib}.rs`
- `crates/dadl-runtime/tests/security_api.rs`
- `crates/dadl-cli/src/main.rs`
- `apps/web-runtime/src/{api.ts,App.tsx,App.test.tsx}`
- docs/runtime.md, docs/web-runtime.md, docs/roadmap.md

## Documentation impact

- `docs/runtime.md`: refresh/revoke endpoints, revocation config, OIDC/JWKS config and limitations.
- `docs/web-runtime.md`: refresh token input and sign-out UX.
- `docs/roadmap.md`: R-01/R-04 status.

## Decisions and alternatives

- Implement RS256 verification with a small big-int modular exponentiation instead of
  adding crypto/network dependencies; supports RSA JWKS files offline.
- Refresh rotates by denying the consumed refresh token; revocation is best-effort
  in-memory plus static configuration.

## Compatibility, risks, rollback

- Existing `dadl1` tokens without jti/typ still verify as access tokens; new tokens
  include claims. OIDC is opt-in via file config.
- Rollback: remove claims/endpoints/config/UI and tests/docs; existing auth unchanged.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- pnpm web-runtime/website tests/build
- OpenSpec/SDD checks after verify.md
