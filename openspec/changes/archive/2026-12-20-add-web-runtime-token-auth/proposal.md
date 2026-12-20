## Why

R-04: the web runtime only supports `X-DADL-Actor` credentials, while hardened
runtime deployments use signed bearer tokens (`Authorization: Bearer`). Users need a
token input/storage UX so the UI works with token authentication.

## What Changes

- Extend `DadlApi` with optional token getter; when non-empty send
  `Authorization: Bearer <token>` instead of `X-DADL-Actor`.
- Add web runtime "Bearer token" input + `?token=`/`localStorage` (`dadl.token`)
  persistence; Apply stores/clears both actor and token; views remount on credential
  changes.
- Add Vitest coverage for token input/storage/Authorization header; docs/roadmap update.

## Capabilities

- `dadl-web-runtime` (added): bearer token credential handling in the web runtime.

## Assumptions

- Token input takes precedence over actor header when both are set; actor input remains
  for non-token runtime deployments/tests.
- Token is stored in localStorage like actor; docs warn about local storage for
  production/security; no refresh/OIDC flow in this slice.
