# Plan

## Approach

1. **Analyzer helper** (`crates/dadl-analyzer/src/lib.rs`):
   - expose `pub fn entity_type_environment(model, entity_name) -> Option<TypeEnvironment>`
     using existing `field_env_type` cycle-guarded reference object typing.
2. **New crate `crates/dadl-devtools`**:
   - `Cargo.toml` deps: dadl-analyzer, dadl-dependencies, dadl-expressions,
     dadl-model, serde, serde_json; workspace member + workspace dependency path.
   - `inspect.rs`: `InspectReport`/entity/field/permissions/workflow/views report
     structs serializable; `inspect_model`.
   - `graph.rs`: `GraphReport`/`EntityGraphReport`/`GraphNodeReport`; compile computed
     expressions from model, build `DependencyGraph`, capture references/external
     inputs/internal deps/evaluation order; `dependency_graph` returns `ToolError`.
   - `eval.rs`: `EvalReport`; compile expression against analyzer type environment;
     convert JSON context by field types (null reference shape fallback), evaluate,
     serialize `ExprValue`; `ToolError` with stable codes; `evaluate_expression`.
   - `templates.rs`: `Template { name, description, source }`, `TEMPLATES` with
     `blank`/`issue-tracker` embedded via `include_str!("../../../templates/...")`,
     `template_by_name`.
   - `error.rs`/lib exports.
3. **Templates**:
   - root `templates/blank/dadl.yaml` minimal model; root
     `templates/issue-tracker/dadl.yaml` copy of Issue Tracker example.
4. **CLI** (`crates/dadl-cli/src/main.rs`, `Cargo.toml`):
   - add `dadl-devtools` dep;
   - subcommands `init`, `inspect`, `graph`, `eval` with clap enums
     (`TemplateName`, `GraphFormat`, existing `OutputFormat`);
   - validation loading helper reusing `check_path`; human/JSON/Mermaid emitters;
   - `init` writes template file with existence/IO checks;
   - JSON eval success/error envelope and human outputs; exit codes 0/1/2.
5. **Tests**:
   - CLI tests in `crates/dadl-cli/tests/cli.rs`: inspect human/JSON on issue-tracker
     example; graph human/JSON/Mermaid on computed-fields example and simple chain;
     eval with typed context/date/decimal/reference fallback and errors (unknown
     entity/expression/context); init blank & issue-tracker to unique temp dirs then
     `dadl check`, overwrite refusal; existing check tests stay green.
6. **Docs**:
   - new `docs/devtools.md`: commands, examples, templates, JSON schemas, workflow;
   - README usage/docs link; maybe docs/language link to templates; no other docs.

## Affected files and modules

- `Cargo.toml`, `Cargo.lock`
- `crates/dadl-analyzer/src/lib.rs`
- `crates/dadl-devtools/**`
- `crates/dadl-cli/Cargo.toml`, `crates/dadl-cli/src/main.rs`,
  `crates/dadl-cli/tests/cli.rs`
- `templates/blank/dadl.yaml`, `templates/issue-tracker/dadl.yaml`
- `docs/devtools.md`, `README.md`

## Documentation impact

- `docs/devtools.md` (new): inspect/graph/eval/init reference, output examples,
  templates and dev workflow; link from README.

## Decisions and alternatives

- **Shared devtools crate** -> avoids duplicating model inspection/eval/graph logic
  between CLI and upcoming Studio API.
- **Typed context conversion** -> expression debugger mirrors computed evaluation
  types (decimal/date/reference null shapes) rather than using loose JSON strings.
- **Human + JSON + Mermaid formats** -> terminal, machine, and docs/diagram use cases
  without extra crates.
- **Embedded templates** -> binary works outside the repository without runtime file
  lookup; tests validate template documents.

## Compatibility, risks, and rollback

- **Compatibility:** existing `dadl check` behavior unchanged; new commands additive.
- **Risk: expression context conversion** -> explicit field-type mapping and null
  reference shapes; tests cover invalid context/compile/eval errors.
- **Risk: template overwrite** -> `dadl.yaml` existence check; temp-dir tests verify
  refusal leaves content intact.
- **Rollback:** remove new crate/commands/templates/docs; analyzer helper additive.

## Open assumptions

- `clarify.md` records command formats/semantics; HTTP dev API/Studio follow-up is a
  separate change.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL`
- `cargo test -p dadl-cli` / `cargo test -p dadl-devtools`
- `pnpm --dir apps/web-runtime test` / build (regression)
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
