# Tasks

## 1. Implementation

- [x] 1.1 Bootstrap the Rust workspace (`Cargo.toml` and `crates/dadl-{model,parser,analyzer,cli}` stubs) with `clap`, `serde`, `serde_json`, and `yaml-rust2`; verification: `cargo metadata --no-deps` succeeds and lists the four packages.
- [x] 1.2 Implement `dadl-model` typed structures for `ApplicationModel`, `ApplicationMeta`, `EntityModel`, `FieldModel`, `FieldType`, constraints, `DefaultValue`, canonical ordering, and `Diagnostic`; verification: `cargo test -p dadl-model` covers default materialization and canonical serialization.
- [x] 1.3 Implement restricted YAML loading in `dadl-parser` using `yaml-rust2` events, rejecting non-string keys, anchors/aliases, custom tags, duplicate keys, and implicit date conversion; verification: parser unit tests assert each rejected construct.
- [x] 1.4 Implement JSON loading in `dadl-parser` with duplicate-key rejection and a shared raw value tree; verification: parser unit tests assert duplicate JSON keys fail and valid JSON loads.
- [x] 1.5 Implement `dadl-analyzer` structural validation and normalization for root/version/application/entities/fields/types; verification: analyzer tests cover valid minimal documents, missing/unknown root keys, invalid entity names, and unknown field types/properties.
- [x] 1.6 Implement constraints, defaults, enum values, and reference resolution in `dadl-analyzer`, collecting all independent errors with stable paths/codes and deterministic sorting; verification: analyzer tests cover enum/reference rules, invalid defaults, unknown targets, and multiple concurrent errors.
- [x] 1.7 Implement `dadl-cli` `check` command with `.yaml`/`.yml`/`.json` selection, human output, `--format json`, `--print-model`, and exit codes `0`/`1`/`2`; verification: `cargo test -p dadl-cli` passes.
- [x] 1.8 Add `examples/issue-tracker/dadl.yaml` and equivalent `dadl.json` plus `examples/invalid/*.yaml` fixtures for each error family; verification: `dadl check` returns `0` for valid fixtures and `1` with expected path/code for invalid fixtures.
- [x] 1.9 Add CLI integration tests in `crates/dadl-cli/tests/cli.rs` covering valid/invalid exit codes, human/JSON output, model printing, YAML/JSON model equality, and usage errors; verification: `cargo test -p dadl-cli --test cli` passes.
- [x] 1.10 Write `docs/language.md`, `docs/diagnostics.md`, and a short `README.md` documenting the MVP language, restricted profile, diagnostic contract, and `dadl check` usage; verification: documentation covers every implemented type, constraint, code family, and exit code from the specs.

## 2. Verification

- [x] 2.1 Run the Rust quality gate: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; verification: all commands exit `0`.
- [x] 2.2 Run the CLI acceptance checks from `plan.md` against `examples/issue-tracker` and `examples/invalid`; verification: valid YAML/JSON exit `0`, YAML/JSON `--print-model` output is byte-identical, invalid fixtures exit `1` with documented paths/codes, and JSON output matches the contract.
- [x] 2.3 Run SDD checks: `node scripts/sdd-state.mjs check`, `node scripts/check-change-size.mjs`, `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`; verification: all exit `0`.
