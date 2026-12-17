## MODIFIED Requirements

### Requirement: Document root and versioning

The document MUST be a mapping with required `version`, `application`, and `entities`
keys and MAY include optional `permissions`, `workflows`, and `views` mappings.
`version` MUST be the integer `1`. `application` MUST be a mapping with required
non-empty `id` and `name` strings; `id` MUST match `^[a-z][a-z0-9-]*$`. Unknown keys at
the root or inside `application` MUST be rejected with a path-scoped diagnostic.

#### Scenario: Valid minimal document

- **WHEN** a document contains `version: 1`, an `application` with valid `id` and `name`, and a valid `entities` mapping
- **THEN** the document is accepted as a syntactically and structurally valid DADL description

#### Scenario: Invalid root structure

- **WHEN** `version` is missing or is not `1`, or a root key is unknown
- **THEN** validation fails with an error whose path identifies the offending root element
