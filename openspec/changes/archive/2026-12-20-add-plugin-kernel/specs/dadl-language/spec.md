## MODIFIED Requirements

### Requirement: Document root and versioning

The document MUST be a mapping with required `version` (`1`) and `application` mapping
(`id` matching `^[a-z][a-z0-9-]*$`, non-empty `name`). It MAY include `plugins` and root
feature sections (`entities`, `permissions`, `workflows`, `views`, future plugin
sections). Feature sections MUST be provided by enabled plugins; bare envelope models
without features are valid. Unknown root/application keys MUST produce path-scoped
diagnostics; missing provider capabilities produce `DADL_MISSING_CAPABILITY`.

#### Scenario: Valid minimal document

- **WHEN** a document contains `version: 1`, a valid `application`, and either a bare envelope or sections enabled by explicit `plugins` such as `@dadl/preset-app`
- **THEN** the document is accepted as a syntactically and structurally valid DADL description

#### Scenario: Invalid root structure

- **WHEN** `version` is missing or not `1`, or a root key is unknown, or a feature section has no enabled provider plugin
- **THEN** validation fails with a path-scoped diagnostic identifying the offending root element or missing capability
