# Plan

## Approach

1. Model: add `set_expressions` to `WorkflowTransitionModel` (default/skip empty).
2. Analyzer: parse set mappings `{expression: "..."}`, compile/type-check in policy
   environment, populate `set_expressions`; add tests.
3. Runtime: evaluate expressions after literal set and before guard using proposed
   record context; convert to DataValue; update inspect output; add runtime test.
4. Docs: language/runtime/roadmap updates.

## Affected files

- `crates/dadl-model/src/lib.rs`
- `crates/dadl-analyzer/src/lib.rs`
- `crates/dadl-runtime/src/workflow.rs`
- `crates/dadl-devtools/src/inspect.rs`
- `crates/dadl-runtime/tests/runtime_api.rs`
- `docs/language.md`, `docs/runtime.md`, `docs/roadmap.md`

## Documentation impact

- `docs/language.md`: workflow `set` literal or `{expression: "..."}` syntax/type rules.
- `docs/runtime.md`: transition actions apply literals then expressions before guards.
- `docs/roadmap.md`: R-03 non-literal actions done; audit retention/export/history UI
  remains.

## Decisions and alternatives

- Separate `set_expressions` map avoids breaking `set: BTreeMap<String, DefaultValue>`
  serialization/consumers and keeps literal-only canonical JSON unchanged.
- Mapping shape avoids ambiguous literal strings and is extensible.
- Sequential sorted evaluation gives deterministic dependencies among set fields;
  guard runs last on full proposed record.

## Compatibility, risks, rollback

- Existing literal-only workflows unchanged in validation/runtime/canonical JSON.
- Risk: expression result type conversion; strict analyzer type check + runtime
  conversion errors rollback safely.
- Rollback: remove field/analyzer/runtime/tests/docs.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `pnpm --dir apps/website test` and build
- OpenSpec/SDD checks
