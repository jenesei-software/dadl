# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Workspace model** -> decision: `workspace.ts` export WorkspaceFile {id,name,format,source,dirty}, loadWorkspace/saveWorkspace (localStorage key dadl.studio.workspace, validate entries), createFile/nameFromTemplate/formatForName, downloadText; unique ids via crypto.randomUUID fallback counter.
- **App state** -> decision: replace single source/format state with files[] + activeId; activeFile derived; updateActiveFile patch helper; persistence effect; on startup load workspace else fetch templates create `${template.name}.yaml`; loadTemplate creates/replaces `${template.name}.yaml` and activates; openFile handles multiple files replacing matching names or appending and activates first; close removes or replaces last with empty untitled.yaml; rename updates name and format from extension and dirty true.
- **Save** -> decision: fileHandles ref map id->handle; saveActiveFile uses handle createWritable write/close else window.showSaveFilePicker({suggestedName,types}) createWritable; on picker handle name change update file name/format; AbortError ignored; other errors banner; fallback downloadText via Blob/URL.createObjectURL anchor download click revoke; mark clean and set saveMessage rendered as status text (role status maybe separate from checking? use small span `.save-status`).
- **UI/tests/docs** -> decision: toolbar New file/Save file, Open file input multiple, file tabs role tablist with buttons role tab aria-selected and dirty marker and close buttons aria-label Close <name>, editor header File name input aria-label="File name"; keep Model source textarea aria-label; tests stub URL.createObjectURL/revokeObjectURL/anchor click and showSaveFilePicker; clear localStorage/sessionStorage? in beforeEach; update docs/studio.md & roadmap X-01 partial? keep X-01 row progress or split note; doc workspace features.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Cross-file model composition/imports | Language feature | Multi-file workspace is multiple independent model documents; imports remain future | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
