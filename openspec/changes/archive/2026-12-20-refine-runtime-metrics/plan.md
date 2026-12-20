# Plan

## Approach

1. Add PoolStats/StoragePort::pool_stats and PostgreSQL override.
2. Extend Metrics render/record and instrument API handlers; make metrics handler
   async.
3. Update tests/docs/roadmap.

## Affected files

- `crates/dadl-data/src/{capabilities,port,lib}.rs`
- `crates/dadl-data-postgres/src/storage.rs`
- `crates/dadl-runtime/src/{metrics,api}.rs`
- `crates/dadl-runtime/tests/security_api.rs`
- `docs/runtime.md`, `docs/roadmap.md`

## Documentation impact

- `docs/runtime.md` metrics section lists new counters/gauges.
- `docs/roadmap.md` R-05 complete.

## Decisions and alternatives

- Global operation labels avoid unbounded cardinality; pool gauges zero for no-pool
  adapters keep scrape schema stable.
- Storage operation outcome counters separate from HTTP/auth error counters.

## Compatibility, risks, rollback

- Additive trait default/metric lines; existing metrics unchanged.
- Risk: metrics handler awaits storage lease under lock; bounded and only for scrape.
- Rollback: remove fields/method/instrumentation/tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- pnpm tests/build
- OpenSpec/SDD checks after verify.md
