import { useEffect, useMemo, useRef, useState } from "react";
import { StudioApi, formatError } from "./api";
import { DiagnosticsPanel } from "./DiagnosticsPanel";
import { EvalPanel } from "./EvalPanel";
import { GraphPanel } from "./GraphPanel";
import { InspectorPanel } from "./InspectorPanel";
import { MigrationPanel } from "./MigrationPanel";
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
  const [format, setFormat] = useState<ModelFormat>("yaml");
  const [source, setSource] = useState("");
  const [loadError, setLoadError] = useState<string | null>(null);
  const [checking, setChecking] = useState(false);
  const [snapshot, setSnapshot] = useState<CheckSnapshot | null>(null);
  const [checkError, setCheckError] = useState<string | null>(null);
  const [graph, setGraph] = useState<GraphResponse | null>(null);
  const [graphError, setGraphError] = useState<string | null>(null);
  const [graphLoading, setGraphLoading] = useState(false);
  const initialised = useRef(false);

  useEffect(() => {
    if (initialised.current) return;
    initialised.current = true;
    let cancelled = false;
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
          setSource(preferred.source);
          setFormat("yaml");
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
    setSource(template.source);
    setFormat("yaml");
  };

  const openFile = async (file: File | undefined) => {
    if (!file) return;
    try {
      const text = await file.text();
      setSource(text);
      setFormat(file.name.toLowerCase().endsWith(".json") ? "json" : "yaml");
      setLoadError(null);
    } catch (error) {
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
          <label>
            Open file
            <input
              aria-label="Open model file"
              type="file"
              accept=".yaml,.yml,.json"
              onChange={(event) => {
                void openFile(event.target.files?.[0]);
                event.target.value = "";
              }}
            />
          </label>
          <label>
            Format
            <select
              aria-label="Format"
              value={format}
              onChange={(event) =>
                setFormat(event.target.value as ModelFormat)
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
        </div>
      </header>

      {loadError && (
        <div className="error-banner" role="alert">
          {loadError}
        </div>
      )}

      <main className="studio-layout">
        <section className="panel editor-panel">
          <h2>Model source</h2>
          <textarea
            aria-label="Model source"
            className="model-editor"
            spellCheck={false}
            value={source}
            onChange={(event) => setSource(event.target.value)}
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
