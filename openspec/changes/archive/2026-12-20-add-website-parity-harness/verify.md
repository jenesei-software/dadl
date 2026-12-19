# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: apps/website/src/parity.test.tsx, apps/website/src/node-env.d.ts, apps/website/src/docs.ts, apps/website/src/App.test.tsx, apps/website/package.json, package.json, crates/dadl-plugin-docs/src/docs.rs, README.md, docs/roadmap.md, docs/wordmark-plugin.md

Planning fingerprint: `sha256:daba9be1c32c425e3135f27154b88312efffa59370cd96b16f88b530db6fbe3e`

Implementation fingerprint: `sha256:89af199a7aca1055e2a1500625d55c9ce585cfe707f878cb38aa12223710383e`

## Acceptance criteria

- [x] Parity harness builds `examples/website/dadl.yaml` and compares every generated docs page (existence, title/sidebar/active, heading ids/TOC, normalized anchor targets/attrs) with `apps/website/src/docs.ts` metadata/rendering - evidence: `apps/website/src/parity.test.tsx` docs test passes over overview + all 15 docs; checks titles, sidebar labels/hrefs/active, TOC classes/hrefs/text, article heading ids/text, React `renderMarkdown`/`rewriteRenderedLinks` link parity.
- [x] Parity harness compares landing/404 semantic DOM, head tags, font query, and prototype/generated CSS tokens/key declarations - evidence: same parity suite landing/style tests pass (`pnpm --dir apps/website parity`).
- [x] Setext heading extraction parity fixed in docs plugin and website docs module - evidence: Rust `extracts_atx_and_setext_headings_outside_fences`; website `App.test` setext assertion; parity test passes including `docs/concept` setext heading/TOC ids.
- [x] Scripts/docs updated; fmt/clippy/workspace tests/website tests+build/OpenSpec checks pass - evidence: checks below.

## OpenSpec scenarios

### dadl-website

- [x] Declarative static website parity harness / Static docs match website docs metadata and rendering - evidence: `parity.test.tsx` docs parity test passes for all docs.
- [x] Declarative static website parity harness / Static landing and styles match prototype contract - evidence: `parity.test.tsx` landing/404 DOM + CSS parity tests pass.

### dadl-docs-plugin

- [x] Static docs rendering and link routing / Docs pages render with navigation, TOC, and routing - evidence: existing docs build tests + new setext heading unit test; CLI and parity tests pass.
- [x] Static docs rendering and link routing / Build errors leave docs pages unwritten - evidence: existing docs build error test passes.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (docs plugin 6, plus workspace suites)
- `pnpm --dir apps/website test`: 2 files / 13 tests passed (10 app + 3 parity)
- `pnpm website:parity`: 3 parity tests passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-website-parity-harness --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. URL normalization in the parity harness treats static directory-index trailing slashes and overview `/docs/overview` vs `/docs/` as equivalent; CSS comparison normalizes `var(--token, fallback)` to the token because tokens match on generated pages.

## Residual gaps

- Optional pixel screenshot diff/browser visual regression remains a follow-up; parity harness covers DOM/docs/CSS contract instead.
