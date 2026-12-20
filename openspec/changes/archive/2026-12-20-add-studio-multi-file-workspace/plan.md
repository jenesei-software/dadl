# Plan

## Approach

1. Add `workspace.ts` helpers (types, localStorage, filename/format, download).
2. Refactor Studio App to workspace files/tabs/save handles/picker fallback and wire
   existing panels/effects to active file; add CSS.
3. Extend Studio tests (multi-file/workspace persistence/save handle/download) and
   update docs/studio.md/roadmap; full checks.

## Affected files

- `apps/studio/src/{workspace.ts,App.tsx,styles.css,App.test.tsx}`
- `docs/{studio.md,roadmap.md}`

## Documentation impact

- `docs/studio.md`: multi-file tabs, workspace persistence, save-to-disk flow and
  limitations.
- `docs/roadmap.md`: X-01 workspace/save progress note.

## Decisions and alternatives

- File System Access handles stay in memory; workspace source/metadata persist in
  localStorage. Save falls back to Blob download for browsers/file inputs without
  handles.
- Workspace files are independent model documents (language has no cross-file import).

## Compatibility, risks, rollback

- Existing single-file behavior remains: default template loads as active tab when no
  saved workspace; existing aria labels preserved for tests.
- Risk: localStorage quota errors ignored; handle permission/write errors shown and
  dirty state preserved.
- Rollback: remove workspace helpers/UI/tests/docs and restore single source state.

## Verification

- pnpm studio test/build, web/website tests/build/parity, Rust fmt/clippy/tests
- OpenSpec strict validation/change-size/sdd-state
