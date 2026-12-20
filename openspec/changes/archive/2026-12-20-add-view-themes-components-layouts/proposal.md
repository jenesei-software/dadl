## Why

X-03 remaining gaps: web runtime views have only table/form/card with fixed light
colors and no declarative theme tokens, reusable custom components, or nested layout
sections.

## What Changes

- Extend normalized `ViewsModel` with optional `theme` (`mode`: light/dark/system,
  `tokens`: lowercase kebab design token strings), `components` (named display
  components by entity with optional title/description/layout and fields), and
  optional recursive `sections` on form/card pages (nested `stack`/`grid`/`columns`
  layouts containing fields, component references for the same entity, and nested
  sections).
- Add plugin-owned views analyzer validation for theme/token/component/layout/section
  rules with `DADL_INVALID_VIEW` diagnostics and canonical JSON omission when absent.
- Web runtime applies theme mode/tokens as `data-theme` + `--dadl-*` CSS variables with
  a persisted Theme selector, and renders custom components/nested sections in card
  and form pages (form section fields participate in visibility/draft/payload).
- Add analyzer/web tests and language/web-runtime docs; roadmap X-03 progress.

## Capabilities

- `dadl-view-definitions` (modified): views theme/components/sections schema and
  validation.
- `dadl-web-runtime` (modified): theme tokens/mode selector and nested layout/custom
  component rendering.

## Assumptions

- Custom components are display-only reusable field panels bound to a single entity;
  a section can only include components for the page/section entity.
- Theme token keys map directly to CSS custom properties `--dadl-<token>` with
  built-in light/dark defaults; model tokens override defaults.
