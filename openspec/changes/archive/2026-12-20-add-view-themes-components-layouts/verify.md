# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-model/src/lib.rs, crates/dadl-standard-plugins/src/sections.rs, crates/dadl-analyzer/src/lib.rs, apps/web-runtime/src/{model.ts,LayoutSections.tsx,App.tsx,CardPage.tsx,FormPage.tsx,styles.css,App.test.tsx}, docs/{language.md,web-runtime.md,roadmap.md}

Planning fingerprint: `sha256:04b658a1197ecd685633b4b66c29c6bc98c6cf1b647b23fa2499383d98fda4fe`

Implementation fingerprint: `sha256:1e4854e0d3a89fd820633dcccf06e1c087bf821627a3744d6ceb15bbcf5043d6`

## Acceptance criteria

- [x] Normalized model supports optional theme (mode/tokens), components, and recursive page sections with serde omission when absent - evidence: `dadl-model` additions and canonical JSON assertions in analyzer test.
- [x] Analyzer validates theme/components/layout/section rules and component/entity references with path-scoped `DADL_INVALID_VIEW` diagnostics - evidence: `validates_theme_components_and_nested_view_sections` passes valid model (theme dark/tokens, component fields/layout, card components/nested columns sections, form stack section) and invalid paths (theme mode/token, component layout, section layout/components unknown/mismatch, empty nested sections).
- [x] Web runtime applies theme data-theme/tokens and persisted Theme selector; CSS light/dark defaults + token overrides - evidence: web test asserts `data-theme=dark`, inline `--dadl-bg`/`--dadl-radius`, Theme selector length/dark→light and localStorage `dadl.theme=light`.
- [x] Card/form nested sections render custom component panels and nested layouts; form section fields participate in conditional visibility and payload - evidence: web test asserts Details `layout-grid`, Component issue_summary content, Nested `layout-columns` content, Extra `layout-stack`, conditional Resolution appears/absent and create payload includes it.
- [x] Docs updated (`docs/language.md`, `docs/web-runtime.md`, `docs/roadmap.md`) - evidence: validation rules, runtime theme/layout behavior, and X-03 progress documented.

## OpenSpec scenarios

### dadl-view-definitions

- [x] Declarative view theme validation / Validate view themes - evidence: analyzer theme assertions/diagnostics passed.
- [x] View components and nested sections / Validate components and nested sections - evidence: analyzer component/section assertions/diagnostics passed.

### dadl-web-runtime

- [x] Web runtime theme tokens and selector / Apply theme mode and token variables - evidence: theme web test passed.
- [x] Web runtime components and nested layouts / Render components, nested sections, and sectioned form fields - evidence: components/nested sections/form section web test passed.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/web-runtime test` / `build`: 14 passed / passed
- `pnpm --dir apps/studio test` / `build`: 11 passed / passed
- `pnpm --dir apps/website test` / `build`: 20 passed / passed; `pnpm website:parity`: 3 passed
- `node scripts/check-change-size.mjs`, OpenSpec strict validate/archive, `sdd-state check`: passed

## Specification deviations

- Custom components are declarative display-only field panels bound to one entity; arbitrary JS/dynamic components remain P-04 scope.

## Residual gaps

- Permission hints remain in X-03 follow-up change.
