# Plan

## Approach

1. Add access identity resolver/helper + `GET /api/auth/me` handler and runtime test.
2. Add web API/types/permissions helper, App identity fetch/role badge, page action
   hints/summaries/disabled buttons, web test.
3. Update docs/runtime.md, docs/web-runtime.md, docs/roadmap.md; full checks.

## Affected files

- `crates/dadl-runtime/src/{access.rs,api.rs}`
- `crates/dadl-runtime/tests/record_field_permissions.rs`
- `apps/web-runtime/src/{model.ts,api.ts,permissions.ts,App.tsx,TablePage.tsx,CardPage.tsx,FormPage.tsx,styles.css,App.test.tsx}`
- `docs/{runtime.md,web-runtime.md,roadmap.md}`

## Documentation impact

- `docs/runtime.md`: `/api/auth/me` endpoint row and hint semantics.
- `docs/web-runtime.md`: role badge/action permission hints, remove permission hints
  from out-of-scope.
- `docs/roadmap.md`: X-03 complete.

## Decisions and alternatives

- Static role-based hints avoid per-row storage work in UI; server remains enforcement
  boundary. Missing identity endpoint/404 gracefully disables hints.

## Compatibility, risks, rollback

- Additive endpoint/types/UI; hints only active when identity response is available and
  permissions_enabled; existing tests unaffected. Risk: hints ignore `where`
  conditions (documented).
- Rollback: remove endpoint/helper/props/hints/tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- web/studio/website tests/build/parity, OpenSpec strict validation/change-size/sdd-state
