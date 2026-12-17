# dadl-issue-tracker-example Specification

## Purpose

Define the target Issue Tracker showcase model from `docs/concept.md`: entities,
relations, computed fields, permissions, workflow, views, template, and docs kept in
sync across YAML/JSON.

## Requirements

### Requirement: Issue Tracker entities relations and rules

The example MUST declare `role`, `user`, `project`, `issue`, and `comment` entities.
Issue MUST reference `project` and include `priority` (default `medium`) plus computed
`project_label`; project MUST include owner reference and computed `owner_label`;
comment MUST reference issue/user and computed `author_label`/`summary`. Permissions
MUST cover all entities for admin/member roles and retain the issue workflow
`open -> in_progress -> done` with transition roles and resolution set action.

#### Scenario: Expanded model validates and normalizes

- **WHEN** the Issue Tracker YAML/JSON example is analyzed
- **THEN** it has 5 entities, emits canonical equivalent models, includes project/comment relations, 6 computed fields, policies for all entities, and the issue workflow

#### Scenario: Relations and computed fallbacks are valid

- **WHEN** project/comment references are null
- **THEN** computed `project_label`/`owner_label`/`author_label`/`summary` expressions type-check and use fallback labels

### Requirement: Issue Tracker views template and documentation

The example views MUST expose navigation `Issues`, `Projects`, `Comments`, `Users`,
`Roles` with table/form/card pages for projects/comments and updated issue views
(priority/project columns and form fields), totaling 13 pages. The issue-tracker
template MUST match the example YAML; CLI example/inspect tests and docs walkthroughs
MUST reflect 5 entities, fields/computed counts, and new pages.

#### Scenario: Example views and template stay in sync

- **WHEN** `dadl check`/`inspect` runs on the example and `dadl init --template issue-tracker` runs
- **THEN** views report 13 pages with new navigation/pages, inspect reports 5 entities/23 fields/6 computed fields, and initialized template validates as 5 entities

#### Scenario: Documentation reflects expanded example

- **WHEN** a developer follows runtime/web-runtime/studio/devtools walkthrough docs
- **THEN** they see the expanded entities, issue fields, permissions, and project/comment pages
