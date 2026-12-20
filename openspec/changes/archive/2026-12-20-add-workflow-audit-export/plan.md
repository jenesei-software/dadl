# Plan

## Approach

1. Add format handling + CSV renderer/escaping to runtime history endpoint.
2. Extend runtime_api test for CSV and invalid format.
3. Update docs/runtime.md and docs/roadmap.md.

## Affected files

- `crates/dadl-runtime/src/api.rs`
- `crates/dadl-runtime/tests/runtime_api.rs`
- `docs/runtime.md`, `docs/roadmap.md`

## Documentation impact

- `docs/runtime.md`: history `format=csv` export contract.
- `docs/roadmap.md`: R-03 export done; retention/history UI remain.

## Decisions and alternatives

- Reuse existing history endpoint/query pagination/permissions paging then render CSV;
  no new storage API needed.
- RFC-4180 quoting for arbitrary state/role strings.

## Compatibility, risks, rollback

- Default JSON unchanged; `format` param additive.
- Rollback: remove format branch/CSV helper/test/docs.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `pnpm` tests/build; OpenSpec/SDD checks after archive
