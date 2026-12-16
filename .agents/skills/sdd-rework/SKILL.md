---
name: sdd-rework
description: Return an OpenSpec SDD change to the correct phase after a bug, missed edge case, failed verification, or incorrect assumption. Updates planning and invalidates stale verification before implementation; never fixes code itself.
metadata:
  author: CyrilStrone
  version: "1.0.0"
---

# Rework an SDD change

Turn a new finding into an auditable next implementation cycle. This is a planning
workflow: prepare the loop, then stop before editing code.

## Select and classify

1. Read `AGENTS.md`. Identify the referenced change from the request or conversation.
   If none is clear, run `npx --yes @fission-ai/openspec@1.15.0 list --json`;
   auto-select only when exactly one active change matches.
2. Record the observed failure and classify it:
   - **Implementation mismatch**: the requirement is correct, but code violates it.
   - **Incomplete specification**: required behavior or an edge case is absent or vague.
   - **Changed intent**: the requested behavior is materially different from the
     approved change.
3. Determine whether the relevant change is active or archived. Never edit anything
   below `openspec/changes/archive/`.

## Active change

1. Run
   `npx --yes @fission-ai/openspec@1.15.0 status --change "<change-name>" --json`
   and read all existing artifacts reported by the command.
2. If `verify.md` exists, change its `Status` to `STALE` before changing upstream
   artifacts. Preserve its previous evidence for the audit trail.
3. Append a row to the `clarify.md` rework history. Increment the cycle and record the
   trigger, classification, return phase, invalidated artifacts, and regression
   scenario name.
4. Add a regression scenario to the affected delta spec before implementation. For an
   implementation mismatch, preserve the requirement's meaning. For an incomplete
   specification, update the requirement and its scenarios explicitly.
5. Update the earliest affected artifact and every downstream artifact that is now
   inconsistent. Reopen or add concrete tasks. Update `plan.md` only when the
   technical approach changed.
6. Run strict OpenSpec validation and `node scripts/sdd-state.mjs check`. The state
   guard may intentionally remain red while tasks are open and `verify.md` is stale;
   report that as the expected rework state rather than as completed verification.
7. Stop and recommend `$openspec-apply-change <change-name>`.

## Archived change or changed intent

Create a distinct follow-up change with `--schema sdd-loop`; do not modify history.
Reference the archived change in the proposal. Read the permanent capability spec and
express altered behavior as a complete `MODIFIED Requirement` with the regression
scenario. Prepare the remaining planning artifacts using live instructions returned
by `npx --yes @fission-ai/openspec@1.15.0 instructions` and stop before
implementation.

## Completion

Report the classification, selected return phase, changed artifacts, invalidated
evidence, regression scenario, and next apply command. Do not edit implementation
code, create a CURRENT verification, archive, commit, or push.
