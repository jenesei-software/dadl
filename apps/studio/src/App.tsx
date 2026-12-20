import { useEffect, useMemo, useRef, useState } from "react";
import { StudioApi, formatError } from "./api";
import { DebugPanel } from "./DebugPanel";
import { DiagnosticsPanel } from "./DiagnosticsPanel";
import { EvalPanel } from "./EvalPanel";
import { GraphPanel } from "./GraphPanel";
import { InspectorPanel } from "./InspectorPanel";
import { MigrationPanel } from "./MigrationPanel";
import { ModelEditor } from "./ModelEditor";
import {
  createWorkspaceFile,
  downloadText,
  fileFormatFromName,
  getSavePicker,
  loadStoredWorkspace,
  nextUntitledName,
  saveStoredWorkspace,
  type SaveFileHandle,
  type WorkspaceFile,
} from "./workspace";
import type {
  CheckResponse,
  GraphResponse,
  ModelFormat,
  TemplateInfo,
} from "./model";

interface CheckSnapshot {
  response: CheckResponse;
  source: string;
  format: ModelFormat;
}

export function App({ apiBaseUrl = "" }: { apiBaseUrl?: string }) {
  const api = useMemo(() => new StudioApi(apiBaseUrl), [apiBaseUrl]);
  const [templates, setTemplates] = useState<TemplateInfo[]>([]);
  const [templateName, setTemplateName] = useState("");
  const [files, setFiles] = useState<WorkspaceFile[]>([]);
  const [activeId, setActiveId] = useState("");
  const [loadError, setLoadError] = useState<string | null>(null);
  const [saveMessage, setSaveMessage] = useState<string | null>(null);
  const [checking, setChecking] = useState(false);
  const [snapshot, setSnapshot] = useState<CheckSnapshot | null>(null);
  const [checkError, setCheckError] = useState<string | null>(null);
  const [graph, setGraph] = useState<GraphResponse | null>(null);
  const [graphError, setGraphError] = useState<string | null>(null);
  const [graphLoading, setGraphLoading] = useState(false);
  const initialised = useRef(false);
  const fileHandles = useRef(new Map<string, SaveFileHandle>());

  const activeFile =
    files.find((file) => file.id === activeId) ?? files[0] ?? null;
  const activeFileId = activeFile?.id ?? "";
  const source = activeFile?.source ?? "";
  const format: ModelFormat = activeFile?.format ?? "yaml";
  const breakpoints = activeFile?.breakpoints ?? [];

  const patchFile = (id: string, patch: Partial<WorkspaceFile>) => {
    setFiles((current) =>
      current.map((file) => (file.id === id ? { ...file, ...patch } : file)),
    );
  };
  const updateActiveFile = (patch: Partial<WorkspaceFile>) => {
    if (!activeFileId) return;
    patchFile(activeFileId, patch);
  };

  useEffect(() => {
    if (initialised.current) return;
    initialised.current = true;
    let cancelled = false;
    const restored = loadStoredWorkspace();
    if (restored) {
      setFiles(restored.files);
      setActiveId(restored.activeId);
    }
    api
      .templates()
      .then((response) => {
        if (cancelled) return;
        setTemplates(response.templates);
        const preferred =
          response.templates.find((template) => template.name === "issue-tracker") ??
          response.templates[0];
        if (preferred) {
          setTemplateName(preferred.name);
          if (!restored && response.templates.length > 0) {
            const file = createWorkspaceFile(
              `${preferred.name}.yaml`,
              preferred.source,
              "yaml",
            );
            setFiles([file]);
            setActiveId(file.id);
          }
        }
      })
      .catch((error: unknown) => {
        if (!cancelled) setLoadError(formatError(error));
      });
    return () => {
      cancelled = true;
    };
  }, [api]);

  useEffect(() => {
    if (files.length > 0) {
      saveStoredWorkspace(files, activeId || files[0].id);
    }
  }, [files, activeId]);

  useEffect(() => {
    if (source.trim().length === 0) {
      setChecking(false);
      setSnapshot(null);
      setCheckError(null);
      return;
    }
    let cancelled = false;
    setChecking(true);
    const timer = setTimeout(() => {
      api
        .check(source, format)
        .then((response) => {
          if (cancelled) return;
          setSnapshot({ response, source, format });
          setCheckError(null);
        })
        .catch((error: unknown) => {
          if (cancelled) return;
          setSnapshot(null);
          setCheckError(formatError(error));
        })
        .finally(() => {
          if (!cancelled) setChecking(false);
        });
    }, 150);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [api, source, format]);

  useEffect(() => {
    if (!snapshot) {
      setGraph(null);
      setGraphError(null);
      return;
    }
    if (!snapshot.response.valid) {
      setGraph(null);
      setGraphError(null);
      setGraphLoading(false);
      return;
    }
    let cancelled = false;
    setGraphLoading(true);
    setGraphError(null);
    api
      .graph(snapshot.source, snapshot.format)
      .then((response) => {
        if (cancelled) return;
        setGraph(response);
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        setGraph(null);
        setGraphError(formatError(error));
      })
      .finally(() => {
        if (!cancelled) setGraphLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [api, snapshot]);

  const loadTemplate = () => {
    const template = templates.find((item) => item.name === templateName);
    if (!template) return;
    const name = `${template.name}.yaml`;
    const existing = files.find((file) => file.name === name);
    if (existing) {
      patchFile(existing.id, {
        source: template.source,
        format: "yaml",
        dirty: false,
      });
      setActiveId(existing.id);
    } else {
      const file = createWorkspaceFile(name, template.source, "yaml");
      setFiles((current) => [...current, file]);
      setActiveId(file.id);
    }
    setLoadError(null);
    setSaveMessage(null);
  };

  const createFile = () => {
    const file = createWorkspaceFile(
      nextUntitledName(files),
      "",
      "yaml",
      false,
    );
    setFiles((current) => [...current, file]);
    setActiveId(file.id);
    setLoadError(null);
    setSaveMessage(null);
  };

  const closeFile = (id: string) => {
    if (files.length === 0) return;
    fileHandles.current.delete(id);
    const index = files.findIndex((file) => file.id === id);
    let remaining = files.filter((file) => file.id !== id);
    if (remaining.length === 0) {
      const replacement = createWorkspaceFile("untitled.yaml", "", "yaml");
      remaining = [replacement];
      setActiveId(replacement.id);
    } else if (id === activeFileId) {
      const nextIndex = Math.min(Math.max(index, 0), remaining.length - 1);
      setActiveId(remaining[nextIndex].id);
    }
    setFiles(remaining);
    setSaveMessage(null);
  };

  const openFiles = async (selected: FileList | File[] | null) => {
    if (!selected) return;
    const list = Array.from(selected);
    if (list.length === 0) return;
    try {
      const existingByName = new Map(files.map((file) => [file.name, file]));
      const loaded: WorkspaceFile[] = [];
      for (const file of list) {
        const text = await file.text();
        const existing = existingByName.get(file.name);
        const format = fileFormatFromName(file.name);
        if (existing) {
          loaded.push({
            ...existing,
            source: text,
            format,
            dirty: false,
          });
        } else {
          loaded.push(createWorkspaceFile(file.name, text, format, false));
        }
        existingByName.set(file.name, loaded[loaded.length - 1]);
      }
      const byName = new Map(loaded.map((file) => [file.name, file]));
      setFiles((current) => {
        const next = current.map((file) => {
          const replacement = byName.get(file.name);
          return replacement ? { ...file, source: replacement.source, format: replacement.format, dirty: false } : file;
        });
        for (const file of loaded) {
          if (!next.some((candidate) => candidate.name === file.name)) {
            next.push(file);
          }
        }
        return next;
      });
      setActiveId(loaded[0].id);
      setLoadError(null);
      setSaveMessage(null);
    } catch (error) {
      setLoadError(error instanceof Error ? error.message : String(error));
    }
  };

  const renameActiveFile = (name: string) => {
    if (!activeFile) return;
    updateActiveFile({
      name,
      format: fileFormatFromName(name, activeFile.format),
      dirty: true,
    });
    setSaveMessage(null);
  };

  const toggleBreakpoint = (line: number) => {
    if (!activeFileId) return;
    setFiles((current) =>
      current.map((file) => {
        if (file.id !== activeFileId) return file;
        const active = file.breakpoints.includes(line);
        const next = active
          ? file.breakpoints.filter((candidate) => candidate !== line)
          : [...file.breakpoints, line];
        return {
          ...file,
          breakpoints: [...new Set(next)].sort((left, right) => left - right),
        };
      }),
    );
  };

  const markClean = (id: string) => {
    setFiles((current) =>
      current.map((file) =>
        file.id === id ? { ...file, dirty: false } : file,
      ),
    );
  };

  const saveActiveFile = async () => {
    if (!activeFile) return;
    setLoadError(null);
    setSaveMessage(null);
    try {
      let handle = fileHandles.current.get(activeFile.id) ?? null;
      if (!handle) {
        const picker = getSavePicker();
        if (picker) {
          handle = await picker({
            suggestedName: activeFile.name,
            types: [
              {
                description: "DADL model",
                accept: {
                  "application/yaml": [".yaml", ".yml"],
                  "application/json": [".json"],
                },
              },
            ],
          });
          fileHandles.current.set(activeFile.id, handle);
        }
      }
      if (handle) {
        const writable = await handle.createWritable();
        await writable.write(activeFile.source);
        await writable.close();
        const savedName = handle.name || activeFile.name;
        setFiles((current) =>
          current.map((file) =>
            file.id === activeFile.id
              ? {
                  ...file,
                  name: savedName,
                  format: fileFormatFromName(savedName, file.format),
                  dirty: false,
                }
              : file,
          ),
        );
        setSaveMessage(`Saved ${savedName}`);
        return;
      }
      downloadText(activeFile.name, activeFile.source);
      markClean(activeFile.id);
      setSaveMessage(`Downloaded ${activeFile.name}`);
    } catch (error) {
      if (
        error &&
        typeof error === "object" &&
        "name" in error &&
        (error as { name?: string }).name === "AbortError"
      ) {
        return;
      }
      setLoadError(error instanceof Error ? error.message : String(error));
    }
  };

  const checkResponse = snapshot?.response ?? null;
  const modelValid = checkResponse?.valid ?? false;
  const errorCount = checkResponse?.diagnostics.length ?? 0;
  const statusText = checking
    ? "Checking…"
    : checkError
      ? "Request error"
      : checkResponse
        ? checkResponse.valid
          ? "Model valid"
          : `${errorCount} error${errorCount === 1 ? "" : "s"}`
        : "No model";

  return (
    <div className="studio-shell">
      <header className="studio-topbar">
        <h1>DADL Studio</h1>
        <div className="toolbar">
          <label>
            Template
            <select
              aria-label="Template"
              value={templateName}
              onChange={(event) => setTemplateName(event.target.value)}
            >
              {templates.map((template) => (
                <option key={template.name} value={template.name}>
                  {template.name}
                </option>
              ))}
            </select>
          </label>
          <button type="button" onClick={loadTemplate}>
            Load Template
          </button>
          <button type="button" onClick={createFile}>
            New file
          </button>
          <label>
            Open file
            <input
              aria-label="Open model file"
              type="file"
              multiple
              accept=".yaml,.yml,.json"
              onChange={(event) => {
                void openFiles(event.target.files);
                event.target.value = "";
              }}
            />
          </label>
          <button
            type="button"
            disabled={!activeFile}
            onClick={() => void saveActiveFile()}
          >
            Save file
          </button>
          <label>
            Format
            <select
              aria-label="Format"
              value={format}
              onChange={(event) =>
                updateActiveFile({
                  format: event.target.value as ModelFormat,
                  dirty: true,
                })
              }
            >
              <option value="yaml">yaml</option>
              <option value="json">json</option>
            </select>
          </label>
          <span
            className={
              modelValid ? "status-badge valid" : "status-badge invalid"
            }
            role="status"
          >
            {statusText}
          </span>
          {saveMessage && (
            <span className="save-status" role="status">
              {saveMessage}
            </span>
          )}
        </div>
      </header>

      {loadError && (
        <div className="error-banner" role="alert">
          {loadError}
        </div>
      )}

      <main className="studio-layout">
        <section className="panel editor-panel">
          <div className="workspace-tabs" role="tablist" aria-label="Workspace files">
            {files.map((file) => {
              const active = file.id === activeFileId;
              return (
                <div
                  key={file.id}
                  className={`workspace-tab ${active ? "active" : ""}`}
                >
                  <button
                    type="button"
                    role="tab"
                    aria-selected={active}
                    className="workspace-tab-button"
                    onClick={() => setActiveId(file.id)}
                  >
                    {file.name}
                    {file.dirty ? " *" : ""}
                  </button>
                  <button
                    type="button"
                    className="workspace-tab-close"
                    aria-label={`Close ${file.name}`}
                    onClick={() => closeFile(file.id)}
                  >
                    ×
                  </button>
                </div>
              );
            })}
          </div>
          <div className="editor-header">
            <h2>Model source</h2>
            <label>
              File name
              <input
                aria-label="File name"
                type="text"
                value={activeFile?.name ?? ""}
                onChange={(event) => renameActiveFile(event.target.value)}
              />
            </label>
          </div>
          <ModelEditor
            value={source}
            onChange={(next) => updateActiveFile({ source: next, dirty: true })}
            breakpoints={breakpoints}
            onToggleBreakpoint={toggleBreakpoint}
            fetchCompletions={async (line, column) => {
              const response = await api.complete(
                source,
                format,
                line,
                column,
              );
              return response.completions;
            }}
          />
          <DiagnosticsPanel
            response={checkResponse}
            error={checkError}
            checking={checking}
          />
        </section>
        <div className="studio-side">
          <InspectorPanel inspect={checkResponse?.inspect ?? null} valid={modelValid} />
          <GraphPanel
            graph={graph?.graph ?? null}
            error={graphError ?? graph?.error?.message ?? null}
            loading={graphLoading}
            valid={modelValid}
          />
          <EvalPanel
            api={api}
            source={snapshot?.source ?? source}
            format={snapshot?.format ?? format}
            entities={checkResponse?.inspect?.entities ?? []}
            modelValid={modelValid}
          />
          <DebugPanel
            api={api}
            source={snapshot?.source ?? source}
            format={snapshot?.format ?? format}
            entities={checkResponse?.inspect?.entities ?? []}
            modelValid={modelValid}
            breakpoints={breakpoints}
          />
          <MigrationPanel
            api={api}
            source={snapshot?.source ?? source}
            format={snapshot?.format ?? format}
            modelValid={modelValid}
          />
        </div>
      </main>
    </div>
  );
}
