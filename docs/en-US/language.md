---
navTitle: "Language reference"
---

# DADL MVP language reference

This document describes the first DADL language slice implemented by the `dadl` CLI:
the document root, entities, MVP field types, constraints, references, and the
restricted YAML/JSON input profile.

## Document root

A document is a mapping with required `version` and `application`, optional `plugins`,
and feature sections contributed by enabled plugins:

```yaml
version: 1

application:
  id: issue-tracker   # ^[a-z][a-z0-9-]*$
  name: Issue Tracker # non-empty string

plugins:
  - "@dadl/preset-app"  # enables data-core, permissions, workflows, views

entities:
  # non-empty mapping of entity names to entity definitions

# enabled by preset-app plugins:
# permissions: { ... }
# workflows: { ... }
# views: { ... }
```

- `version` is required and MUST be the integer `1`.
- `application` is required and has only `id` and `name`.
- `plugins` is optional; entries are plugin id strings or mappings
  `{id, version?, config?}` (semver requirement + opaque config). A bare envelope
  without plugins/feature sections is valid.
- The kernel provides no built-in features: `entities`, `permissions`, `workflows`, and
  `views` are enabled by `@dadl/preset-app` or explicit plugins such as
  `@dadl/plugin-data-core` / `@dadl/plugin-permissions`. Missing providers report
  `DADL_MISSING_CAPABILITY` at the section path; unknown plugin ids report
  `DADL_UNKNOWN_PLUGIN`; malformed/duplicate/version-incompatible plugins report
  `DADL_INVALID_PLUGIN`. Presets/dependencies expand in deterministic order with a
  stable lock hash (`dadl plugins --model <path>`).
- `entities` is required/non-empty when the data-core capability is enabled and each
  entity has `fields` and optional `id`.
- Unknown keys at the root, in `application`, in an entity, or in a field are rejected.
- Out-of-scope concepts such as storage settings, Studio definitions, and other future
  platform layers are rejected as unknown properties unless provided by a plugin.

## Entity and field names

- Entity and field names MUST match `^[a-z][a-z0-9_]*$`.
- Leading underscores and uppercase letters are rejected.
- Names are unique within their mapping; duplicate YAML/JSON mapping keys are rejected
  by the loader.
- To avoid future system-name collisions, names beginning with `_` are reserved.

## Stable identifiers

Entities and fields MAY declare an optional explicit `id` string matching
`^[a-z][a-z0-9_-]*$`. Explicit ids are logical, rename-stable identifiers:

- an entity with explicit `id: issue-core` normalizes to `entity:issue-core`;
- a field with explicit `id: issue_title` normalizes to `field:issue_title`;
- when `id` is omitted, normalization keeps the deterministic derived ids
  `entity:<entity_name>` and `field:<entity_name>.<field_name>`;
- normalized entity ids MUST be unique across all entities (explicit and derived) and
  normalized field ids MUST be unique across all fields;
- changing an entity/field name while keeping the same explicit `id` preserves its
  logical identity in the Application Model and `_dadl.schema_objects`;
- explicit ids do not change physical table/column names or reference targets; those
  still use entity and field names.

```yaml
entities:
  work_item:
    id: issue-core
    fields:
      summary:
        id: issue_title
        type: string
        required: true
```

## Field types

Every field is a mapping with a required `type` and optional `id`:

| Type | Meaning | Type-specific rules |
|---|---|---|
| `string` | Short text value | none |
| `email` | Email address string | none in the MVP |
| `text` | Long text value | none |
| `integer` | Signed 64-bit integer | default MUST be an integer |
| `decimal` | Exact decimal number | default MUST be an integer or decimal literal |
| `boolean` | Boolean value | default MUST be a boolean |
| `date` | Calendar date (`YYYY-MM-DD`) | default MUST be a quoted valid ISO date |
| `datetime` | Timestamp (RFC 3339) | default MUST be a quoted valid RFC 3339 timestamp |
| `enum` | One of a declared set of strings | requires non-empty unique `values` |
| `reference` | Reference to another entity | requires `target` naming a declared entity |

### Constraints

- `id` (optional rename-stable identifier; see Stable identifiers)
- `computed` (optional expression string; see Computed fields)
- `materialized` (optional boolean, default `false`; only allowed on `computed`
  fields)
- `required` (optional boolean, default `false`)
- `unique` (optional boolean, default `false`)
- `values` (required on `enum`; non-empty list of unique non-empty strings; rejected on
  other types)
- `target` (required on `reference`; must name a declared entity; rejected on other
  types)
- `default` (optional; must match the field type; enum defaults must be listed in
  `values`; reference defaults are non-empty strings checked statically in the MVP)

