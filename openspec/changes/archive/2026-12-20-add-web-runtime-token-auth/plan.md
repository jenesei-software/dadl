# Plan

## Approach

1. Add optional token getter to `DadlApi` and conditional Authorization header.
2. Add token state/persistence/input/UI in web runtime `App.tsx`, include token in
   page keys and API getter.
3. Extend web runtime tests/FakeApi; update docs/web-runtime.md and docs/roadmap.md.

## Affected files

- `apps/web-runtime/src/api.ts`, `App.tsx`, `App.test.tsx`, `styles.css` (minor)
- `docs/web-runtime.md`, `docs/roadmap.md`

## Documentation impact

- `docs/web-runtime.md`: bearer token input/priority/storage and actor fallback.
- `docs/roadmap.md`: R-04 token/login UX done; browser E2E automation remains.

## Decisions and alternatives

- Reuse existing Apply control for both credential fields; token takes precedence over
  actor header; localStorage aligns with existing actor UX.
- No refresh/OIDC flow (separate R-01 scope).

## Compatibility, risks, rollback

- Additive UI/header; existing actor flows keep working when token empty.
- Risk: localStorage token exposure documented; production should use short TTL and
  trusted client.
- Rollback: remove token getter/input/tests/docs.

## Verification

- `pnpm --dir apps/web-runtime test`, build
- `cargo fmt/clippy/test` workspace with PostgreSQL; website tests/build
- OpenSpec/SDD checks
