# Plan

## Approach

Build the smallest Rust workspace that implements the specified vertical slice:

1. **Workspace bootstrap** at the repository root with a single binary package and three
   library crates. Keep normalizer logic inside `dadl-analyzer` for now; split it later
   only if the code proves it needs a separate crate.
2. **`dadl-model`** owns the typed Application Model, canonical ordering, and the
   diagnostic contract (`Severity`, stable code, path, message).
3. **`dadl-parser`** loads `.yaml`/`.yml` through a restricted YAML 1.2 event parser and
   `.json` through `serde_json`, producing one internal raw value tree with source
   context. It enforces the YAML profile (string keys, no anchors/aliases, no custom
   tags, no duplicate keys, no implicit date conversion).
4. **`dadl-analyzer`** converts the raw tree into the typed Application Model,
   materializes defaults, resolves references, validates constraints/defaults, and
   collects all independent diagnostics in deterministic order.
5. **`dadl-cli`** provides `dadl check <path> [--format human|json] [--print-model]`
   with deterministic exit codes `0`/`1`/`2`.
6. **Examples and documentation** cover a valid Issue Tracker description in YAML and
   equivalent JSON, invalid fixtures for each error family, and concise language and
   diagnostics documentation under `docs/`.

## Affected files and modules

- `Cargo.toml`: workspace manifest with shared workspace dependencies and settings.
- `crates/dadl-model/src/lib.rs`: typed model structs, `FieldType`, constraints,
  `DefaultValue`, canonical serialization helpers, diagnostic types and codes.
- `crates/dadl-parser/src/lib.rs`: format detection, restricted YAML parser using
  `yaml-rust2` event API, JSON duplicate-key-safe loader, raw value tree and parse
  diagnostics.
- `crates/dadl-analyzer/src/lib.rs`: structural and semantic validation, normalization,
  reference resolution, deterministic diagnostic sorting, public `check_document` API.
- `crates/dadl-cli/src/main.rs`: `clap`-based argument parsing, human/JSON renderers,
  model printing, exit-code mapping.
- `crates/dadl-cli/tests/cli.rs`: end-to-end command tests using fixtures.
- `examples/issue-tracker/dadl.yaml`, `examples/issue-tracker/dadl.json`: canonical
  valid example pair.
- `examples/invalid/*.yaml`: invalid fixtures for root, entity, field, constraint,
  reference, YAML-profile, and semantic-default errors.
- `docs/language.md`: MVP language reference and restricted YAML/JSON profile.
- `docs/diagnostics.md`: diagnostic shape, path notation, and stable codes.
- `README.md`: short project status, toolchain requirements, and `dadl check` usage.

## Decisions and alternatives

- **YAML parser: `yaml-rust2` event API** instead of `serde_yaml`/`serde_yml`.
  `serde_yaml` is unmaintained, and serde-based deserializers hide anchors, tags,
  duplicate keys, and implicit scalar resolution needed for the restricted profile.
  Walking parser events lets us reject unsupported constructs explicitly and keep
  string/int/decimal/boolean resolution under our control. JSON uses `serde_json` with
  a custom map visitor to reject duplicate keys.
- **Four crates, not fourteen.** `dadl-model`, `dadl-parser`, `dadl-analyzer`,
  `dadl-cli` match the concept's near-term core without creating empty placeholder
  crates for later engines.
- **Deterministic canonical model.** Entities and fields are exposed as ordered maps
  (lexicographic by name), enum values preserve declaration order, struct field order is
  fixed, and canonical JSON is serialized from the typed model. This makes YAML/JSON
  equivalence directly testable.
- **Typed default values.** Defaults are stored as a typed `DefaultValue` enum
  (`String`, `Integer(i64)`, `Decimal(String)`, `Boolean(bool)`, `Date(String)`,
  `DateTime(String)`) rather than raw JSON floats. `decimal` is kept as a canonical
  decimal literal to avoid floating-point precision drift; date/datetime validation
  requires quoted strings in YAML.
- **Diagnostic codes and paths.** Codes use stable upper-snake prefixes such as
  `DADL_PARSE_*`, `DADL_MISSING_*`, `DADL_UNKNOWN_*`, `DADL_INVALID_*`. Path `$`
  denotes the document root; mapping keys append `.name` and sequence indexes append
  `.0`. Parse diagnostics put line/column context in the message because the document
  path may not exist. Sorting is by `(path, code, message)`.
- **No extra JSON/YAML tooling in JavaScript.** SDD remains on pinned `npx`; this change
  adds only Rust files plus documentation/examples.
- **Error code mapping:** valid document -> `0`; parse/read/validation error -> `1`;
  CLI usage error (missing path, unknown flag/value) -> `2`. Human diagnostics go to
  stderr; JSON results and printed models go to stdout.

## Compatibility, risks, and rollback

- **Risk: YAML parser crate behavior on edge cases** -> isolate all parser-specific
  calls in `dadl-parser` and cover rejected constructs with fixtures; if the crate
  changes API, only that crate changes.
- **Risk: duplicate JSON keys not caught by `serde_json::Value`** -> custom map visitor
  in the JSON loader; add a dedicated test fixture.
- **Risk: date/datetime and decimal validation too loose** -> validate against explicit
  ISO-8601/RFC 3339 forms and normalized decimal literal rules; store as strings in the
  typed model; add invalid-default tests.
- **Risk: scope creep into storage/expression concerns** -> language rejects unknown
  properties; storage/expression follow-up changes are explicitly out of scope.
- **Rollback:** all work is additive new files/crates. Revert the change commit(s) or
  remove the workspace crates without touching existing SDD tooling.

## Open assumptions

- Follow-up data-engine decisions remain in the gap register of `clarify.md`; none are
  required to implement this slice.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml` exits `0`
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.json` exits `0`
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml --print-model` and
  the JSON equivalent produce identical stdout
- Each `examples/invalid/*.yaml` exits `1` and reports the expected path/code
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml --format json`
  emits the documented JSON object
- `node scripts/sdd-state.mjs check`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
