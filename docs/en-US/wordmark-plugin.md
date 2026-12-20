---
navTitle: "Wordmark plugin"
---

# Particle Wordmark Plugin

Status: implemented (`add-wordmark-landing`).

`@dadl/plugin-particle-wordmark` (crate `crates/dadl-plugin-wordmark`) provides the
`particle_wordmark` site component: an interactive canvas particle wordmark with a
plain HTML fallback and reduced-motion support. It requires `@dadl/plugin-html` and
`@dadl/plugin-site` and is included in `@dadl/preset-site`.

```yaml
version: 1
application:
  id: dadl-website
  name: DADL Website
plugins:
  - "@dadl/preset-site"
site:
  pages:
    landing:
      body:
        - element: main
          id: stage
          class: stage
          children:
            - component: particle_wordmark
              props:
                text: DADL
                colors: ["#F3F2EE", "#7CC2F5", "#0C8CE9", "#9747FF", "#FFD66B"]
            - element: a
              class: landing-docs-link
              attributes:
                href: /docs
              text: Docs
  routes:
    - path: /
      page: landing
```

## Props

- `text` (required): non-empty string rendered by the wordmark (`h1.wordmark`) and
  rasterized into the particle grid.
- `colors` (optional): sequence of 1..=5 `#RRGGBB` hex colors; defaults to the
  prototype palette `["#F3F2EE", "#7CC2F5", "#0C8CE9", "#9747FF", "#FFD66B"]`.

Unknown props, missing/empty `text`, invalid colors, or non-mapping props fail
validation/build with `DADL_INVALID_WORDMARK` at
`site.pages.<page>.body....props.<key>`.

## Rendered output and assets

A component node renders:

```html
<div class="wordmark-wrap" data-wordmark-text="DADL" data-wordmark-colors="#F3F2EE,...">
  <canvas class="wordmark-canvas" aria-hidden="true"></canvas>
  <h1 class="wordmark">DADL</h1>
</div>
```

The component also injects head tags for `/assets/particle-wordmark.css` and
`/assets/particle-wordmark.js` (deferred) and contributes both assets to the build
report/output. The JS ports the prototype behavior: offscreen text rasterization into
a grid of particles, five velocity/palette buckets, spring forces, idle virtual pointer
(Lissajous) and pointer/click interaction with click rings, `IntersectionObserver`
visibility pausing/restart, `ResizeObserver`/window resize/fonts-ready re-rasterization,
`pagehide` cleanup, body overflow handling, and a static reduced-motion path. Unknown
components or unsafe asset paths fail site build before any pages are written.

## Example website model

`examples/website/dadl.yaml` uses `@dadl/preset-site`, the particle wordmark component,
inline `site.css` (stage/landing/not-found styling), Google Fonts `Bricolage Grotesque`,
a `not_found` page, and a `docs` section with `source_root: ../..` bundling the
repository docs: `docs/en-US/README.md` + every `docs/en-US/*.md` page and the
`docs/ru-RU/` mirror:

```bash
cargo run -p dadl-cli -- check examples/website/dadl.yaml
cargo run -p dadl-cli -- build examples/website/dadl.yaml --out dist
```

This emits `index.html`, `404.html`, `docs/index.html` (repository README), every
repository docs slug page, `site.css`, `assets/site.js`,
`assets/particle-wordmark.css`, `assets/particle-wordmark.js`, and `docs/docs.css`.
The model declares `not_found` for the styled not-found page; its
`assets/site.js` updates the message/slug for `/docs/...` paths. Serving the built
directory through `dadl-runtime --web-dir <dist>` returns `/docs/...` pages directly,
assets with their content types, and `404.html` with HTTP 404 for unknown non-API
paths. `pnpm website:parity` builds this model and compares every generated docs page
(titles/sidebar/TOC/headings/links) plus landing/not-found semantic DOM, head assets,
and key CSS tokens/declarations against `apps/website` sources and the prototype styles.
Optional pixel screenshot diff remains a follow-up.
