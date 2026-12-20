## ADDED Requirements

### Requirement: Workflow audit CSV export

`GET /api/entities/{entity}/{id}/history` SHALL support `format=csv` (default `json`)
returning `text/csv; charset=utf-8` with columns
`id,entity,record_id,from,to,actor_id,actor_role,occurred_at`, RFC-4180 escaping, and
the same permission/policy/pagination/order semantics as JSON history. Unknown formats
MUST return 400; JSON default output MUST remain unchanged.

#### Scenario: History exports CSV rows

- **WHEN** an authorized actor requests record history with `?format=csv`
- **THEN** response is CSV attachment with header and transition rows matching JSON history pagination/order, including actor id/role and occurred_at

#### Scenario: Invalid format rejected and permissions enforced

- **WHEN** `format=xml` is requested, or an unauthorized/unknown record is requested
- **THEN** response returns 400 INVALID_QUERY or existing 401/403/404 behavior without data leak
