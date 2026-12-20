# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-plugin-wasm/Cargo.toml, crates/dadl-plugin-wasm/src/lib.rs, docs/{plugin-authoring,plugins,roadmap}.md

Planning fingerprint: `sha256:7bc20cb52a7a422ff823220918d0a9d2065d179f587d610661b16a2bdb3188e2`

Implementation fingerprint: `sha256:771bf3a926cd97dece3cd8e5b6d4f0b22117f3fc11e5df67ba3cd2bcef9f15b9`

## Acceptance criteria

- [x] Linker exposes `dadl.http_get`; host validates `network` `http:<host|*>` before connect, supports HTTP(S), timeouts 5s, max response 16 KiB, no redirects/non-2xx -> 0 - evidence: implementation in plugin-wasm lib; compile/clippy passed.
- [x] Allowed host test receives JSON render response via host output memory; denied host returns render diagnostic and makes zero connections - evidence: `http_get_host_import_requires_network_permission` passed with local TcpListener request counter 1 then unchanged.
- [x] Docs/roadmap updated - evidence: plugin-authoring host imports/network permission contract, plugins.md host imports/status, roadmap P-07 complete.

## OpenSpec scenarios

### dadl-wasm-plugin-host

- [x] Permission-gated WASM HTTP host import / Allowed host fetches response - evidence: test render_component returns `from network` from local HTTP JSON.
- [x] Permission-gated WASM HTTP host import / Undeclared host is denied before connection - evidence: denied manifest render returns DADL_WASM_PLUGIN_ERROR and request count stays 1.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/web-runtime test`: 10 passed; build passed
- `pnpm --dir apps/website test`: 13 passed; build passed
- OpenSpec strict validate/archive, `check-change-size`, `sdd-state check`: passed

## Specification deviations

- Network permission pattern is host-only and applies to both http/https; POST/headers/redirects are not supported and return 0/failure.

## Residual gaps

- HTTP method/header/redirect support remains optional future extension; external JS/TS UI plugin host and process plugins remain follow-ups.
