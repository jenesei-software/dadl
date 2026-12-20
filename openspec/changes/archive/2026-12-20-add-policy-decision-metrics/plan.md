# Plan

## Approach

1. Add policy decision counter map/render to Metrics and instrument authorize.
2. Add metrics test and update docs/runtime.md and docs/roadmap.md.

## Affected files

- `crates/dadl-runtime/src/metrics.rs`
- `crates/dadl-runtime/src/access.rs`
- `crates/dadl-runtime/tests/security_api.rs`
- `docs/{runtime.md,roadmap.md}`

## Documentation impact

- `docs/runtime.md`: policy decision metric description.
- `docs/roadmap.md`: R-05 complete including policy counters.

## Decisions and alternatives

- Use in-memory labeled map with sorted rendering to keep Prometheus output
  deterministic; keep authorization decision semantics independent of storage query
  pushdown per-row filters.

## Compatibility, risks, rollback

- Additive metric output; existing metrics unchanged. Risk: unbounded labels if models
  have many entity/action combinations (bounded by schema); acceptable in-process.
- Rollback: remove metric map/method/instrumentation/test/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- frontend tests/build/parity, OpenSpec/SDD checks
