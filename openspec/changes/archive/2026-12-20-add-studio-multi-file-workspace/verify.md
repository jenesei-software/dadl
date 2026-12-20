# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: apps/studio/src/{workspace.ts,App.tsx,styles.css,App.test.tsx}, docs/{studio.md,roadmap.md}

Planning fingerprint: `sha256:1a328216df20a296d01ddea4f8df156bc7583eb2ff850b81d838f5eb53104ca2`

Implementation fingerprint: `sha256:378b47e9c48c64ed96043f462aa6ad0a14772a780910c91f4da623878d70508e`

## Acceptance criteria

- [x] Multi-file workspace with tabs/new/rename/close/multi-file open, per-file name/format/source/dirty state, active-file panel wiring, localStorage persistence/restore - evidence: App test `manages multiple workspace files, tabs, persistence, and close` passed (uploads two files, switches/edits, dirty marker, localStorage persistence, close tab, unmount/reload restores active file without closed tab).
- [x] Save-to-disk via File System handle/picker with cancellation ignored and errors surfaced; Blob download fallback - evidence: `saves dirty files through a file handle and ignores picker cancellation` passed (AbortError ignored with dirty retained, picker handle writes source, rename/format update, subsequent save reuses handle), and `falls back to downloading the active file when no save picker exists` passed (Blob URL create/revoke, anchor click, clean marker, `Downloaded issue-tracker.yaml`).
- [x] Docs updated (`docs/studio.md`, `docs/roadmap.md`) - evidence: workspace/save-to-disk behavior and X-01 progress documented.

## OpenSpec scenarios

### dadl-studio

- [x] Studio multi-file workspace / Open multiple files, edit, switch, and persist workspace - evidence: multi-file workspace test passed.
- [x] Studio save-to-disk / Save writes through handle or fallback download - evidence: handle/cancellation and download fallback tests passed.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/studio test` / `build`: 11 passed / passed
- `pnpm --dir apps/web-runtime test` / `build`: 13 passed / passed
- `pnpm --dir apps/website test` / `build`: 20 passed / passed; `pnpm website:parity`: 3 passed
- `node scripts/check-change-size.mjs`, OpenSpec strict validate/archive, `sdd-state check`: passed

## Specification deviations

- Workspace files are independent model documents (language has no cross-file imports); File System handles stay in memory while source/metadata persist in localStorage.

## Residual gaps

None required for workspace/save-to-disk scope.
