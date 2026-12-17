# dadl-record-field-permissions Specification

## Purpose

Define runtime enforcement of record-level `where` conditions and field-level `fields`
allowlists for permissions-enabled DADL APIs.

## Requirements

### Requirement: Record-level condition enforcement

When an action policy declares `where`, runtime SHALL evaluate it per record with
stored fields, reference objects (`id` plus resolved target fields), `actor {id, role}`,
and `record_id`. False MUST deny single read/update/delete with 403 `FORBIDDEN` without
mutation. List/query MUST filter records before applying pagination and total. Role
checks precede record conditions; absent `where` allows all records for that action.

#### Scenario: List and query filter records before pagination

- **WHEN** a member lists/queries records where only owned rows satisfy the policy condition
- **THEN** responses contain only matching records with matching total and correct offset/limit slicing

#### Scenario: Forbidden record access denied

- **WHEN** a non-owner/non-admin reads, updates, or deletes another user's record
- **THEN** the API returns 403 `FORBIDDEN` and stored data remains unchanged

### Requirement: Field-level read and write rules

Policy `fields` on read/list/query MUST restrict response stored `fields` and
`computed` maps to listed names and MUST reject filters/sorts on non-listed fields with
403 `FORBIDDEN`. `fields` on create/update MUST reject client-supplied non-listed fields
with 403 before mutation; workflow transition `set` assignments may still apply. Write
responses MUST be masked by the entity read `fields` policy when defined. Legacy
role-list actions without `fields` allow all fields.

#### Scenario: Read response masks fields and computed values

- **WHEN** a record has stored and computed fields outside the allowed read field list
- **THEN** responses omit those fields/computed values while retaining id/version/extra and allowed fields

#### Scenario: Disallowed writes and query fields rejected

- **WHEN** a client writes a field outside create/update `fields` or filters/sorts by a non-readable field
- **THEN** the API returns 403 `FORBIDDEN` without mutating data

#### Scenario: Legacy role-list policies keep full access

- **WHEN** an action policy uses a bare role-name list without `where`/`fields`
- **THEN** all records and fields remain accessible for allowed roles as before
