import type { ModelFormat } from "./model";

export interface WorkspaceFile {
  id: string;
  name: string;
  format: ModelFormat;
  source: string;
  dirty: boolean;
  breakpoints: number[];
}

export interface StoredWorkspace {
  files: WorkspaceFile[];
  activeId: string;
}

export interface SaveFileHandle {
  name: string;
  createWritable: () => Promise<{
    write: (data: string) => Promise<void>;
    close: () => Promise<void>;
  }>;
}

export type SaveFilePicker = (options: {
  suggestedName: string;
  types?: Array<{ description: string; accept: Record<string, string[]> }>;
}) => Promise<SaveFileHandle>;

const STORAGE_KEY = "dadl.studio.workspace";
let fileCounter = 0;

export function newFileId(): string {
  const cryptoApi = globalThis.crypto as
    | { randomUUID?: () => string }
    | undefined;
  if (cryptoApi?.randomUUID) {
    return cryptoApi.randomUUID();
  }
  fileCounter += 1;
  return `file-${Date.now()}-${fileCounter}`;
}

export function fileFormatFromName(
  name: string,
  fallback: ModelFormat = "yaml",
): ModelFormat {
  const lower = name.toLowerCase();
  if (lower.endsWith(".json")) return "json";
  if (lower.endsWith(".yaml") || lower.endsWith(".yml")) return "yaml";
  return fallback;
}

export function createWorkspaceFile(
  name: string,
  source: string,
  format: ModelFormat = fileFormatFromName(name),
  dirty = false,
): WorkspaceFile {
  return { id: newFileId(), name, format, source, dirty, breakpoints: [] };
}

export function nextUntitledName(files: WorkspaceFile[]): string {
  const names = new Set(files.map((file) => file.name));
  for (let index = 1; index < 10_000; index += 1) {
    const candidate = `untitled-${index}.yaml`;
    if (!names.has(candidate)) return candidate;
  }
  return `untitled-${newFileId()}.yaml`;
}

export function loadStoredWorkspace(): StoredWorkspace | null {
  let raw: string | null = null;
  try {
    raw = window.localStorage.getItem(STORAGE_KEY);
  } catch {
    return null;
  }
  if (!raw) return null;
  try {
    const parsed = JSON.parse(raw) as {
      files?: unknown;
      activeId?: unknown;
    };
    if (!Array.isArray(parsed.files)) return null;
    const files: WorkspaceFile[] = [];
    for (const candidate of parsed.files) {
      if (!candidate || typeof candidate !== "object") continue;
      const entry = candidate as Record<string, unknown>;
      if (
        typeof entry.id !== "string" ||
        typeof entry.name !== "string" ||
        (entry.format !== "yaml" && entry.format !== "json") ||
        typeof entry.source !== "string"
      ) {
        continue;
      }
      const breakpoints = Array.isArray(entry.breakpoints)
        ? entry.breakpoints.filter(
            (line): line is number =>
              typeof line === "number" &&
              Number.isInteger(line) &&
              line > 0,
          )
        : [];
      files.push({
        id: entry.id,
        name: entry.name,
        format: entry.format,
        source: entry.source,
        dirty: entry.dirty === true,
        breakpoints: [...new Set(breakpoints)].sort((left, right) => left - right),
      });
    }
    if (files.length === 0) return null;
    const activeId =
      typeof parsed.activeId === "string" &&
      files.some((file) => file.id === parsed.activeId)
        ? parsed.activeId
        : files[0].id;
    return { files, activeId };
  } catch {
    return null;
  }
}

export function saveStoredWorkspace(
  files: WorkspaceFile[],
  activeId: string,
): void {
  try {
    window.localStorage.setItem(
      STORAGE_KEY,
      JSON.stringify({ files, activeId }),
    );
  } catch {
    // localStorage may be unavailable or over quota.
  }
}

export function getSavePicker(): SaveFilePicker | null {
  const candidate = (
    window as unknown as { showSaveFilePicker?: SaveFilePicker }
  ).showSaveFilePicker;
  return typeof candidate === "function" ? candidate.bind(window) : null;
}

export function downloadText(filename: string, text: string): void {
  const type = filename.toLowerCase().endsWith(".json")
    ? "application/json;charset=utf-8"
    : "text/yaml;charset=utf-8";
  const blob = new Blob([text], { type });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  URL.revokeObjectURL(url);
}
