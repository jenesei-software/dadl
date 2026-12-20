# Plan

## Approach

1. Add native-tls dependency and host_http_get + URL/HTTP helper in
   `crates/dadl-plugin-wasm/src/lib.rs`.
2. Add WAT local-server tests for allowed/denied hosts and request counting.
3. Update docs/plugin-authoring.md, docs/plugins.md, docs/roadmap.md.

## Affected files

- `crates/dadl-plugin-wasm/Cargo.toml`, `src/lib.rs`
- `docs/plugin-authoring.md`, `docs/plugins.md`, `docs/roadmap.md`

## Documentation impact

- `docs/plugin-authoring.md`: `dadl.http_get` ABI, permission syntax, limits/error 0 semantics.
- `docs/plugins.md`: network host import now exposed.
- `docs/roadmap.md`: P-07 network import note updated.

## Decisions and alternatives

- Host-only permission matching keeps declared `http:<host>` semantics simple and
  prevents subdomain/port confusion; request timeout/bounds protect guest host call.
- Returning 0 for all failures matches existing host-import convention.

## Compatibility, risks, rollback

- Additive host import; existing plugins unaffected. Denied reads still return 0.
- Risk: synchronous request in WASM host blocks call up to timeout; bounded and
  intended for validation/render hooks.
- Rollback: remove import/helpers/tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- pnpm tests/build
- OpenSpec/SDD checks after verify.md
