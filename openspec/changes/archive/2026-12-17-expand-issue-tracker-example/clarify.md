# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Entities/fields** -> decision: add project (name required, description text, owner user ref, status enum planning/active/completed, computed owner_label); add comment (body text required, issue issue ref, author user ref, computed author_label, summary); extend issue with project ref, priority enum low/medium/high default medium, computed project_label; keep role/user/issue existing fields and computed display/assignee_label unchanged.
- **Computed expressions** -> decisions: `project_label: 'coalesce(project.name, "No project")'`, `owner_label: 'coalesce(owner.name, "Unassigned")'`, `author_label: 'coalesce(author.name, "Anonymous")'`, `summary: 'concat(coalesce(author.name, "Anonymous"), ": ", body)'`.
- **Permissions** -> decision: keep legacy role lists; add project/comment policies: read/create/update [admin, member], delete [admin]; existing role/user/issue policies and workflow unchanged.
- **Views** -> decision: navigation Issues/Projects/Comments/Users/Roles; add 6 pages project_list/form/detail + comment_list/form/detail; extend issue_list columns/filters/forms/card with priority and project/project_label; total 13 pages.
- **Template** -> decision: `templates/issue-tracker/dadl.yaml` matches `examples/issue-tracker/dadl.yaml`; no separate template JSON.
- **Tests** -> decision: update CLI example entity counts (5), inspect counts (5 entities/23 fields/6 computed/13 pages), init template check (5 entities); update PG runtime test added-field name from `priority` to `estimate` to avoid duplicate YAML key; keep existing runtime/permission/workflow tests passing with additive fields.
- **Docs** -> decision: update runtime/web-runtime/studio/devtools example counts/walkthrough mentions of navigation/projects/comments/13 pages.
- **Out of scope** -> decision: no runtime/language behavior changes; no nested comments UI; legacy permissions kept.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Nested comments in issue detail UI | UX convenience | Separate Comments pages provided | architect |
| Seed demo projects/comments | Immediate showcase data | Actor bootstrap only; create via UI/API | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
