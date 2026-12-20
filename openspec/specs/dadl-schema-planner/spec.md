# dadl-schema-planner Specification

## Purpose

Define automatic Application Model diff and schema-plan generation using stable
identifiers, change classification, deterministic ordering, and plan hashing.

## Requirements

### Requirement: Planner API and stable-id matching

`SchemaPlanner::plan(current: Option<&ApplicationModel>, target: &ApplicationModel)`
SHALL return a `SchemaPlan` with `from_version` from the current model (or `None`),
`to_version` from the target model, target model included, and deterministic plan hash.
Entities and fields MUST be matched by stable id (`EntityModel.id`, `FieldModel.id`),
not by names.

#### Scenario: Initial and identical plans

- **WHEN** the planner is called with `current = None` and then with identical current/target models
- **THEN** the first call produces additive `CreateEntity` changes for every target entity and the second produces an empty change list with matching versions and hash

### Requirement: Entity planning and rename classification

A target entity whose stable id is absent from current MUST produce `CreateEntity`
(`Additive`). A current entity whose stable id is absent from target MUST produce
`DropEntity` (`Destructive`). A retained entity with changed physical name MUST produce
`RenameEntity { from, to }` (`Additive`).

#### Scenario: Entity create and drop

- **WHEN** target adds a new entity id and removes an old entity id
- **THEN** the plan contains additive `CreateEntity` for the new entity and destructive `DropEntity` for the removed entity

#### Scenario: Stable-id rename versus name-only change

- **WHEN** target renames an entity while preserving its stable id, and also replaces an entity with a new stable id under a different name
- **THEN** the stable-id case produces `RenameEntity` only, while the name-only id change produces `DropEntity` plus `CreateEntity`

### Requirement: Field planning and rename classification

Within retained entities, a target field id absent from current MUST produce `AddField`
(`Additive` when optional or defaulted; `Backfill` when required without default). A
current field id absent from target MUST produce `DropField` (`Destructive`). A retained
field with changed name MUST produce `RenameField { entity, from, to }` (`Additive`).

#### Scenario: Field add and drop classification

- **WHEN** target adds an optional/defaulted field, adds a required field without default, and removes another field
- **THEN** the plan emits additive `AddField`, backfill `AddField`, and destructive `DropField` respectively

#### Scenario: Stable-id field rename versus name-only change

- **WHEN** target renames a field with the same stable id and replaces another field with a new stable id
- **THEN** the retained field produces `RenameField` only, while the new-id field produces `DropField` plus `AddField`

### Requirement: Field change classification

Changed field properties with the same stable id MUST emit `AlterField` with a
`FieldChange`: `Type` is `Backfill` for safe conversions (`string`/`email`/`text`/`enum`
family, `integer -> decimal`, `date -> datetime`) and `Destructive` otherwise;
`Required` true->false is `Additive` and false->true is `Backfill`; `Default` changes are
`Additive`; `Unique`, `Values`, and `Target` changes are `Backfill`.

#### Scenario: Type change classification

- **WHEN** target changes `integer` to `decimal` (and text-family equivalent) and changes another field from `decimal` to `integer`
- **THEN** the safe conversion emits `AlterField(Type)` as `Backfill` and the lossy conversion emits `AlterField(Type)` as `Destructive`

#### Scenario: Additive metadata changes

- **WHEN** target relaxes `required` from true to false and changes a field default
- **THEN** the plan emits additive `AlterField` changes for both

#### Scenario: Backfill metadata changes

- **WHEN** target tightens `required` to true, changes `unique`, enum `values`, or reference `target`
- **THEN** the plan emits backfill `AlterField` changes for each modification

### Requirement: Deterministic ordering

Plans MUST order changes deterministically: entity renames, then retained-entity field
changes, then entity drops, then new entity creates (with deterministic id/name order
within each group). Identical inputs MUST produce identical change order and plan hash.

#### Scenario: Deterministic plan output

- **WHEN** the planner is called twice with equivalent models containing renames, field changes, drops, and creates
- **THEN** both plans contain identical ordered changes and identical `plan_hash`

### Requirement: Name-derived id adoption planning

When current model entities/fields use name-derived logical ids and target keeps the
same physical names with explicit different ids, planner SHALL match them and emit
additive `AdoptEntityId`/`AdoptFieldId` changes instead of destructive drop/create,
while continuing constraint/field-change planning against the matched objects.

#### Scenario: Adopt name-derived entity and field ids

- **WHEN** current model declares `entity:note`/`field:note.title` names and target keeps note/title with explicit ids
- **THEN** plan contains additive adopt changes with from/to ids and no drop/create changes, and memory adapter applies it preserving stored records
