## Why

X-04 remaining gaps: the website has no search over bundled docs, renders Mermaid
fenced blocks as plain code (broken diagram in README), and lacks per-route
SEO/Open Graph/social metadata for crawlers and link previews.

## What Changes

- Add deterministic client-side documentation search over bundled docs titles,
  headings, and source text with excerpts and result links; add accessible search UI
  to the docs browser.
- Render `mermaid` fenced blocks into diagrams using lazy-loaded Mermaid with dark
  theme, keeping source text as fallback when rendering fails or Mermaid is
  unavailable.
- Add per-route metadata updates (title, description, canonical, Open Graph, Twitter
  card) in the SPA and a Vite build plugin emitting static route HTML copies
  (`/docs/index.html`, `/docs/<slug>/index.html`) with baked metadata for social
  previews/crawlers; keep default base metadata in `index.html`.
- Add unit/component tests for search, metadata/head injection/route emission, and
  Mermaid render/fallback; update README/roadmap.

## Capabilities

- `dadl-website` (modified): route SEO/social metadata, docs search, Mermaid rendering.

## Assumptions

- Search is in-browser over the bundled docs bundle (no backend/search service).
- Static route HTML copies reuse the built SPA shell so runtime/static hosting serves
  route-specific metadata while React hydrates normal navigation.
