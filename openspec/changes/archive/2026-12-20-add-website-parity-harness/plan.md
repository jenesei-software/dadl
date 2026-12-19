# Plan

## Approach

1. Add `apps/website/src/parity.test.tsx`:
   - build static website into temp dir once via `cargo run -q -p dadl-cli -- build`;
   - docs parity per `docs.ts` entry: existence, title/sidebar/active, TOC/heading ids,
     normalized anchors vs React `renderMarkdown`/`rewriteRenderedLinks`;
   - landing/404 DOM + head tags parity and CSS token/declaration comparisons against
     prototype `styles.css`/`particle-wordmark.css`/generated CSS.
2. Fix setext heading extraction in both `crates/dadl-plugin-docs/src/docs.rs` and
   `apps/website/src/docs.ts` so heading ids/TOC match CommonMark rendering.
3. Add `parity` script in `apps/website/package.json` and `website:parity` in root
   `package.json` (`vitest run src/parity.test.tsx`).
4. Update docs (`README.md`, `docs/roadmap.md`, `docs/wordmark-plugin.md`) noting the
   parity harness and focused command.
5. Run fmt/clippy/workspace tests/website test+build/parity-focused command and SDD
   checks.

## Affected files

- `apps/website/src/parity.test.tsx` (new), `apps/website/src/node-env.d.ts` (new)
- `apps/website/src/docs.ts`, `crates/dadl-plugin-docs/src/docs.rs`
- `apps/website/package.json`, `package.json`
- `README.md`, `docs/roadmap.md`, `docs/wordmark-plugin.md`

## Documentation impact

- `README.md`: document `pnpm website:parity` and what it compares.
- `docs/roadmap.md`: mark visual/DOM parity harness item and update P-06/Q-02 notes.
- `docs/wordmark-plugin.md`: note parity harness checks landing/docs against prototype.

## Decisions and alternatives

- Use jsdom/Vitest DOM comparisons rather than browser screenshot pixels (no extra
  browser dependency/CI fragility); existing Chrome remains available for manual visual
  spot-checks.
- Spawn the Rust CLI once per suite; use repo Markdown/doc metadata from website module
  so both implementations are compared to the same source of truth.
- Normalize known URL-shape equivalents (static directory trailing slash, overview
  `/docs/` vs `/docs/overview`) while asserting target/title/content equivalence.

## Compatibility, risks, rollback

- Adds a Rust toolchain dependency to `pnpm --dir apps/website test` (workspace already
  uses cargo).
- Risk: Markdown renderer differences (marked vs pulldown-cmark) may produce anchor or
  heading differences; harness scopes to headings/links/TOC and fixes real divergences.
- Rollback: remove parity test/scripts/docs updates.

## Verification

- `pnpm --dir apps/website test` (includes parity), `pnpm --dir apps/website parity`
- `pnpm --dir apps/website build`
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- SDD/OpenSpec checks and archive
