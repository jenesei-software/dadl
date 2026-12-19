# Plan

## Approach

1. `SecurityOptions`/`RateLimiter` per-IP buckets and client key extraction in
   `crates/dadl-runtime/src/security.rs`.
2. Add `--rate-limit-per-ip` runtime flag and pass to `RateLimiter::new`; enable
   ConnectInfo in serve paths.
3. Add security_api per-IP test; update docs/runtime.md, docs/roadmap.md.

## Affected files

- `crates/dadl-runtime/src/security.rs`, `runtime.rs`, `main.rs`
- `crates/dadl-runtime/tests/security_api.rs`
- `docs/runtime.md`, `docs/roadmap.md`

## Documentation impact

- `docs/runtime.md`: `--rate-limit-per-ip`, key extraction/trusted proxy caveat,
  per-process buckets note.
- `docs/roadmap.md`: R-02 per-IP done; distributed store remains optional.

## Decisions and alternatives

- Reuse bucket logic with HashMap; bound memory with stale pruning/cap.
- Header key extraction supports reverse proxy; peer ConnectInfo fallback when no
  headers; document XFF trust assumption.
- Distinct clients isolated; global mode backward-compatible.

## Compatibility, risks, rollback

- Default false preserves existing behavior; `RateLimiter::new` internal signature
  changes only runtime call sites.
- Risk: unbounded map -> prune/cap.
- Rollback: remove flag/refactor/tests/docs.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `pnpm --dir apps/website test` and build
- OpenSpec/SDD checks
