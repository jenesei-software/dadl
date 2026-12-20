## Why

X-01 remaining gaps: Studio edits only one in-memory model source and has no
save-to-disk or multi-file workspace, so users cannot manage several model files or
persist edits with browser file APIs.

## What Changes

- Add browser workspace state: multiple model files (`id`, name, yaml/json format,
  source, dirty flag), tab switching, new file, rename, close, multi-file file input,
  template load as workspace file, active-file validation/graph/eval/migration, and
  localStorage persistence (`dadl.studio.workspace`).
- Add save-to-disk: keep File System Access handles for opened/saved files and write
  via `createWritable` when available, prompt `showSaveFilePicker` otherwise when
  supported, and fall back to a Blob download (`Downloaded <name>`); user cancellation
  is ignored and errors show in the banner.
- Add workspace tests (multi-file open/edit/switch/persistence/save handle/fallback)
  and docs/roadmap updates.

## Capabilities

- `dadl-studio` (modified): multi-file workspace and save-to-disk.

## Assumptions

- DADL models remain single-document; "multi-file workspace" means multiple open model
  documents/tabs, not cross-file imports.
- Browser file writing uses File System Access API where available with download
  fallback; localStorage stores source text and metadata but not file handles.
