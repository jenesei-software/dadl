## MODIFIED Requirements

### Requirement: Runtime actor authentication and authorization

When the active model declares `permissions`, runtime entity endpoints SHALL
authenticate the actor via a signed Bearer token subject when token auth is configured,
otherwise via `X-DADL-Actor` with a user-entity record UUID, resolve the actor role via
`role_field`/`role_name_field`, and allow an action only when the policy lists that
role or `*`. Missing/invalid actors MUST fail 401 `UNAUTHENTICATED`; missing policy or
role mismatch MUST fail 403 `FORBIDDEN`. `/health` and `/api/model` MUST remain open.

#### Scenario: Allowed role action succeeds

- **WHEN** the actor resolves to a role listed in the entity/action policy or policy contains `*`
- **THEN** the endpoint proceeds with normal status and body semantics

#### Scenario: Missing or unknown actor rejected

- **WHEN** the actor credential (Bearer token or `X-DADL-Actor` when token auth is off) is absent, invalid, or references no user record
- **THEN** the endpoint returns 401 `UNAUTHENTICATED` without mutating data

#### Scenario: Forbidden role action rejected

- **WHEN** the actor role is not listed in the entity/action policy or the policy is absent
- **THEN** the endpoint returns 403 `FORBIDDEN` without mutating data
