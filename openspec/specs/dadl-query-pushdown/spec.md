# dadl-query-pushdown Specification

## Purpose
Define query pushdown in the DADL Data Engine adapters: record-policy conditions and
computed-field filters/sorts evaluated by storage with consistent PostgreSQL SQL and
in-memory behavior.

## Requirements

### Requirement: Query policy condition pushdown

`Query` SHALL accept optional `QueryPolicy` carrying an expression source, actor UUID,
and actor role. `StoragePort::query` MUST evaluate it per record with stored fields,
resolved references, actor, and `record_id`, returning only matching records; `total`
and pagination MUST come from the filtered set. Invalid/non-boolean expressions MUST
return `InvalidQuery`; per-row evaluation failures MUST fail closed.

#### Scenario: Policy pushdown filters before pagination

- **WHEN** a query includes a read-policy condition and limit/offset over records where only some satisfy the condition
- **THEN** `items`, `total`, `limit`, and `offset` reflect only matching records with no runtime fetch-all filtering

#### Scenario: Invalid policy expression rejected

- **WHEN** a query policy condition does not compile or is not boolean in the entity policy environment
- **THEN** storage returns `InvalidQuery` without executing a query

### Requirement: Computed field query filters and sorts

The runtime query API and both storage adapters SHALL allow filtering, sorting, and
null-checking declared computed fields in addition to stored fields. Literal values
MUST validate against the computed field's declared type; computed expressions MUST
resolve dependencies and reference paths. PostgreSQL MUST evaluate computed expressions
and policy conditions in parameterized SQL with explicit NULL ordering matching
in-memory semantics (ASC nulls first, DESC nulls last).

#### Scenario: Computed filter and sort in memory and PostgreSQL

- **WHEN** clients query with filters/sorts on computed fields over stored records with references and dependencies
- **THEN** in-memory and PostgreSQL adapters return the same filtered, ordered, paged records and totals

#### Scenario: Computed query validation

- **WHEN** a query filters/sorts a computed field with a wrong-typed literal or unknown field, or writes a computed field
- **THEN** the request fails with `INVALID_QUERY`/`SCHEMA_CONFLICT` as appropriate without mutating data

### Requirement: Runtime list/query policy integration

Runtime list/query MUST pass the active read policy's compiled condition source and
resolved actor identity into the storage query instead of fetching and filtering all
records in runtime memory. Single-record read/update/delete policy checks and workflow
guards MUST keep their existing evaluation and error semantics.

#### Scenario: Runtime list uses storage policy pushdown

- **WHEN** a permissions-enabled client lists or queries an entity whose read policy declares `where`
- **THEN** runtime invokes storage with a `QueryPolicy`, returns policy-visible items/total/paging, and does not fetch all rows into runtime memory

### Requirement: Query stored-field projection pushdown

`Query` SHALL accept optional `projection: Option<Vec<String>>` (builder
`with_projection`). Adapters MUST validate projection names are stored physical fields
and return only projected stored fields (retaining id/version/extra); PostgreSQL MUST
select only projected columns in SQL while InMemoryStorage filters result fields with
matching semantics.

#### Scenario: Memory and PostgreSQL return only projected fields

- **WHEN** callers query with a stored-field projection containing a subset of fields versus an unknown/computed field
- **THEN** adapters return records containing only projected stored fields plus id/version/extra, and reject invalid projection names with `InvalidQuery`
