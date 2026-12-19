## REMOVED Requirements

### Requirement: No filter or sort on computed fields in v1

## ADDED Requirements

### Requirement: Computed field filter and sort pushdown

Storage adapters SHALL allow filtering and sorting on declared computed fields by
evaluating computed expressions in the query engine (PostgreSQL SQL translation or
in-memory dependency evaluation) before pagination and total computation. Computed
fields MUST remain virtual and non-writable; invalid literals or unknown fields MUST
return `InvalidQuery` without mis-paginating results.

#### Scenario: Computed filters and sorts are pushed down

- **WHEN** a query filters or sorts by a declared computed field
- **THEN** storage evaluates the computed expression before pagination and returns correct matching totals and items

#### Scenario: Computed query validation and virtual storage

- **WHEN** a computed query uses a wrong-typed literal, unknown field, or attempts a computed write
- **THEN** storage/API rejects it with `InvalidQuery` or `SchemaConflict` while no physical computed column is created or written
