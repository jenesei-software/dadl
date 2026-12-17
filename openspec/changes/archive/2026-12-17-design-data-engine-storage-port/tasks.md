# Tasks

## 1. Implementation

- [x] 1.1 Create `docs/data-engine.md` with the Data Engine boundary, provider-neutral storage port operations, adapter capability descriptor, transaction and optimistic concurrency semantics, typed query rules, and stable error taxonomy; verification: every requirement/scenario in `specs/dadl-data-port/spec.md` maps to a section.
- [x] 1.2 Document the hybrid relational mapping for every MVP type and constraint, reserved platform columns (`_id`, `_version`, `_extra`), references/foreign keys, enum `text + CHECK`, JSONB policy, isolation model, `_dadl` system tables, and stable-id rename limitation; verification: every requirement/scenario in `specs/dadl-schema-mapping/spec.md` maps to a section.
- [x] 1.3 Document schema plan generation and classification, additive/backfill/destructive apply rules, destructive opt-in, migration history/activation, and rename/type-change policy; verification: every requirement/scenario in `specs/dadl-schema-migrations/spec.md` maps to a section.
- [x] 1.4 Document computed-field policy (virtual by default, no filter/sort in v1, no implicit materialization), follow-up changes, and adapter conformance checklist; verification: every requirement/scenario in `specs/dadl-computed-field-policy/spec.md` maps to a section.
- [x] 1.5 Add a spec-coverage table to `docs/data-engine.md` linking each capability and requirement to its normative section; verification: all four capabilities and all requirements from the delta specs appear in the table.

## 2. Documentation

- [x] 2.1 Add `docs/data-engine.md` to the Documentation list in `README.md`; verification: the link target exists and the document is listed alongside the existing docs.
- [x] 2.2 Update `README.md` or `docs/data-engine.md` with any cross-references needed from existing docs (`docs/concept.md`, `docs/language.md`); verification: existing links remain valid and no contradictory statements remain.

## 3. Verification

- [x] 3.1 Run documentation checks: verify README link target exists, review the spec-coverage table against all delta specs, and confirm no code/dependency files changed; verification: review notes in `verify.md` show complete coverage and `git diff` contains only docs/README/OpenSpec planning files.
- [x] 3.2 Run SDD checks: `node scripts/check-change-size.mjs`, `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`, `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
