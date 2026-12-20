## Why

X-03 permission hints gap: web runtime cannot tell which role/action permissions the
current actor has, so users only learn about denied actions from API errors.

## What Changes

- Add runtime `GET /api/auth/me` identity endpoint returning
  `{authenticated, actor_id, role, permissions_enabled, actions}` where `actions`
  maps each entity's declared policy actions (`create`/`read`/`update`/`delete`) to
  static role-allowed hints `{allowed, fields}` without record-condition evaluation;
  missing/invalid credentials return authenticated false instead of errors.
- Add web runtime identity fetching on credential changes, a top-bar role hint, and
  action permission hints: buttons disabled with title/visible summary text when the
  current role cannot perform the action (create/read/view/update/delete), preserving
  behavior when `/api/auth/me` is unavailable or permissions are disabled.
- Add runtime and web tests; update docs/runtime.md, docs/web-runtime.md, roadmap
  X-03 complete.

## Capabilities

- `dadl-runtime-security` (modified): `/api/auth/me` identity/permission hints.
- `dadl-web-runtime` (modified): role badge and action permission hints.

## Assumptions

- Hints are static role-based (no `where` per-record evaluation) and advisory; server
  API permissions remain the enforcement boundary.
