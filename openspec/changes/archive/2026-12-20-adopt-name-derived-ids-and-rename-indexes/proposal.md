## Why

D-06 follow-up: schemas created without explicit ids use name-derived logical ids;
adding explicit ids later is currently classified as destructive drop/create. Also
PostgreSQL reference index names stay based on old physical names after stable-id
entity/field renames.

## What Changes

- Extend schema planner matching with name-derived id adoption: when current entity
  or field uses its name-derived logical id and target keeps the same physical name
  with an explicit different id, emit additive `AdoptEntityId`/`AdoptFieldId` changes
  (matching the objects for constraint planning instead of drop/create).
- Ensure adapters treat adoption changes as additive: memory keeps data; PostgreSQL
  keeps tables/data and transfers `_dadl.schema_objects.logical_id` rows to the new
  explicit ids.
- Rename PostgreSQL reference indexes deterministically on stable-id entity and field
  renames (`idx_<entity>_<field>` old -> new), handling combined entity+field renames.
- Add planner/memory/PostgreSQL tests and docs/roadmap updates.

## Capabilities

- `dadl-schema-planner` (modified): name-derived id adoption planning.
- `dadl-data-postgres-adapter` (modified): adoption metadata transfer and reference
  index renaming.

## Assumptions

- Adoption requires identical physical entity/field names; renames with explicit ids
  continue to use stable-id rename execution.
- Adoption emits no physical table/column changes; index/constraint definitions remain
  valid because names do not change.
