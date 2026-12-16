---
name: sdd-start
description: Start a new OpenSpec change with the repository's sdd-loop schema and prepare its specification, clarification, plan, and tasks for review. Use for new features, behavior changes, and bug fixes that need a fresh change. Never implements code.
metadata:
  author: CyrilStrone
  version: "1.0.0"
---

# Start an SDD change

Create a reviewable planning package for a new change. This workflow ends before
implementation and never creates `verify.md`.

## Workflow

1. Read `AGENTS.md` and run `npx --yes @fission-ai/openspec@1.15.0 context --json`.
   Stop if the resolved OpenSpec root is not this project or the `sdd-loop` schema is
   unavailable.
2. Derive a concise kebab-case change name from the request unless the user supplied
   one. If that active or archived name already exists, do not overwrite it.
3. Ask only about ambiguity that materially changes behavior, compatibility,
   architecture, or scope. Record minor assumptions in the artifacts.
4. Create the change explicitly:

   ```bash
   npx --yes @fission-ai/openspec@1.15.0 new change "<change-name>" --schema sdd-loop
   ```

5. Run
   `npx --yes @fission-ai/openspec@1.15.0 status --change "<change-name>" --json`.
   For each planning artifact in dependency order, get its live template and rules
   with:

   ```bash
   npx --yes @fission-ai/openspec@1.15.0 instructions <artifact-id> --change "<change-name>" --json
   ```

   Read completed dependencies again before writing the next artifact. Create
   `proposal`, delta `specs`, `clarify`, `plan`, and `tasks` at the paths returned
   by OpenSpec. Do not create `verify` during planning.
6. Treat `clarify` as a real gate. If a BLOCKER remains unanswered, leave its status
   open, do not create downstream artifacts, and ask for the missing decision.
7. When planning is complete, run:

   ```bash
   npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive
   npx --yes @fission-ai/openspec@1.15.0 status --change "<change-name>"
   ```

## Completion

Report the change name, created artifacts, assumptions, and any blocker. When the
planning package is ready, stop and recommend an explicit
`$openspec-apply-change <change-name>` request. Do not implement code, create
verification, archive, commit, or push in this workflow.
