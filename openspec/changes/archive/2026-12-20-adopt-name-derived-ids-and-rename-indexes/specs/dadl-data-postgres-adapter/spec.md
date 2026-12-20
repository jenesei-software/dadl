## ADDED Requirements

### Requirement: PostgreSQL adoption metadata and index renames

PostgreSQL adapter SHALL apply entity/field id adoption without dropping data,
transfer `_dadl.schema_objects.logical_id` from old to new ids, and rename reference
indexes deterministically on stable-id entity/field renames (including combined
entity+field renames).

#### Scenario: Adopt ids and rename reference indexes on PostgreSQL

- **WHEN** a PostgreSQL schema created with name-derived ids is migrated to explicit ids and a reference-bearing entity/field is renamed with stable ids
- **THEN** data remains queryable, schema_objects rows show new logical ids without dropped rows for adoption, and reference index names reflect the new entity/field names
