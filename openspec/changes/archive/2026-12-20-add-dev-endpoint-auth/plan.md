# Plan

## Approach

1. Add `dev_token` to `SecurityOptions`, config validation, runtime flag, CLI env.
2. Add constant-time token compare and `dev_auth_middleware`; build/layer dev router
   in `api::router` when `dev_endpoints` enabled.
3. Add tests in `security_api.rs`; update docs/runtime.md and docs/roadmap.md.

## Affected files

- `crates/dadl-runtime/src/security.rs`, `api.rs`, `runtime.rs`, `main.rs`
- `crates/dadl-cli/src/main.rs`
- `crates/dadl-runtime/tests/security_api.rs`
- `docs/runtime.md`, `docs/roadmap.md`

## Documentation impact

- `docs/runtime.md`: `--dev-token`/`DADL_DEV_TOKEN`, dev endpoint auth behavior.
- `docs/roadmap.md`: X-02 authenticated dev endpoints done; watcher/hot reload remains.

## Decisions and alternatives

- Optional opt-in token preserves local dev defaults; constant-time compare prevents
  trivial timing leaks; token only scoped to dev router.
- Separate simple bearer token (not actor token) matches dev tooling use.

## Compatibility, risks, rollback

- Additive field/flag; no behavior change when unset.
- Risk: forget to configure token when exposing dev endpoints; docs recommend token if
  not loopback-only.
- Rollback: remove field/middleware/tests/docs.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `pnpm --dir apps/website test` and build
- OpenSpec/SDD checks
