# DADL

DADL (Declarative Application Definition Language) is a declarative language and
platform for describing, validating, and executing applications from one model.

The repository currently implements the language toolchain (parsing restricted
YAML/JSON, a typed normalized Application Model, static semantic validation, computed
fields, and the `dadl check` CLI), the Data Engine with in-memory and PostgreSQL
adapters, and the first HTTP Runtime API (`dadl-runtime`) over an Issue Tracker
vertical slice.

High-level concept and roadmap: [`docs/concept.md`](docs/concept.md).

## Requirements

- Rust toolchain (`cargo`, `rustc`) for building and testing the CLI.
- Node.js only for repository SDD tooling (`openspec` is invoked through pinned
  `npx`; no npm/pnpm manifest is required).

## Usage

```bash
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.json
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml --print-model
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml --format json
```

Run the HTTP Runtime API against PostgreSQL:

```bash
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000
```

Invalid examples live under `examples/invalid/`.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Documentation is part of SDD implementation: `plan.md` records the documentation
impact (or `None.`), `tasks.md` lists required updates in its `Documentation` section,
and `verify.md` cannot become `CURRENT` while any such task remains open.

PostgreSQL adapter integration tests run against a real database when
`DADL_TEST_DATABASE_URL` is set (they skip gracefully when it is unset):

```powershell
$env:DADL_TEST_DATABASE_URL = "postgres://postgres:postgres@localhost:55432/dadl_test"
cargo test -p dadl-data-postgres
```

SDD checks:

```bash
node scripts/sdd-state.mjs check
node scripts/check-change-size.mjs
npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive
```

## Documentation

- [`docs/language.md`](docs/language.md) — MVP language reference and restricted
  YAML/JSON profile.
- [`docs/data-engine.md`](docs/data-engine.md) — Data Engine storage-port contract,
  hybrid relational mapping, system schema, migrations, and computed-field policy.
- [`docs/expressions.md`](docs/expressions.md) — typed expression engine syntax,
  semantics, errors, and built-in functions.
- [`docs/dependencies.md`](docs/dependencies.md) — dependency graph, cycles,
  topological evaluation, and incremental recomputation.
- [`docs/diagnostics.md`](docs/diagnostics.md) — diagnostic shape, codes, and CLI
  contract.
- [`docs/concept.md`](docs/concept.md) — preliminary platform concept and long-term
  plan.
- [`docs/runtime.md`](docs/runtime.md) - Runtime HTTP API, schema synchronization,
  computed-field evaluation, error mapping, and Issue Tracker walkthrough.
- [`openspec/`](openspec/) — SDD specs, changes, and the `sdd-loop` schema.
