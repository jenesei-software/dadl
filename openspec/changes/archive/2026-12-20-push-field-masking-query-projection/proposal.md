## Why

D-03 follow-up: runtime read `fields` allowlists mask response JSON after adapters
return full stored records, so list/query still SELECT every stored column from
PostgreSQL.

## What Changes

- Add optional `Query.projection: Option<Vec<String>>` (builder `with_projection`) to
  the Data Engine query contract; storage adapters return only projected stored fields
  (id/version/extra retained), validating projection names are stored/physical fields.
- Implement projection in InMemoryStorage query output and PostgreSQL SQL SELECT
  lists/row decoding; runtime list/query computes projection from allowed read fields
  plus root stored fields referenced by computed expressions so computed values remain
  correct while disallowed stored columns are not selected.
- Add storage/runtime tests (memory/PostgreSQL projection; runtime query/list passes
  projection and masks computed values) and docs/roadmap update D-03 complete.

## Capabilities

- `dadl-query-pushdown` (modified): query projection contract/adapters.
- `dadl-record-field-permissions` (modified): runtime list/query projection pushdown.

## Assumptions

- Single-record read/update/create responses keep full-record storage paths and
  response masking; projection pushdown targets list/query SELECTs.
- Projection includes computed dependency roots (top-level stored fields) so hidden
  stored fields feeding allowed computed fields are fetched for evaluation and still
  omitted from JSON responses.
