# dadl-record-field-permissions Specification

## Purpose

Define runtime enforcement of record-level `where` conditions and field-level `fields`
allowlists for permissions-enabled DADL APIs.

## Requirements

### Requirement: Record-level condition enforcement

When an action policy declares `where`, runtime SHALL enforce it with stored fields,
references (`id` plus target fields), `actor {id, role}`, and `record_id`. False denies
single read/update/delete with 403 `FORBIDDEN` without mutation. List/query pass the
condition to storage (PostgreSQL SQL or memory parity) so pagination/total follow
filtering. Role checks precede conditions; absent `where` allows all records.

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

### Requirement: Runtime list/query field projection

Runtime list/query MUST compute a storage `Query` projection from the read `fields`
allowlist plus root stored fields referenced by computed expressions, pass it to
storage, and still mask response stored/computed maps to allowed fields. Disallowed
stored fields MUST NOT be requested from storage unless needed as computed
dependencies; computed values using those hidden dependencies MUST evaluate correctly.

#### Scenario: List/query pushes field projection and preserves computed output

- **WHEN** a permissions-enabled client lists/queries records with a read `fields` allowlist and computed fields depending on stored fields
- **THEN** storage receives a projection with allowed stored fields and computed dependency roots (excluding unrelated hidden fields), responses omit disallowed stored/computed fields, and allowed computed values are correct
