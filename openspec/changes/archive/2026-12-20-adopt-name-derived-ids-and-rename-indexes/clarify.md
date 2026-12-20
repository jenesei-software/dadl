# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Planner matching** -> decision: match by id first; for unmatched target entity, find unmatched current entity with same name whose current id == `entity:<current_name>` and target id differs; record AdoptEntityId {entity_target_name, from_id, to_id}. Same for fields inside retained/adopted entity: current field name same, current id == `field:<current_entity_name>.<field_name>`, target id differs and current id not already matched; record AdoptFieldId {entity target_name, field target_name, from_id, to_id}; use adopted field match for renames/alter checks and drop detection. Plan order: entity renames, entity adoptions, retained field changes (adoptions first in field order), drops, creates.
- **Schema kinds/JSON** -> decision: add SchemaChangeKind::AdoptEntityId/AdoptFieldId, Additive; to_json kinds adopt_entity_id/adopt_field_id with entity/field and detail `from -> to`.
- **Memory/Postgres apply** -> decision: memory match arms no-op for adoptions, class_matches Additive; Postgres DDL loop no-op; before existing_ids query update schema_objects SET logical_id=to_id WHERE app_id=$1 AND logical_id=from_id; then upsert/update metadata as usual.
- **Index renames** -> decision: ddl expose reference_index_name; Postgres apply tracks entity rename map new->old; RenameEntity after ALTER TABLE renames reference indexes for target reference fields where old index exists; RenameField after column rename renames old index `idx_<old_or_current_entity>_<from>` to `idx_<entity>_<to>` if target field is reference and old exists; helper rename_index_if_exists queries pg_class/pg_namespace then ALTER INDEX schema.old RENAME TO new.
- **Tests/docs** -> decision: planner/memory adoption test; Postgres adoption test with schema_objects + data; reference index rename test in postgres_reference_columns_have_indexes or new test asserting old absent/new present after rename; update docs/data-engine stable id/index notes and roadmap D-06 complete.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Non-reference constraint names after rename | Cosmetic constraint naming | Reference indexes renamed; constraint names remain valid/stable | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
