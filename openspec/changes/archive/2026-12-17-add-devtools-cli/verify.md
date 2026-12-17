# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-analyzer/**, crates/dadl-devtools/**, crates/dadl-cli/**, templates/**, docs/devtools.md, README.md

Planning fingerprint: `sha256:ec1fd03f685cb6804f57c6632fb5562a9431b71a2bbcadce9c640d0f80ff909c`

Implementation fingerprint: `sha256:9cba593671f2591ec6a5336f72d38853c05910fbcac0a16b4ca894a2428f67a6`

## Acceptance criteria

- [x] `dadl inspect` prints human summary and JSON inspection report for valid models; invalid models report diagnostics with exit 1 - evidence: CLI test `inspect_human_and_json_outputs` verifies human sections (counts, permissions, workflows, views, computed) and JSON fields (`application_id`, counts, policies, workflow transitions, views pages); invalid fixture exits 1 with `DADL_INVALID_VALUE`.
- [x] `dadl graph` prints human/JSON/Mermaid computed dependency graphs with evaluation order/dependencies/external inputs - evidence: `graph_human_json_and_mermaid_outputs` asserts human evaluation order/deps/inputs, JSON nodes/external inputs, and Mermaid `flowchart LR` edge `order_subtotal --> order_doubled`.
- [x] `dadl eval` compiles/evaluates expressions against an entity environment with typed context; success reports type/references/value and failures exit 1 with structured/human errors - evidence: `eval_debugger_success_and_errors` verifies automatic computed-field evaluation (`subtotal * 2` -> 42 decimal with context price/quantity), computed greeting, issue reference null-shape fallback, and structured errors for unknown entity, invalid context JSON, invalid expression, wrong context type.
- [x] `dadl init` writes valid `blank`/`issue-tracker` `dadl.yaml` templates and refuses to overwrite existing output - evidence: `init_creates_templates_and_refuses_overwrite` runs init for both templates, checks with `dadl check` (`OK: my-app`, `OK: issue-tracker`), asserts overwrite exit 1 with sentinel preserved, invalid template usage exit 2.
- [x] Docs/README updated; workspace/frontend/CLI tests and SDD checks pass - evidence: new `docs/devtools.md`, README usage/docs link; fmt/clippy/cargo test 133 passed, web runtime 7 passed, OpenSpec/sdd-state checks pass.

## OpenSpec scenarios

### dadl-devtools

- [x] Model inspection and dependency graph commands / Inspect valid model in human and JSON formats - evidence: `inspect_human_and_json_outputs` assertions on issue-tracker example.
- [x] Model inspection and dependency graph commands / Graph model computed dependencies - evidence: `graph_human_json_and_mermaid_outputs` on computed-fields example.
- [x] Expression debugger command / Evaluate expression with context - evidence: `eval_debugger_success_and_errors` JSON/human success cases with decimal and string results and references.
- [x] Expression debugger command / Expression or context error - evidence: same test covers `DADL_UNKNOWN_ENTITY`, `DADL_INVALID_CONTEXT` (invalid JSON/wrong type), `DADL_INVALID_EXPRESSION` exit 1 JSON envelope.
- [x] Project template initialization / Initialize blank and issue-tracker projects - evidence: init test creates both templates in fresh temp dirs and `dadl check` succeeds for each.
- [x] Project template initialization / Refuse to overwrite existing project - evidence: init test writes sentinel into existing `dadl.yaml`, reruns init exit 1, confirms file content unchanged.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 133 tests total (including 4 new devtools CLI tests)
- `cargo test -p dadl-cli`: 11 check + 4 devtools tests passed
- `pnpm --dir apps/web-runtime test`: 7 passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. Additional behavior: `dadl eval` automatically evaluates referenced computed fields in dependency order unless explicitly provided in context.

## Residual gaps

- None for this change. HTTP dev API and DADL Studio editor (next `add-studio` change), runtime model file watching, and browser E2E tooling remain follow-ups.
