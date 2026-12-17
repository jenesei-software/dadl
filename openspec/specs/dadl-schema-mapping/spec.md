# dadl-schema-mapping Specification

## Purpose

Define the hybrid mapping from the logical Application Model to physical relational
storage, including scalar columns, constraints, references, enums, JSONB policy,
system metadata tables, isolation, and stable identifiers.

## Requirements

### Requirement: Hybrid relational mapping

The schema mapper SHALL map each entity to a table in the application schema and each
declared field to a physical column. Scalar mappings MUST be: `string`, `email`, and
`text` to `text`; `integer` to `bigint`; `decimal` to `numeric`; `boolean` to
`boolean`; `date` to `date`; and `datetime` to `timestamptz`. Every entity table MUST
include the reserved platform columns; DADL names cannot start with `_`, so declared
fields MUST NOT collide with them.

#### Scenario: Scalar fields and platform columns map

- **WHEN** an entity declares every MVP scalar field type
- **THEN** the physical table contains the mapped columns plus reserved platform columns `_id uuid PRIMARY KEY`, `_version bigint NOT NULL DEFAULT 1`, and `_extra jsonb NOT NULL DEFAULT '{}'::jsonb`, with no DADL field mapped onto a `_`-prefixed column

### Requirement: Constraints, defaults, references, and enums

The schema mapper MUST translate `required` to `NOT NULL`, `unique` to a database
uniqueness constraint, and `default` to a column default. A `reference` field MUST map
to a foreign-key column referencing the target table's `_id`, with `ON DELETE RESTRICT`
as the default behavior. An `enum` field MUST map to a `text` column with a `CHECK`
constraint restricting values to the declared non-empty `values` list.

#### Scenario: Field constraints map to database constraints

- **WHEN** a field declares `required`, `unique`, and `default`
- **THEN** its physical column has the corresponding `NOT NULL`, uniqueness, and default definitions

#### Scenario: References and enums map to integrity constraints

- **WHEN** an entity declares a `reference` field and an `enum` field
- **THEN** the physical table has a foreign key to the target `_id` and a text column with a `CHECK` constraint for the enum values

### Requirement: Reserved JSONB extension policy

Arbitrary additional data MUST live only in the reserved per-entity `_extra` JSONB
column. Typed DADL fields MUST NOT be mapped into `_extra`, and JSONB keys MUST NOT be
addressable as typed query fields in v1. Indexing JSONB keys or promoting an `_extra`
key to a typed column MUST be an explicit schema change, never implicit.

#### Scenario: Extension data stays in reserved JSONB

- **WHEN** an application needs additional untyped data or promotes a JSONB key to a typed field
- **THEN** untyped data is stored only in `_extra` and promotion happens through an explicit schema change that adds a typed column

### Requirement: System schema and application isolation

Platform metadata SHALL live in the `_dadl` schema of the shared database, while each
application owns a dedicated schema whose physical name is stored in
`_dadl.applications`. `_dadl` MUST define applications, model_versions,
schema_objects, and schema_migrations tables: versions record model hash/model/status/
active, and schema objects map stable logical ids to physical tables/columns.
Application data MUST NOT be stored in `_dadl`.

#### Scenario: Application data and metadata are isolated

- **WHEN** an application schema and model version are provisioned
- **THEN** application tables live only in the application schema, `_dadl` records the application, schema name, model version, schema-object mapping, and migration history, and `_dadl` contains no application records

### Requirement: Stable schema-object identifiers

Every schema object state entry MUST be keyed by a stable logical identifier supplied
by the Application Model. A physical rename that preserves the stable identifier MUST
be representable as a rename rather than drop/add. The current MVP name-derived
identifiers (`entity:<name>`, `field:<entity>.<field>`) are not rename-stable; a
name-only change MUST be treated as drop/add and therefore as a destructive change
until explicit rename-stable identifiers are added to the language.

#### Scenario: Rename preservation depends on stable identity

- **WHEN** a schema change renames a physical table or column while preserving its stable identifier
- **THEN** the planner classifies it as a rename; when only the name-derived identifier changes, the planner classifies it as destructive drop/add