YAML date/datetime defaults must be quoted strings. YAML does not implicitly convert
unquoted dates or timestamps into date objects in the DADL profile; an unquoted
`2026-12-17` is a plain string and is rejected where a quoted date default is required.
`decimal` defaults are normalized to a canonical decimal literal (for example `12.50`
becomes `12.5`) to avoid floating-point precision loss.

## Computed fields

A field mapping MAY declare `computed` with an expression string from the DADL
Expression Engine (see `docs/expressions.md`):

```yaml
entities:
  order:
    fields:
      price:
        type: decimal
        required: true
      quantity:
        type: integer
        required: true
      subtotal:
        id: order_subtotal
        type: decimal
        computed: "price * quantity"
      doubled:
        type: decimal
        computed: "subtotal * 2"
```

Rules:

- computed fields MUST declare a scalar `type`: `string`, `email`, `text`, `integer`,
  `decimal`, `boolean`, `date`, or `datetime`; `enum` and `reference` are rejected;
- computed fields MAY declare an explicit `id`;
- `required`, `unique`, `values`, `target`, and `default` are rejected on computed
  fields;
- expressions are compiled in an entity-scoped type environment: same-entity fields
  (including other computed fields) are root variables; reference fields expose nested
  object paths (for example `assignee.name`) with a cycle guard;
- the expression result type MUST match the declared field type (`email`/`text` map to
  expression `String`, `date` to `Date`, `datetime` to `DateTime`);
- dependency cycles between computed fields in one entity are rejected;
- computed fields are **virtual by default**: schema planner/adapters create no physical
  columns or `_dadl.schema_objects` entries for them and writes are rejected; records
  contain stored fields only. Filters and sorts by computed fields are allowed in
  queries and evaluated by the storage adapter (PostgreSQL SQL translation or
  in-memory parity) using the declared field type before pagination/total.
- a computed field MAY declare `materialized: true` to opt into physical storage:
  adapters with the `materialized_computed_fields` capability create/backfill a
  physical column, recompute values on writes/migrations, and keep them out of
  client-writable/API `fields`; enabling materialization is a backfill migration and
  disabling is destructive. Setting `materialized` on a non-computed field is rejected
  (`DADL_INVALID_CONSTRAINT`); the property is omitted from canonical JSON when false.

## Permissions

A document MAY declare an optional root `permissions` mapping for role-based access
control:

```yaml
permissions:
  user_entity: user
  role_field: role
  role_name_field: name
  policies:
    issue:
      read:
        - admin
        - member
      create:
        - admin
        - member
      update:
        - admin
        - member
      delete:
        - admin
```

Rules:

- `permissions` requires `user_entity`, `role_field`, `role_name_field`, and
  `policies`; unknown properties are rejected.
- `user_entity` MUST name a declared entity.
- `role_field` MUST name a non-computed `reference` field on `user_entity`; its target
  entity is the role entity.
- `role_name_field` MUST name a non-computed string-like field (`string`, `email`,
  `text`, or `enum`) on the role entity.
- `policies` maps existing entity names to a mapping of actions (`read`, `create`,
  `update`, `delete`). Each action value is either a non-empty unique role-name list
  (shorthand) or a rule mapping `{roles, where?, fields?}`; `*` is allowed as a
  wildcard matching any authenticated actor with a resolvable role.
- Policy violations produce path-scoped `DADL_INVALID_PERMISSIONS` diagnostics.
- When `permissions` is present runtime entity endpoints require an actor identified by
  `X-DADL-Actor` (or signed Bearer token when token auth is configured) and default to
  denying unmapped actions. Models without `permissions` keep the open behavior.
- Normalized canonical JSON includes `permissions` only when declared.

### Record and field rule mappings

```yaml
permissions:
  user_entity: user
  role_field: role
  role_name_field: name
  policies:
    note:
      read:
        roles: [admin, member]
        where: 'actor.role == "admin" || owner.id == actor.id'
        fields: [title, owner, owner_label]
      create:
        roles: [admin, member]
        fields: [title, owner, status]
      update:
        roles: [admin, member]
        where: 'actor.role == "admin" || owner.id == actor.id'
        fields: [title, status]
      delete: [admin]
```

Rule mapping rules:

- `roles` is required and follows the same non-empty unique role-name list rules.
- `where` is an optional non-empty Boolean expression compiled against the policy
  environment: stored (non-computed) entity fields at root, reference fields as
  objects with `id` plus recursive stored target fields, `actor { id, role }` strings,
  and `record_id` string. Non-Boolean expressions fail validation; `where` is rejected
  on `create` actions. List/query enforce `where` inside storage evaluation (SQL
  pushdown on PostgreSQL, parity evaluation in memory) before pagination and total;
  null-shape references mean `owner.id != null` checks presence.
