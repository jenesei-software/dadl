# Plan

## Approach

1. Add OIDC login options/flags/validation, cached discovery endpoint resolution,
   HTTP form POST token exchange, and config/exchange endpoints with mock-IdP test.
2. Add web runtime OIDC API methods, PKCE/state/redirect/callback flow and UI with
   component tests.
3. Update docs/runtime.md, docs/web-runtime.md, docs/roadmap.md; full checks.

## Affected files

- `crates/dadl-runtime/src/{security.rs,oidc.rs,main.rs,api.rs}`
- `crates/dadl-runtime/tests/security_api.rs`
- `apps/web-runtime/src/{model.ts,api.ts,oidc.ts,App.tsx,App.test.tsx,styles.css?}`
- `docs/{runtime.md,web-runtime.md,roadmap.md}`

## Documentation impact

- `docs/runtime.md`: OIDC login flags, config/exchange endpoints, exchange behavior.
- `docs/web-runtime.md`: Sign in with OIDC flow and limitations.
- `docs/roadmap.md`: R-01/R-04 hosted IdP redirect complete; live-backend E2E optional.

## Decisions and alternatives

- Server-side token exchange avoids IdP CORS issues and supports confidential clients
  with optional secret while keeping public config secret-free.
- Browser PKCE S256 + state in sessionStorage; access token still verified by runtime
  OIDC/JWKS.

## Compatibility, risks, rollback

- Additive options/endpoints/UI hidden unless configured; defaults disabled.
- Risk: mock/test crypto requirement; handle unavailable subtle/random gracefully with
  visible error. No token stored on callback error.
- Rollback: remove options/endpoints/helpers/UI/tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- web-runtime/studio/website tests/build/parity, OpenSpec/SDD checks
