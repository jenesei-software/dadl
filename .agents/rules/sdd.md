# Spec-Driven Development

DADL specifies behavior with an OpenSpec loop before it is implemented and verified. Behavior lives in `openspec/changes/<change>/` during a change and merges into the permanent capability specs under `openspec/specs/` on archive. The custom workflow schema is `sdd-loop`, defined in `openspec/schemas/sdd-loop/schema.yaml` with its templates.

## Tooling without a package manager

The project does not assume npm, pnpm, or a `package.json`. SDD tooling needs only Node.js:

- Invoke the OpenSpec CLI through pinned `npx --yes @fission-ai/openspec@1.15.0` (never rely on a global install or a bare `openspec` binary).
- Run the repository SDD guards directly with `node scripts/<file>.mjs`.
- Do not add `package.json`, lockfiles, or a package manager just for SDD tooling.

## SDD loop

Follow the phases in order:

1. `specify` - create `proposal.md` and `specs/<capability>/spec.md`.
2. `clarify` - create `clarify.md`; an open BLOCKER stops the workflow.
3. `plan` - create `plan.md` from the actual project structure.
4. `tasks` - create `tasks.md` with small, verifiable steps.
5. `implement` - change code strictly according to the plan.
6. `documentation` - update the docs affected by the change as a task in `tasks.md`.
7. `verify` - create `verify.md` with evidence for every criterion.

Do not guess material requirements. Return a question to `clarify.md` whenever its answer affects behavior, architecture, compatibility, or implementation scope.

## Documentation

Documentation is part of implementation, not a separate artifact or verification gate:

- `plan.md` declares a `Documentation impact` section naming the files to update (README, `AGENTS.md`, `.agents/rules/`, wiki, diagrams) or explicitly stating `None.`;
- `tasks.md` includes a `Documentation` section with verifiable checkboxes whenever the impact is non-empty; omit the section only for `None.`;
- implementation is complete only after the documentation tasks are closed, and the SDD state guard blocks `verify.md` while any task remains open;
- documentation changes that alter the code or workflow are verified with the same evidence rules as code (command output, rendered page, or explicit review note).

## Change budget

A change must stay reviewable and verifiable in one focused cycle:

- at most 4 capabilities (new plus modified) in `proposal.md`;
- at most 24 delta scenarios across `specs/**/*.md`;
- if the budget is exceeded, split the work into sequential changes that each archive before the next starts.

`node scripts/check-change-size.mjs` enforces the budget for changes created on or after 2026-11-09; older active changes are grandfathered.

## Rework protocol

When a bug, missed edge case, or incorrect assumption is discovered:

1. Stop implementation and classify the finding as an implementation mismatch, an incomplete specification, or a changed intent.
2. If the change is still active and its goal is unchanged, update the earliest affected artifact in the same change.
3. Add an entry to the `clarify.md` rework history and add a regression scenario to the delta spec before changing code.
4. Mark an existing `verify.md` as `STALE`, reopen or add affected tasks, and repeat `implement -> verify`.
5. If the intent changed materially, create a separate change.
6. Never edit an archived change. Create a follow-up change that references the archived change and modifies the permanent capability spec.

`verify.md` is current only when all tasks are complete and its planning and implementation fingerprints match the current files.

Each `verify.md` declares `Implementation scope:` as a comma-separated list of repository-relative paths or `directory/**` patterns covering the files the change touched; the implementation fingerprint is computed over exactly those files. Older verifications may declare `Implementation scope: none`, which skips the implementation hash. A change without a scope line fails the state check. This keeps a verification stable when later changes touch other files.

## Commands

- Check SDD state: `node scripts/sdd-state.mjs check`.
- Check change budget: `node scripts/check-change-size.mjs`.
- Validate the schema: `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`.
- Strictly validate OpenSpec: `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`.
- Strictly validate archived changes: `npx --yes @fission-ai/openspec@1.15.0 validate --archived --strict --no-interactive`.
- Print fingerprints for an active change: `node scripts/sdd-state.mjs fingerprint -- <change-name>`.
- Validate/render centralized backlog: `node scripts/backlog.mjs check`, `node scripts/backlog.mjs render`, `node --test scripts/backlog.test.mjs` (`docs/backlog.json` is canonical; generated roadmap pages must not be hand-edited).

The project has no code checks yet. When the project defines them, run them together with the SDD checks above.

## Project SDD skills

- Use `$sdd-start` for a new behavior change that needs a fresh `sdd-loop` change.
- Use `$sdd-rework` when a bug, missed edge case, failed verification, or incorrect assumption returns work to the loop.
- Use `$sdd-verify` only after implementation tasks are complete and evidence is ready.

These skills own the project-specific transitions. Generated `$openspec-*` skills remain available for lower-level OpenSpec operations. Create every change with `--schema sdd-loop`.