- `fields` is an optional non-empty unique list of declared field names. Computed
  fields are allowed for read/list `fields` but rejected for `create`/`update`.
- Legacy bare role-name lists normalize to `{ roles: [...] }` without `where`/`fields`
  and keep full record/field access; stored legacy models deserialize cleanly.
- Unknown rule properties produce path-scoped `DADL_INVALID_PERMISSIONS` diagnostics at
  `permissions.policies.<entity>.<action>...`.

## Workflows

A document MAY declare an optional root `workflows` mapping keyed by entity name:

```yaml
workflows:
  issue:
    field: status
    initial: open
    transitions:
      - from: open
        to: in_progress
        guard: 'assignee.id != null'
        roles:
          - admin
          - member
      - from: in_progress
        to: done
        roles:
          - admin
          - member
        set:
          resolution: done
```

Rules:

- Each workflow requires `field`, `initial`, and non-empty `transitions`; unknown
  properties are rejected.
- `field` MUST name a non-computed `enum` field on that entity.
- `initial` MUST be one of the field `values`; when the field declares a `default`,
  the default MUST equal `initial`.
- Each transition requires `from` and `to` declared enum values with `from != to`;
  duplicate `(from, to)` pairs are rejected.
- `guard` is optional; when present it MUST be a non-empty expression string that
  compiles to boolean in the policy expression environment (stored entity fields,
  reference objects with `id` and target stored fields, `actor {id, role}`, and
  `record_id`). Null references evaluate as null-shaped objects, so check
  `assignee.id != null`. Invalid expressions/non-boolean results report
  `DADL_INVALID_WORKFLOW` at the transition `guard` path.
- `roles` is optional; when present it MUST be a non-empty unique role-name list and
  the model MUST declare `permissions` for actor resolution (`*` allowed).
- `set` is optional; it maps declared non-computed non-reference fields (other than the
  workflow field) to either literal values matching the target field type/enum values
  or expression mappings `{ expression: "<expr>" }`. Expressions compile in the policy
  expression environment (stored fields, reference objects, `actor`, `record_id`) and
  must produce a type compatible with the target field (`integer` is accepted for
  `decimal`); malformed expressions/wrong result types report `DADL_INVALID_WORKFLOW`
  at `set.<field>`.
- Workflow violations produce path-scoped `DADL_INVALID_WORKFLOW` diagnostics.
- Normalized canonical JSON preserves transition order, optional guard/roles, typed
  `set` values, and non-empty `set_expressions`; workflows are omitted when not declared.

## Site and docs (plugin sections)

Enabling `@dadl/preset-site` (or explicit `@dadl/plugin-html` + `@dadl/plugin-site` +
`@dadl/plugin-docs` + `@dadl/plugin-particle-wordmark`) allows optional root `site` and
`docs` sections. `site` declares head, pages with HTML element trees and plugin
component nodes (for example `component: particle_wordmark` with `props`), static
routes, and inline/file assets (`DADL_INVALID_SITE`/`DADL_INVALID_WORDMARK`); `docs`
declares Markdown sources/title/base path/overview and optional model-relative
`source_root` (`DADL_INVALID_DOCS`). Both are
built with `dadl build <model> --out <dir>`; see [`docs/site.md`](site.md),
[`docs-plugin.md`](docs-plugin.md), and [`wordmark-plugin.md`](wordmark-plugin.md) for
schemas, path/escaping/link rules, and the `examples/website/dadl.yaml` example.
Enabling only the data/application preset does not allow `site` or `docs`.

## Views

A document MAY declare an optional root `views` mapping describing UI pages consumed
by the web runtime:

```yaml
views:
  default: issue_list
  navigation:
    - label: Issues
      view: issue_list
  pages:
    issue_list:
      type: table
      entity: issue
      title: Issues
      columns:
        - field: title
        - field: status
      filters:
        - field: status
          label: Status
          operators: [eq, ne, in]
      actions:
        - kind: create
          label: New Issue
          view: issue_form
        - kind: view
          label: Open
          view: issue_detail
        - kind: delete
          label: Delete
          visible_when:
            field: status
            op: ne
            value: done
    issue_form:
      type: form
      entity: issue
      title: Issue Form
      fields:
        - field: title
        - field: status
      submit_label: Save Issue
      cancel_view: issue_list
    issue_detail:
      type: card
      entity: issue
      title: Issue Detail
      fields:
        - field: title
        - field: status
      actions:
        - kind: edit
          view: issue_form
        - kind: back
          label: Back
          view: issue_list
```

Rules:

- `views` requires `default`, non-empty `navigation`, and non-empty `pages`; page ids
  match `^[a-z][a-z0-9_]*$`; unknown properties are rejected.
