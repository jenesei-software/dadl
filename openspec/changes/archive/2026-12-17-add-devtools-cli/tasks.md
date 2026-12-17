# Tasks

## 1. Implementation

- [x] 1.1 Expose analyzer `entity_type_environment` helper and create `dadl-devtools` crate with inspect/graph/eval/templates modules and embedded root templates; verification: crate compiles and unit/API behavior is available.
- [x] 1.2 Add `dadl inspect`, `dadl graph`, `dadl eval`, and `dadl init` CLI commands with human/JSON/Mermaid outputs, error envelopes, exit codes, and overwrite protection; verification: `cargo check -p dadl-cli` succeeds.
- [x] 1.3 Add CLI tests for inspect/graph/eval/init (valid, invalid, templates) and verify existing check tests; verification: `cargo test -p dadl-cli` passes.
- [x] 1.4 Run full workspace/frontend regression checks; verification: all pass.

## 2. Documentation

- [x] 2.1 Create `docs/devtools.md` with inspect/graph/eval/init reference, examples, templates, and dev workflow.
- [x] 2.2 Update README with new CLI commands/docs link and Stage 9 status.

## 3. Verification

- [x] 3.1 Run quality gate: Rust fmt/clippy/tests with PostgreSQL and frontend `pnpm test`/build; verification: all exit `0`.
- [x] 3.2 Run `node scripts/check-change-size.mjs`, schema validation, OpenSpec strict validation, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
