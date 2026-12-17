# Tasks

## 1. Implementation

- [x] 1.1 Update analyzer entity/field property allowlists to accept optional `id` and add `validate_optional_id` (`DADL_INVALID_TYPE` non-string, `DADL_INVALID_ID` format `^[a-z][a-z0-9_-]*$`); verification: analyzer tests for valid and invalid explicit ids pass.
- [x] 1.2 Normalize explicit ids to `entity:<id>` / `field:<id>`, keep omitted ids as `entity:<name>` / `field:<entity>.<field>`, and enforce entity/field normalized id uniqueness with `DADL_DUPLICATE_ID`; verification: analyzer tests cover explicit, omitted, duplicate explicit/derived, and rename-stability cases.
- [x] 1.3 Add `examples/stable-ids/dadl.yaml` and equivalent `dadl.json` with explicit entity/field ids; verification: `cargo run -p dadl-cli -- check examples/stable-ids/dadl.yaml` exits `0` and YAML/JSON `--print-model` output is identical.
- [x] 1.4 Add CLI integration tests for explicit stable ids and analyzer unit tests for YAML/JSON equivalence with explicit ids; verification: `cargo test -p dadl-analyzer` and `cargo test -p dadl-cli --test cli` pass.

## 2. Documentation

- [x] 2.1 Update `docs/language.md` with optional entity/field `id` syntax, format, normalization, uniqueness, rename semantics, and example; verification: docs match implemented diagnostics/normalized ids.
- [x] 2.2 Update `docs/diagnostics.md` with `DADL_INVALID_ID` and `DADL_DUPLICATE_ID`, and update `docs/data-engine.md` §6/§9 status for explicit stable ids; verification: docs mention new codes and no longer claim explicit stable ids are absent.

## 3. Verification

- [x] 3.1 Run code quality gate: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; verification: all exit `0`.
- [x] 3.2 Run CLI acceptance checks for `examples/stable-ids` and existing `examples/issue-tracker`; verification: valid outputs/exit codes and byte-identical YAML/JSON model output.
- [x] 3.3 Run SDD checks: `node scripts/check-change-size.mjs`, `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`, `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
