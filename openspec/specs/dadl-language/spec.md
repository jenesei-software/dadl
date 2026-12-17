# dadl-language Specification

## Purpose

Define the minimal declarative DADL authoring contract: document root, application
metadata, entities, typed fields, constraints, references, versioning, and the
restricted YAML/JSON input profile.

## Requirements

### Requirement: Document root and versioning

The document MUST be a mapping with required `version`, `application`, and `entities`
keys. `version` MUST be the integer `1`. `application` MUST be a mapping with required
non-empty `id` and `name` strings; `id` MUST match `^[a-z][a-z0-9-]*$`. Unknown keys at
the root or inside `application` MUST be rejected with a path-scoped diagnostic.

#### Scenario: Valid minimal document

- **WHEN** a document contains `version: 1`, an `application` with valid `id` and `name`, and a valid `entities` mapping
- **THEN** the document is accepted as a syntactically and structurally valid DADL description

#### Scenario: Invalid root structure

- **WHEN** `version` is missing or is not `1`, or a root key is unknown
- **THEN** validation fails with an error whose path identifies the offending root element

### Requirement: Entity declarations

`entities` MUST be a non-empty mapping of entity names to entity definitions. Entity
names MUST match `^[a-z][a-z0-9_]*$` and MUST be unique. Each entity definition MUST be
a mapping containing a non-empty `fields` mapping; unknown entity properties MUST be
rejected.

#### Scenario: Valid entity declaration

- **WHEN** an entity has a valid lowercase name and a `fields` mapping with at least one field
- **THEN** the entity is accepted into the description

#### Scenario: Invalid entity declaration

- **WHEN** an entity name starts with an underscore, contains uppercase or invalid characters, or the entity has an unknown property
- **THEN** validation fails with a diagnostic at the entity path

### Requirement: Fields and MVP types

Each entity `fields` entry MUST be a mapping with a required `type` string. The MVP
supported field types MUST be exactly `string`, `email`, `text`, `integer`, `decimal`,
`boolean`, `date`, `datetime`, `enum`, and `reference`. Unknown field types and unknown
field properties MUST be rejected.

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
