## ADDED Requirements

### Requirement: Web runtime bearer token credentials

The web runtime SHALL accept a bearer token via `?token=`, `localStorage` key
`dadl.token`, or a "Bearer token" input with Apply; when set, API requests MUST send
`Authorization: Bearer <token>` instead of `X-DADL-Actor`. Clearing the token MUST
restore actor-header behavior and localStorage persistence must be maintained.

#### Scenario: Token header is sent from UI input

- **WHEN** a user enters a token and clicks Apply and the app queries entity data
- **THEN** requests include `Authorization: Bearer <token>`, the token is stored in localStorage, and entity data renders

#### Scenario: Token from storage/query works and actor fallback remains

- **WHEN** `dadl.token` is present (or token is omitted) and requests run
- **THEN** bearer token is used when present, otherwise existing `X-DADL-Actor` behavior remains unchanged
