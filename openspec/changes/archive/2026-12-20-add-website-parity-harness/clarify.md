# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Harness location/execution** -> decision: add `apps/website/src/parity.test.ts` in the existing Vitest project so `pnpm --dir apps/website test` runs it; `beforeAll` spawns `cargo run -q -p dadl-cli -- build examples/website/dadl.yaml --out <mkdtemp>` from repository root and removes temp dir in `afterAll`; add root/app `website:parity` script invoking the parity test file for focused runs.
- **Docs parity comparison** -> decision: for each `docs` entry from `docs.ts`, read generated `docs/index.html` (overview) or `docs/<slug>/index.html`; compare sidebar labels list and active label; compare TOC item classes/hrefs/texts to `extractHeadings(source)`; compare article h2/h3 ids/text and anchor href/target/rel to React `renderMarkdown` + jsdom `rewriteRenderedLinks`; normalize internal URLs by mapping `/docs/overview` -> `/docs/`, stripping trailing slash before optional `#fragment` (static directory-index convention), preserving external/anchor/relative non-md links.
- **Landing/style parity comparison** -> decision: compare static index/404 DOM semantics (stage id/class, canvas class/aria-hidden, wordmark h1 class/text, Docs link class/href/text, not-found `.not-found-page` elements/actions), head font/site/wordmark/script tags; compare CSS tokens (`--bg`, `--ink`, `--display`, `--accent`, `--muted`, `--panel-border`) and selected declarations (stage layout/sizing/overflow, wordmark font/size/tracking/color/transition, canvas placement, docs/not-found links) between `apps/website/src/styles.css`, `crates/dadl-plugin-wordmark/assets/particle-wordmark.css`, and generated `site.css`/`assets/particle-wordmark.css`.
- **Heading parity bug** -> decision: parity harness exposed setext h2 heading (`docs/concept.md` ASCII table separator) missing from both heading extractors; add setext heading detection (CommonMark paragraph + `---`/`===` underline, ignoring fences/blank lines) to Rust docs plugin `extract_headings` and website `extractHeadings`; add docs plugin spec clarification/scenario; keep TOC order/ids aligned with rendered h2/h3.
- **Docs** -> decision: update `README.md` (`pnpm website:parity`), `docs/roadmap.md`, `docs/wordmark-plugin.md`; keep existing docs.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Pixel screenshot diff | Anti-aliased rendering/browser fonts | Out of scope; DOM/style parity harness covers contract | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
