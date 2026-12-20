## ADDED Requirements

### Requirement: Hosted OIDC sign-in redirect flow

When OIDC login config is enabled, the web runtime SHALL show **Sign in with OIDC**
and redirect with state plus PKCE S256 verifier/challenge (sessionStorage), then on
callback validate state, exchange the code via the runtime, store tokens, clean
callback params, and surface errors without storing tokens on failure.

#### Scenario: OIDC sign-in redirects and completes callback

- **WHEN** the user clicks Sign in with OIDC and the IdP redirects back with matching state and code
- **THEN** the redirect contains code-flow/PKCE/state parameters, callback exchanges the stored verifier, stores returned tokens in localStorage, and removes callback query params/session state

#### Scenario: OIDC callback errors are surfaced safely

- **WHEN** the callback returns an error, mismatched/missing state, or exchange fails
- **THEN** the UI shows an error banner, does not store tokens, and clears temporary OIDC session state
