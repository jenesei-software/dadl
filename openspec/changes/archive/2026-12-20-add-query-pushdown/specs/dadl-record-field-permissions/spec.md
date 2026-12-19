## MODIFIED Requirements

### Requirement: Record-level condition enforcement

When an action policy declares `where`, runtime SHALL enforce it with stored fields,
reference objects (`id` plus resolved target fields), `actor {id, role}`, and
`record_id`. False MUST deny single read/update/delete with 403 `FORBIDDEN` without
mutation. List/query MUST pass the condition to storage query evaluation (PostgreSQL
SQL pushdown or in-memory parity) so pagination and total are computed after filtering.
Role checks precede record conditions; absent `where` allows all records for that
action.

#### Scenario: List and query filter records before pagination

- **WHEN** a member lists/queries records where only owned rows satisfy the policy condition
- **THEN** responses contain only matching records with matching total and correct offset/limit slicing

#### Scenario: Forbidden record access denied

- **WHEN** a non-owner/non-admin reads, updates, or deletes another user's record
- **THEN** the API returns 403 `FORBIDDEN` and stored data remains unchanged
