# Plan

## Approach

1. Add model types/fields; extend section view validation for theme/components/
   sections; add analyzer tests.
2. Add web runtime types, theme state/variables/CSS, LayoutSections recursive
   rendering, CardPage/FormPage integration, and web tests.
3. Update docs/language.md, docs/web-runtime.md, docs/roadmap.md; full checks.

## Affected files

- `crates/dadl-model/src/lib.rs`
- `crates/dadl-standard-plugins/src/sections.rs`
- `crates/dadl-analyzer/src/lib.rs`
- `apps/web-runtime/src/{model.ts,LayoutSections.tsx,App.tsx,CardPage.tsx,FormPage.tsx,styles.css,App.test.tsx}`
- `docs/{language.md,web-runtime.md,roadmap.md}`

## Documentation impact

- `docs/language.md`: views theme/components/sections rules and canonical JSON note.
- `docs/web-runtime.md`: theme modes/tokens/selector, custom components/nested layout
  rendering and form section semantics; remove themes/custom components/nested layouts
  from out-of-scope note.
- `docs/roadmap.md`: X-03 progress/complete notes.

## Decisions and alternatives

- Add optional fields with serde skip to preserve existing canonical JSON/tests.
- Use CSS custom properties and `data-theme` for theming; recursive React renderer for
  nested layouts instead of adding external UI/layout libraries.
- Form section fields flattened for draft/validation/payload deduped with page fields.

## Compatibility, risks, rollback

- Additive model/rendering features; existing views/forms/cards/tests unchanged when
  additions absent. Risks: duplicate form field id rendering if same field appears in
  both top-level and section; deduping handles state/payload, UI users should not
  duplicate fields in both.
- Rollback: remove model fields/analyzer methods/runtime components/CSS/tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- web-runtime/studio/website tests/build/parity, OpenSpec strict validation/change-size/sdd-state
