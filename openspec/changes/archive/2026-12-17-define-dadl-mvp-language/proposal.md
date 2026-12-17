## Goal

Define the first implementable slice of DADL: a minimal declarative language for
describing an application's data model, a typed normalized Application Model, static
semantic validation, and a `dadl check` CLI command that validates a description and
reports path-scoped diagnostics.

## Context

DADL (Declarative Application Definition Language) is a new platform for describing,
validating, and executing web applications from one declarative model. The repository
currently contains only SDD tooling and the preliminary concept in `docs/concept.md`.

The concept document defines a broad target platform (Rust core, Expression Engine,
Data Engine, permissions, workflows, UI runtime, Studio). The first working milestone
must instead deliver the smallest toolchain slice: a developer can author `dadl.yaml`
(or equivalent JSON), run `dadl check ./dadl.yaml`, and receive either a normalized
typed model or precise errors with paths to offending elements.

This change defines the language and CLI contract only. Storage abstraction and the
hybrid PostgreSQL data-engine strategy are deferred to a follow-up change so that the
first slice stays reviewable and testable in one cycle.

## In scope / out of scope

### In scope

- Document root structure: required `version: 1` and required `application` metadata
  (`id`, `name`).
- Entities and named fields.
- MVP field types: `string`, `email`, `text`, `integer`, `decimal`, `boolean`,
  `date`, `datetime`, `enum`, `reference`.
- Field constraints: `required`, `unique`, enum `values`, reference `target`,
  optional `default` for scalar types, optional enum/reference constraints relevant to
  the MVP.
- Identity conventions and reserved names for entities and fields.
- Reference resolution and semantic validation of targets and enum values.
- A restricted YAML 1.2 authoring profile plus JSON input producing the same model.
- A typed normalized Application Model (IR) with stable identifiers.
- Path-scoped diagnostics for syntax, schema, and semantic errors.
- `dadl check <path>` CLI command with human-readable and JSON output modes,
  deterministic exit codes, and an option to print the normalized model.
- Valid and invalid example documents and automated tests for parser, normalizer,
  analyzer, and CLI behavior.
- Rust workspace bootstrap with a minimal set of crates for this slice.

### Out of scope

- Data Engine, storage adapter interface, PostgreSQL schema generation, migrations, and
  system tables.
- Expression Engine, computed fields, and Dependency Engine.
- Permissions, authentication, workflows, and business rules.
- Runtime HTTP API server, UI Runtime, DADL Studio, and code generation.
- Multi-app runtime orchestration and multi-tenancy.
- YAML anchors/aliases, custom tags, non-string mapping keys, and implicit date/number
  coercion beyond the restricted profile.
- Language features beyond the listed MVP types and constraints.

## Acceptance criteria

- [ ] A Rust workspace builds and exposes a `dadl` CLI binary.
- [ ] `dadl check ./dadl.yaml` exits `0` for every valid example in the repository and
      prints a concise success result.
- [ ] `dadl check <invalid-path>` exits non-zero for every invalid example and prints
      diagnostics that include the offending document path (for example
      `entities.issue.fields.assignee.target`) and a human-readable reason.
- [ ] An equivalent YAML and JSON description produce the same normalized Application
      Model, and `--print-model` emits canonical JSON for both.
- [ ] Unknown entities, fields, types, references, duplicate entity/field names, invalid
      enum values, and missing required properties are rejected before any runtime use.
- [ ] Diagnostics are deterministic and machine-readable under `--format json`.
- [ ] The minimal example from `docs/concept.md` validates successfully.
- [ ] Out-of-scope concepts (computed fields, permissions, workflows, storage) are
      rejected as unknown or explicitly documented as unsupported, not silently ignored.
- [ ] The language specification, YAML profile, diagnostics format, and examples are
      committed under `openspec/specs/`/`docs/` as part of archiving the change.

## Capabilities

### New Capabilities

- `dadl-language`: Authoring format, restricted YAML/JSON profile, root document,
  entities, fields, MVP types, constraints, references, and versioning rules.
- `dadl-model-analysis`: Normalization into a typed Application Model, reference
  resolution, semantic validation, and path-scoped diagnostic contract.
- `dadl-check-cli`: `dadl check` command behavior, output modes, exit codes, and model
  inspection output.

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- Rust is the implementation language for the core and CLI, as decided in
  `docs/concept.md`.
- The first slice uses Rust toolchain only; no JavaScript package manager is required
  for this change.
- `docs/concept.md` remains the high-level concept; this change specifies only its
  first vertical slice.
- Material storage, expression, permission, and workflow decisions belong to separate
  changes and are not guessed here.
