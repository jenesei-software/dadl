## Why

The declarative website output has DOM/asset tests in Rust and behavior tests in
`apps/website`, but no automated harness comparing the generated static landing/docs
against the React website source data and DOM. Q-02/landing DoD call for parity
assertions between the prototype and plugin-built output.

## What Changes

- Add a Vitest parity harness under `apps/website` that builds
  `examples/website/dadl.yaml` into a temporary directory and compares:
  - every generated docs page (titles, sidebar entries/active state, heading ids/TOC,
    normalized rewritten link hrefs/targets/rel) against `apps/website/src/docs.ts`
    metadata/rendering for the same repository Markdown;
  - generated landing/not-found structure, head tags, and key CSS declarations/tokens
    against `LandingPage.tsx`/prototype `styles.css` and the wordmark CSS.
- Fix heading extraction parity discovered by the harness: both docs plugin and
  `apps/website/src/docs.ts` recognize setext h2 headings (e.g. `docs/concept.md`) so
  heading ids/TOC entries align with rendered Markdown.
- Add workspace/harness script entries and docs/roadmap updates.

## Capabilities

- `dadl-website` (modified): add declarative static website parity harness requirement.
- `dadl-docs-plugin` (modified): clarify heading id/TOC parity includes setext headings.

## Assumptions

- Parity tests spawn `cargo run -q -p dadl-cli -- build examples/website/dadl.yaml`
  once per test run (requires Rust toolchain, already needed by the workspace).
- URL parity normalizes static directory-index trailing slashes and overview
  `/docs/overview` vs `/docs/` to equivalent forms; DOM parity compares semantic
  elements/attributes where React mount/topbar anchor-vs-button wrappers differ.
