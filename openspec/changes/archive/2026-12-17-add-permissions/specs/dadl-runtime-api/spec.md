## ADDED Requirements

### Requirement: Authorization error responses

When a model declares `permissions`, authorization failures on entity endpoints MUST
return structured `{error:{code,message}}` JSON with status 401 and code
`UNAUTHENTICATED` for missing/invalid/unknown actors, or status 403 and code
`FORBIDDEN` for denied actions. Denied requests MUST NOT mutate stored data.

#### Scenario: Authentication error shape

- **WHEN** an entity endpoint is called on a permissions-enabled model without a valid actor header
- **THEN** the response is 401 JSON with code `UNAUTHENTICATED` and data is unchanged

#### Scenario: Authorization error shape

- **WHEN** an authenticated actor lacks the policy role for the requested action
- **THEN** the response is 403 JSON with code `FORBIDDEN` and data is unchanged
