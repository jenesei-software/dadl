# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: examples/issue-tracker/**, templates/issue-tracker/**, crates/dadl-cli/tests/**, crates/dadl-runtime/tests/postgres_runtime.rs, docs/runtime.md, docs/web-runtime.md, docs/studio.md, docs/devtools.md, README.md

Planning fingerprint: `sha256:c18dcd0273e67df001143d2589aa45fcab849d29102ade71bff2ea5d2b916d26`

Implementation fingerprint: `sha256:71c4232a4019f5a194a492afc6157f74c3522dd0b4b9a3fe67236df7503149fa`

## Acceptance criteria

- [x] Example model validates; YAML/JSON canonical parity holds; contains 5 entities, project/comment relations, computed fields, permissions, workflow, and 13 view pages - evidence: `dadl check` on YAML/JSON reports `OK: issue-tracker (5 entities)`; CLI `yaml_and_json_print_identical_models` passes; inspect reports `Entities: 5 | Fields: 23 | Computed fields: 6` and `pages=13`; analyzer validation covered by CLI check; project/comment computed fallback eval outputs `No project` and `Anonymous: Hello`.
- [x] Template matches expanded example and `dadl init --template issue-tracker` produces a valid model with 5 entities - evidence: `templates/issue-tracker/dadl.yaml` copied from updated example; `init_creates_templates_and_refuses_overwrite` asserts `OK: issue-tracker (5 entities)`; extra template JSON removed.
- [x] Runtime/CLI/PG/frontend tests pass with updated expectations; docs reflect expanded example - evidence: workspace 150 Rust tests with PostgreSQL passed (PG runtime model modification uses `estimate` field to avoid collision with new `priority`); web-runtime 7 + Studio 4 tests pass; docs runtime/web-runtime/studio/devtools and README updated for entities/views/walkthrough.
- [x] SDD checks pass and change archived/committed - evidence: schema/OpenSpec validation, archived validation, change-size, sdd-state all passed.

## OpenSpec scenarios

### dadl-issue-tracker-example

- [x] Issue Tracker entities relations and rules / Expanded model validates and normalizes - evidence: CLI YAML/JSON check + parity tests; inspect counts 5 entities/23 fields/6 computed/13 pages; permissions policies include project/comment; workflow unchanged 3 transitions.
- [x] Issue Tracker entities relations and rules / Relations and computed fallbacks are valid - evidence: analyzer accepts referenced project/comment computed expressions; CLI `dadl eval` returns `No project` for issue.project_label with null project and `Anonymous: Hello` for comment.summary with null author; existing runtime computed tests pass.
- [x] Issue Tracker views template and documentation / Example views and template stay in sync - evidence: CLI inspect tests assert 13 pages and project/comment permission policies; init template check outputs 5 entities; YAML/JSON parity passes.
- [x] Issue Tracker views template and documentation / Documentation reflects expanded example - evidence: docs/runtime example section lists 5 entities/6 computed/13 pages; docs/web-runtime walkthrough includes Projects/Comments pages and issue priority/project; docs/studio inspector counts 5/23/6/13; docs/devtools inspect snippet updated.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 150 tests total
- `cargo test -p dadl-cli`: 11 cli + 2 dev_command + 5 devtools tests passed
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml` / `.json`: `OK: issue-tracker (5 entities)`
- `cargo run -p dadl-cli -- inspect examples/issue-tracker/dadl.yaml`: 5 entities/23 fields/6 computed/pages=13
- `cargo run -p dadl-cli -- eval` fallback checks: `project_label -> "No project"`, `summary -> "Anonymous: Hello"`
- `pnpm --dir apps/web-runtime test`: 7 passed; `pnpm --dir apps/studio test`: 4 passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. Project/comment use legacy role-list policies (record/field rules remain documented but not applied in example) and comments use separate pages rather than nested issue panels as clarified.

## Residual gaps

- None for this change. Nested comment UI, project/comment demo seed data, and record/field rules in the example remain possible follow-ups.
