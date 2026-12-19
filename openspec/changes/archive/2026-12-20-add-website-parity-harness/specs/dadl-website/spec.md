## ADDED Requirements

### Requirement: Declarative static website parity harness

The website test suite MUST include a parity harness that builds
`examples/website/dadl.yaml` and compares generated static output against
`apps/website` source data/prototype. For every repository docs entry it MUST assert
page existence, title/sidebar/active state, heading ids/TOC, and normalized rewritten
Markdown links; for landing/not-found it MUST assert matching semantic DOM elements,
head/asset tags, and key CSS tokens/declarations.

#### Scenario: Static docs match website docs metadata and rendering

- **WHEN** the parity harness builds the declarative website and compares each generated docs page with `apps/website/src/docs.ts`
- **THEN** overview and every `docs/*.md` slug page exist with matching titles, sidebar/active entries, heading/TOC ids/text/levels, and normalized link targets/attributes

#### Scenario: Static landing and styles match prototype contract

- **WHEN** the parity harness compares generated landing/not-found HTML and CSS with `LandingPage.tsx`/prototype styles
- **THEN** stage/wordmark/Docs link/not-found semantic elements, head asset links, font query, palette tokens, and key stage/wordmark/not-found declarations match
