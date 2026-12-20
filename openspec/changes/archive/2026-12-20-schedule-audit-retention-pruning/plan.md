# Plan

## Approach

1. Add interval option/CLI/env and tokio time feature.
2. Spawn weak-ref periodic prune task after startup prune; extract transactional prune
   helper on Runtime.
3. Add runtime periodic prune test; update docs/runtime.md and docs/roadmap.md.

## Affected files

- `crates/dadl-runtime/Cargo.toml`
- `crates/dadl-runtime/src/{security,runtime,main}.rs`
- `crates/dadl-runtime/tests/runtime_api.rs`
- `docs/runtime.md`, `docs/roadmap.md`

## Documentation impact

- `docs/runtime.md`: retention interval flag and periodic behavior/error handling.
- `docs/roadmap.md`: R-03 periodic scheduling done; only deployment multi-instance coordination note.

## Decisions and alternatives

- In-process tokio interval task with Weak runtime state avoids leaking tasks after
  runtime drop or tests; external scheduling remains possible.
- Ignoring per-tick errors keeps server alive; next interval retries.

## Compatibility, risks, rollback

- Additive config/behavior; default CLI 3600 only active when retention days set;
  library default 0 preserves startup-only behavior.
- Risk: multiple replicas may prune concurrently; deletes are idempotent and
  transactional.
- Rollback: remove option/task/helper/test/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- pnpm web-runtime/website tests/build
- OpenSpec/SDD checks after verify.md
