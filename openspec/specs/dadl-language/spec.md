# dadl-language Specification

## Purpose

Define the minimal declarative DADL authoring contract: document root, application
metadata, entities, typed fields, constraints, references, versioning, and the
restricted YAML/JSON input profile.

## Requirements

### Requirement: Document root and versioning

The document MUST be a mapping with required `version` (`1`) and `application` (`id`
matching `^[a-z][a-z0-9-]*$`, non-empty `name`). It MAY include `plugins` and
plugin-provided sections (`entities`, `permissions`, `workflows`, `views`). Feature
sections require enabled plugins; bare envelopes are valid. Unknown keys and missing
capabilities MUST produce path-scoped diagnostics (`DADL_MISSING_CAPABILITY` for
missing providers).

#### Scenario: Valid minimal document

- **WHEN** a document contains `version: 1`, a valid `application`, and either a bare envelope or sections enabled by explicit `plugins` such as `@dadl/preset-app`
- **THEN** the document is accepted as a syntactically and structurally valid DADL description

#### Scenario: Invalid root structure

- **WHEN** `version` is missing or not `1`, or a root key is unknown, or a feature section has no enabled provider plugin
- **THEN** validation fails with a path-scoped diagnostic identifying the offending root element or missing capability

### Requirement: Entity declarations

`entities` MUST be a non-empty mapping of entity names to entity definitions. Entity
names MUST match `^[a-z][a-z0-9_]*$` and MUST be unique. Each entity definition MUST be
a mapping containing a non-empty `fields` mapping and MAY contain an optional `id`
string. Unknown entity properties other than `id` and `fields` MUST be rejected.

#### Scenario: Valid entity declaration

- **WHEN** an entity has a valid lowercase name and a `fields` mapping with at least one field
- **THEN** the entity is accepted into the description

#### Scenario: Invalid entity declaration

- **WHEN** an entity name starts with an underscore, contains uppercase or invalid characters, or the entity has an unknown property
- **THEN** validation fails with a diagnostic at the entity path

### Requirement: Fields and MVP types

Each entity `fields` entry MUST be a mapping with a required `type` string and MAY
contain an optional `id` string. The MVP supported field types MUST be exactly
`string`, `email`, `text`, `integer`, `decimal`, `boolean`, `date`, `datetime`, `enum`,
and `reference`. Unknown field types and unknown field properties other than `id`,
`type`, `required`, `unique`, `values`, `target`, and `default` MUST be rejected.

#### Scenario: All MVP field types are accepted

- **WHEN** an entity declares fields using every supported MVP type with their required type-specific properties
- **THEN** all fields are accepted into the description

#### Scenario: Invalid field type or property

- **WHEN** a field omits `type`, uses an unknown type, or declares an unsupported property
- **THEN** validation fails with a diagnostic at the field property path

### Requirement: Field constraints and references

`required` and `unique` MUST be optional booleans defaulting to `false`. An `enum` field
MUST declare a non-empty `values` list of unique non-empty strings. A `reference` field
MUST declare a `target` string naming an entity. A `default` value MUST be declared only
on scalar, enum, or reference fields, MUST match the field's declared type, and for an
enum MUST be one of `values`. Constraints not applicable to the field type MUST be
rejected.

#### Scenario: Enum and reference requirements

- **WHEN** an enum field has empty or duplicate `values`, or a reference field omits `target`
- **THEN** validation fails with a diagnostic at the offending property path

#### Scenario: Default and constraint validation

- **WHEN** a default value has the wrong type, an enum default is not listed in `values`, or `required`/`unique` is not boolean
- **THEN** validation fails with a diagnostic at the offending field path

### Requirement: Restricted YAML and JSON profile

YAML input MUST conform to a restricted YAML 1.2 profile: mapping keys MUST be strings,
anchors and aliases MUST be rejected, custom tags MUST be rejected, duplicate mapping
keys MUST be rejected, and implicit date/timestamp conversion MUST NOT occur. JSON input
MUST be accepted as an alternative representation of the same document model.

#### Scenario: Rejected YAML constructs

- **WHEN** a YAML document contains an anchor/alias, a custom tag, a non-string mapping key, or duplicate keys
- **THEN** parsing fails with a diagnostic identifying the unsupported construct and its source location

#### Scenario: JSON input is accepted

- **WHEN** the equivalent document is supplied as JSON
- **THEN** it is accepted by the same loader and semantic rules as the YAML form

### Requirement: Explicit stable identifiers

Entities and fields MAY declare explicit `id` matching `^[a-z][a-z0-9_-]*$`. Model
id MUST be `entity:<id>` / `field:<id>` when explicit, otherwise `entity:<name>` /
`field:<entity>.<field>`. Normalized entity ids and field ids MUST be unique within
their kind; violations use path-scoped diagnostics (`DADL_INVALID_ID`,
`DADL_INVALID_TYPE`, `DADL_DUPLICATE_ID`). Physical names and references use names.

#### Scenario: Explicit entity and field ids

- **WHEN** an entity declares `id: issue` and a field declares `id: issue_title`
- **THEN** the normalized model contains entity id `entity:issue` and field id `field:issue_title`

#### Scenario: Omitted ids keep derived identity

- **WHEN** an entity and field omit `id`
- **THEN** the normalized model contains entity id `entity:<entity_name>` and field id `field:<entity_name>.<field_name>` exactly as before

#### Scenario: Invalid explicit id

- **WHEN** an explicit `id` is not a string or does not match `^[a-z][a-z0-9_-]*$`
- **THEN** validation fails with a diagnostic at `entities.<entity>.id` or `entities.<entity>.fields.<field>.id`

#### Scenario: Duplicate stable id

- **WHEN** two entities or two fields resolve to the same normalized entity/field id, including explicit-vs-derived collisions
- **THEN** validation fails with `DADL_DUPLICATE_ID` at the offending entity or field path

#### Scenario: Rename preserves explicit identity

- **WHEN** two documents declare the same explicit entity/field ids with different entity/field names
- **THEN** both normalized models carry the same `EntityModel.id` and `FieldModel.id` for those elements
