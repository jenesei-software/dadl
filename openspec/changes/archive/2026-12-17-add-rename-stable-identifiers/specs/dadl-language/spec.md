## Purpose

Extend the DADL authoring contract with optional explicit stable identifiers on
entities and fields while preserving backward-compatible derived identifiers.

## MODIFIED Requirements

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

## ADDED Requirements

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
