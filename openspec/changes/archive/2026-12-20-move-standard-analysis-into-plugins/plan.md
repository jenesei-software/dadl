# Plan

## Approach

1. Create `dadl-analyzer-support` crate; move shared AnalysisContext helpers/computed
   type helpers/date parsing from analyzer.
2. Extend kernel Plugin hooks + SectionContribution.
3. Move standard section validation code into `dadl-standard-plugins/src/sections/*` and
   implement standard plugin hooks/registry entries.
4. Simplify analyzer analyze_root to orchestrate plugin resolution/application/hooks;
   keep diagnostics/model compatibility; run tests.

## Affected files

- `Cargo.toml`, `Cargo.lock` (new workspace crate/deps)
- `crates/dadl-analyzer-support/**` (new)
- `crates/dadl-kernel/src/lib.rs`
- `crates/dadl-standard-plugins/Cargo.toml`, `src/lib.rs`, `src/sections/**`
- `crates/dadl-analyzer/Cargo.toml`, `src/lib.rs`
- docs/plugins.md, docs/roadmap.md

## Documentation impact

- `docs/plugins.md`: standard app feature analysis now plugin-owned; note support crate.
- `docs/roadmap.md`: P-03 feature implementation extraction completed.

## Decisions and alternatives

- Shared support crate avoids cyclic dependency (analyzer -> standard plugins -> support).
- Extension trait on AnalysisContext lets moved section methods stay nearly verbatim
  while living in standard plugin crate files.
- Analyzer retains envelope/plugin/language orchestration and type environment APIs.

## Compatibility, risks, rollback

- Behavior/diagnostics intended identical; disabled-plugin validation no longer runs
  (bug fix). Model canonical output unchanged.
- Risk: large mechanical move; verify full analyzer/workspace test suite.
- Rollback: move methods back into analyzer and remove hooks/crate.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- pnpm tests/build
- OpenSpec/SDD checks after verify.md
