---
name: sdd-verify
description: Verify a fully implemented sdd-loop change, write evidence for every acceptance criterion and scenario, refresh planning and implementation fingerprints, and run the complete project checks. Never implements or archives the change.
metadata:
  author: CyrilStrone
  version: "1.0.0"
---

# Verify an SDD change

Create or refresh `verify.md` only after implementation is complete. Verification is
evidence collection, not a confidence statement.

## Preconditions

1. Read `AGENTS.md`. Select the named active change, infer it from conversation, or
   auto-select it only when there is exactly one active change.
2. Run
   `npx --yes @fission-ai/openspec@1.15.0 status --change "<change-name>" --json`
   and confirm its schema is `sdd-loop`.
3. Read every planning artifact, the relevant implementation, and the tests. Confirm
   that `tasks.md` exists and contains no open `- [ ]` checkbox, including the
   `Documentation` section when the plan lists documentation impact. If implementation,
   documentation, or tasks are incomplete, stop and recommend
   `$openspec-apply-change <change-name>`.
4. Get the current verification template and rules:

   ```bash
   npx --yes @fission-ai/openspec@1.15.0 instructions verify --change "<change-name>" --json
   ```

## Collect evidence

Run the checks that can execute before a CURRENT `verify.md` exists:

```bash
node scripts/sdd-state.mjs check
node scripts/check-change-size.mjs
npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose
npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive
npx --yes @fission-ai/openspec@1.15.0 validate --archived --strict --no-interactive
```

Also run the project's own code checks when the repository defines any, plus every
criterion-specific or scenario-specific check required by the planning artifacts. Do
not mark a criterion passed unless a concrete test, command, log, or observation
proves it.

If a required check fails, create or update `verify.md` with `Status: STALE`, record
the failure and residual gap, and stop. Do not repair code inside this workflow.

## Write current verification

1. Determine the cycle from the change's rework history; use cycle `1` when no rework
   cycle has been recorded.
2. List the implementation files this change touched and write them as the
   `Implementation scope` line: comma-separated repository-relative paths, or a
   `directory/**` pattern. Use:

   ```bash
   git diff --name-only <base>..HEAD
   ```

   `Implementation scope: none` is only for a verification that later changes are
   expected to outdate; do not use it for a fresh change.

3. After all evidence-producing commands finish, print the current hashes. The command
   reads the scope from `verify.md` when it exists, so write the scope line first and
   then compute the fingerprint over that scope:

   ```bash
   node scripts/sdd-state.mjs fingerprint -- "<change-name>"
   ```

4. Create or replace `verify.md` using the resolved OpenSpec template. Set the status
   to `CURRENT`, write the positive integer cycle, the `Implementation scope` line and
   both exact `sha256:` values, and cover every proposal acceptance criterion and every
   OpenSpec scenario. Record all executed checks, deviations, and residual gaps.
5. Run the final gate - the SDD checks above plus the project's own checks when they
   exist:

   ```bash
   node scripts/sdd-state.mjs check
   node scripts/check-change-size.mjs
   npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose
   npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive
   npx --yes @fission-ai/openspec@1.15.0 validate --archived --strict --no-interactive
   ```

   If this fails because a command changed a tracked implementation or planning file,
   investigate, recompute the fingerprints once, update the evidence, and rerun the
   gate once. Otherwise mark verification `STALE`, report the failure, and stop.

## Completion

Report the change, cycle, evidence summary, fingerprints, deviations, residual gaps,
and final gate result. When everything passes, recommend
`$openspec-archive-change <change-name>`. Do not edit implementation or planning
artifacts, archive, commit, or push in this workflow.
