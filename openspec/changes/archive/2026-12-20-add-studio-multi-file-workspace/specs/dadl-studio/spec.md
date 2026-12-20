## ADDED Requirements

### Requirement: Studio multi-file workspace

Studio SHALL manage multiple open model files with tab switching, new file, rename,
close, and multi-file open; each file tracks name, YAML/JSON format, source, and dirty
state. Loading templates opens/updates a workspace file; validation, inspector, graph,
eval, and migration operate on the active file; workspace source/metadata persists in
localStorage and restores on reload.

#### Scenario: Open multiple files, edit, switch, and persist workspace

- **WHEN** a user opens multiple YAML/JSON files, creates/renames/closes tabs, edits sources, and reloads Studio
- **THEN** each tab keeps its own source/format/dirty state, the active file drives validation/inspector/eval, and workspace contents restore from localStorage

### Requirement: Studio save-to-disk

Studio SHALL provide Save file: when a File System Access handle exists (or
`showSaveFilePicker` is available), write source through `createWritable()` and mark the
file clean; otherwise download a Blob with the file name and mark clean. User
cancellation MUST be ignored and write/save errors MUST surface in the error banner.

#### Scenario: Save writes through handle or fallback download

- **WHEN** a user saves a dirty file with a mocked file handle/picker versus without File System Access support
- **THEN** the handle receives the file source and the file becomes clean, or a download with the file name is triggered and marked clean, while cancelled pickers leave state unchanged
