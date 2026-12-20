## ADDED Requirements

### Requirement: Query stored-field projection pushdown

`Query` SHALL accept optional `projection: Option<Vec<String>>` (builder
`with_projection`). Adapters MUST validate projection names are stored physical fields
and return only projected stored fields (retaining id/version/extra); PostgreSQL MUST
select only projected columns in SQL while InMemoryStorage filters result fields with
matching semantics.

#### Scenario: Memory and PostgreSQL return only projected fields

- **WHEN** callers query with a stored-field projection containing a subset of fields versus an unknown/computed field
- **THEN** adapters return records containing only projected stored fields plus id/version/extra, and reject invalid projection names with `InvalidQuery`
