## ADDED Requirements

### Requirement: Web runtime refresh and sign-out

The web runtime SHALL provide Refresh token input and Refresh/Sign out actions: Refresh
calls `POST /api/auth/refresh` with the refresh token, stores/uses the returned access
and rotated refresh tokens, and clears credentials on 401 responses; Sign out calls
`POST /api/auth/revoke` with the current access token and clears local actor/token
credentials. Errors (including 401) MUST be surfaced in the error banner.

#### Scenario: Refresh exchanges and stores rotated tokens

- **WHEN** a user supplies a refresh token and clicks Refresh
- **THEN** the UI posts the refresh token, stores the returned access/refresh tokens, and subsequent entity requests use the new bearer token

#### Scenario: Sign out revokes and clears credentials

- **WHEN** a user clicks Sign out with an access token configured
- **THEN** the UI sends the bearer token to `/api/auth/revoke` and clears token/actor inputs and localStorage values
