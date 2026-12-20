## ADDED Requirements

### Requirement: Runtime identity and permission hint endpoint

Runtime SHALL expose `GET /api/auth/me` returning `{authenticated, actor_id, role,
permissions_enabled, actions}`. For authenticated permissions-enabled actors, actions
SHALL map each declared entity policy action (`create`/`read`/`update`/`delete`) to
static hints `{allowed, fields}` based on role membership; missing/invalid actor
credentials MUST return `authenticated:false` with empty/denied hints and HTTP 200,
while models without permissions return `permissions_enabled:false`.

#### Scenario: Identity reports role-based action hints

- **WHEN** admin and member actors (or an unauthenticated request) call `GET /api/auth/me` on a permissions-enabled runtime
- **THEN** authenticated calls return actor id/role and per-entity action allowed/fields hints reflecting policy roles, and unauthenticated calls return authenticated false without error
