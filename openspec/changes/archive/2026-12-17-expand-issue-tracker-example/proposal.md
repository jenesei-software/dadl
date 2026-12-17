## Goal

Expand the Issue Tracker example to the target from `docs/concept.md` §8: add
`project` and `comment` entities and relations, extend issue fields/computed
expressions, permissions, navigation/views for projects/comments, and keep the
init template, tests, and docs in sync.

## Context

The example currently has `role`, `user`, and `issue` with computed fields,
permissions, workflow, and views. The concept's target Issue Tracker includes Project
and Comment entities with relationships between issues/projects/users, task table,
forms, filters, computed values, workflow, and permissions. This change completes the
example model/views and updates dependent tests/docs.

## In scope / out of scope

### In scope

- Example entities:
  - retain `role`, `user`, `issue`, workflow, computed `display`/`assignee_label`;
  - add `issue.project` reference (target `project`), `issue.priority` enum
    `[low, medium, high]` default `medium`, computed `issue.project_label`
    (`coalesce(project.name, "No project")`);
  - add `project` entity: required `name`, `description` text, `owner` reference user,
    `status` enum `[planning, active, completed]`, computed `owner_label`
    (`coalesce(owner.name, "Unassigned")`);
  - add `comment` entity: required `body` text, `issue` reference issue, `author`
    reference user, computed `author_label` (`coalesce(author.name, "Anonymous")`),
    computed `summary` (`concat(coalesce(author.name, "Anonymous"), ": ", body)`).
- Permissions: add `project` and `comment` policies with `admin`/`member`
  read/create/update and admin-only delete (legacy role lists retained).
- Views: navigation `Issues`, `Projects`, `Comments`, `Users`, `Roles`; add
  project/comment table+form+card pages; extend issue list/form/card with `priority`
  and `project`/`project_label` while preserving existing filters/actions/conditions.
- Update both `examples/issue-tracker/dadl.yaml` and `.json` in parity; update
  `templates/issue-tracker/dadl.yaml` from the example.
- Tests: update CLI example count/assertion/inspect tests; update PG runtime test
  added-field name to avoid collision with new `priority` field; existing runtime
  tests remain green with extra fields/policies/views.
- Docs: update `docs/runtime.md`, `docs/web-runtime.md`, `docs/studio.md`,
  `docs/devtools.md` example counts/walkthrough mentions.

### Out of scope

- New runtime features or schema changes to DADL language/engines.
- UI for nested comments inside issue detail (comments have their own views/pages).
- Record-level/field-level rules in the example (kept legacy role lists for
  compatibility; syntax documented in `docs/language.md`).
- Seed data script beyond existing `dadl dev` actor bootstrap.

## Acceptance criteria

- [ ] Example model validates; YAML/JSON canonical parity holds; contains 5 entities,
      project/comment relations, computed fields, permissions, workflow, and 13 view
      pages.
- [ ] Template matches expanded example and `dadl init --template issue-tracker`
      produces a valid model with 5 entities.
- [ ] Runtime/CLI/PG/frontend tests pass with updated expectations; docs reflect the
      expanded example.
- [ ] SDD checks pass and change archived/committed.

## Capabilities

### New Capabilities

- `dadl-issue-tracker-example`: target Issue Tracker example model completeness
  (entities/relations/computed/permissions/workflow/views/template/docs).

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- Existing issue `display`/`assignee_label` expressions and workflow remain unchanged
  to preserve behavior/tests.
- Project/comment policies use legacy role lists; admin/member roles seeded by
  `dadl dev` continue to work.
- View count increases from 7 to 13 pages (project/comment table/form/card added).