- Optional `views.theme` accepts `mode` (`light`, `dark`, `system`) and `tokens`:
  mapping of lowercase kebab-case keys (`^[a-z][a-z0-9-]*$`) to non-empty strings;
  tokens become `--dadl-<key>` CSS variables.
- Optional `views.components` declares named reusable display components
  (`^[a-z][a-z0-9_]*$`) with required `entity`, optional `title`, `description`,
  `layout` (`stack`/`grid`/`columns`), and non-empty display `fields` (computed fields
  allowed).
- Page types:
  - `table`: `entity`, `title`, non-empty `columns`, optional `filters` and `actions`;
  - `form`: `entity`, `title`, non-empty `fields`, optional `submit_label`,
    `cancel_view` (must reference a declared page), and `sections`;
  - `card`: `entity`, `title`, non-empty `fields`, optional `actions` and `sections`.
- Page `sections` are recursive nested layouts: each section accepts optional
  `title`, `description`, `layout` (`stack`/`grid`/`columns`), `fields`, `components`
  (names from `views.components` for the same page entity), and nested `sections`, and
  must contain at least one of fields/components/sections. Form section fields must be
  stored non-computed fields (same as form fields); card section fields may be
  computed.
- Page `entity` MUST exist; referenced fields MUST exist. Table columns/card fields MAY
  reference computed fields; form fields and filters MUST reference stored non-computed
  fields.
- Display entries MAY declare `label` and `visible_when`. Filters declare `field`,
  optional `label`, and optional non-empty unique `operators` from
  `eq/ne/lt/lte/gt/gte/in/isnull` (default `[eq, ne]`).
- Actions declare `kind` (`create`, `view`, `edit`, `delete`, `back`), optional
  `label`, optional target `view`, and optional `visible_when`. `create`/`edit` target
  a form page for the same entity; `view` targets a card page for the same entity;
  `delete` has no target; `back` may target any page.
- `visible_when` is a single typed condition: `field`, `op`, and optional `value`.
  `eq/ne/lt/lte/gt/gte` require a scalar literal matching the field type; `in`
  requires a non-empty list; `isnull` accepts an optional boolean (default `true`).
  Enum literals must be listed in `values`.
- Navigation/default references unknown pages and any other view violation produce
  path-scoped `DADL_INVALID_VIEW` diagnostics.
- Normalized canonical JSON includes `views` only when declared, preserving page order
  in navigation/fields/columns/filters/actions and materializing default filter
  operators.

## Restricted YAML and JSON profile

YAML input uses YAML 1.2 with the following restrictions:

- mapping keys MUST be strings (quoted numeric/boolean keys are allowed; unquoted
  non-string scalars and complex keys are rejected);
- anchors and aliases are rejected;
- custom tags (and explicit tags generally) are rejected;
- duplicate mapping keys are rejected;
- only plain scalars, quoted scalars, block scalars, sequences, and mappings are
  accepted;
- plain scalars are resolved only as null, boolean (`true`/`false` with YAML core
  case forms), decimal integer, decimal number, or string; dates and timestamps are
  kept as strings and never implicitly converted.

JSON input is accepted as an alternative authoring format with duplicate-key detection
and exact decimal literal preservation. YAML and JSON documents that describe the same
model produce identical canonical JSON from `--print-model`.

## Normalized Application Model

The CLI normalizes a valid document into a typed model:

- entities and fields are ordered lexicographically by name;
- every field carries `required` and `unique`, materialized to `false` when omitted;
- enum `values` preserve declaration order;
- entities have ids `entity:<explicit-id>` when `id` is declared, otherwise
  `entity:<name>`; fields have ids `field:<explicit-id>` when `id` is declared,
  otherwise `field:<entity>.<field>`;
- `type` names are lowercase strings;
- defaults are serialized as their typed values (booleans, integers, strings);
- computed fields include their `computed` expression string in canonical JSON; stored
  fields omit `computed`; materialized computed fields also include
  `"materialized": true`, omitted when false;
- optional `permissions` is serialized with `user_entity`, `role_field`,
  `role_name_field`, and normalized `policies` action role lists;
- optional `workflows` is serialized by entity with `field`, `initial`, ordered
  `transitions`, optional `guard`/`roles`, and typed `set` assignments;
- optional `views` is serialized with `default`, navigation items, and pages
  (`table`/`form`/`card`) including normalized operators and typed conditions;
  `theme`, `components`, and page `sections` are omitted when absent and serialized
  when declared.

Example:

```json
{
  "version": 1,
  "application": { "id": "issue-tracker", "name": "Issue Tracker" },
  "entities": {
    "issue": {
      "id": "entity:issue",
      "fields": {
        "status": {
          "id": "field:issue.status",
          "type": "enum",
          "required": false,
          "unique": false,
          "values": ["open", "done"]
        }
      }
    }
  }
}
```
