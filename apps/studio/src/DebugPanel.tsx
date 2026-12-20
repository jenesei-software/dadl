import { useEffect, useState } from "react";
import { formatError, type StudioApi } from "./api";
import type {
  EntityInspect,
  ModelFormat,
  TraceReport,
  TraceStep,
} from "./model";

interface DebugPanelProps {
  api: StudioApi;
  source: string;
  format: ModelFormat;
  entities: EntityInspect[];
  modelValid: boolean;
  breakpoints: number[];
}

export function DebugPanel({
  api,
  source,
  format,
  entities,
  modelValid,
  breakpoints,
}: DebugPanelProps) {
  const [entity, setEntity] = useState("");
  const [contextText, setContextText] = useState("{}");
  const [trace, setTrace] = useState<TraceReport | null>(null);
  const [currentIndex, setCurrentIndex] = useState<number | null>(null);
  const [status, setStatus] = useState<"paused" | "completed" | null>(null);
  const [localError, setLocalError] = useState<string | null>(null);
  const [requestError, setRequestError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (entities.length === 0) {
      setEntity("");
      return;
    }
    if (!entities.some((item) => item.name === entity)) {
      setEntity(entities[0].name);
    }
  }, [entities, entity]);

  const startDebug = async () => {
    setLocalError(null);
    setRequestError(null);
    let context: unknown;
    try {
      context = JSON.parse(contextText);
    } catch (error) {
      setLocalError(
        `INVALID_CONTEXT: ${error instanceof Error ? error.message : String(error)}`,
      );
      return;
    }
    if (
      context === null ||
      typeof context !== "object" ||
      Array.isArray(context)
    ) {
      setLocalError("INVALID_CONTEXT: context must be a JSON object");
      return;
    }
    setLoading(true);
    try {
      const response = await api.trace(
        source,
        format,
        entity,
        context as Record<string, unknown>,
      );
      if (!response.valid || !response.trace) {
        setTrace(null);
        setCurrentIndex(null);
        setStatus(null);
        if (response.error) {
          setRequestError(`${response.error.code}: ${response.error.message}`);
        } else if (response.diagnostics.length > 0) {
          setRequestError(
            `${response.diagnostics[0].code} at ${response.diagnostics[0].path}: ${response.diagnostics[0].message}`,
          );
        } else {
          setRequestError("Trace failed");
        }
        return;
      }
      setTrace(response.trace);
      const steps = response.trace.steps;
      const breakpointIndex = steps.findIndex(
        (step) =>
          step.line !== undefined && breakpoints.includes(step.line),
      );
      if (breakpointIndex >= 0) {
        setCurrentIndex(breakpointIndex);
        setStatus("paused");
      } else {
        setCurrentIndex(steps.length > 0 ? steps.length - 1 : null);
        setStatus("completed");
      }
    } catch (error) {
      setRequestError(formatError(error));
    } finally {
      setLoading(false);
    }
  };

  const stepNext = () => {
    if (!trace || currentIndex === null) return;
    if (currentIndex + 1 < trace.steps.length) {
      setCurrentIndex(currentIndex + 1);
      setStatus("paused");
    } else {
      setStatus("completed");
      setCurrentIndex(trace.steps.length - 1);
    }
  };

  const continueDebug = () => {
    if (!trace || currentIndex === null) return;
    const next = trace.steps.findIndex(
      (step, index) =>
        index > currentIndex &&
        step.line !== undefined &&
        breakpoints.includes(step.line),
    );
    if (next >= 0) {
      setCurrentIndex(next);
      setStatus("paused");
    } else {
      setStatus("completed");
      setCurrentIndex(trace.steps.length - 1);
    }
  };

  const stopDebug = () => {
    setTrace(null);
    setCurrentIndex(null);
    setStatus(null);
    setRequestError(null);
  };

  const currentStep: TraceStep | null =
    trace && currentIndex !== null && status === "paused"
      ? trace.steps[currentIndex] ?? null
      : null;
  const executedSteps =
    trace && status
      ? status === "completed"
        ? trace.steps
        : trace.steps.slice(0, (currentIndex ?? 0) + 1)
      : [];

  return (
    <section className="panel" aria-label="Breakpoint debugger">
      <h2>Breakpoint debugger</h2>
      {!modelValid && (
        <p>Fix model diagnostics before tracing computed fields.</p>
      )}
      <div className="form-row">
        <label htmlFor="debug-entity">Entity</label>
        <select
          id="debug-entity"
          value={entity}
          onChange={(event) => setEntity(event.target.value)}
        >
          {entities.length === 0 && <option value="">—</option>}
          {entities.map((item) => (
            <option key={item.name} value={item.name}>
              {item.name}
            </option>
          ))}
        </select>
      </div>
      <div className="form-row">
        <label htmlFor="debug-context">Debug context JSON</label>
        <textarea
          id="debug-context"
          rows={3}
          value={contextText}
          onChange={(event) => setContextText(event.target.value)}
        />
      </div>
      <div className="button-row">
        <button
          type="button"
          disabled={loading || !entity || !modelValid}
          onClick={() => void startDebug()}
        >
          {loading ? "Tracing…" : "Start debug"}
        </button>
        {trace && status === "paused" && (
          <>
            <button type="button" onClick={stepNext}>
              Step
            </button>
            <button type="button" onClick={continueDebug}>
              Continue
            </button>
          </>
        )}
        {trace && <button type="button" onClick={stopDebug}>Stop</button>}
      </div>
      {breakpoints.length > 0 && (
        <p className="muted">Breakpoints: {breakpoints.join(", ")}</p>
      )}
      {localError && (
        <div className="error-banner" role="alert">
          {localError}
        </div>
      )}
      {requestError && (
        <div className="error-banner" role="alert">
          {requestError}
        </div>
      )}
      {trace?.error && (
        <div className="error-banner" role="alert">
          {trace.error.code}: {trace.error.message}
        </div>
      )}
      {trace && status === "completed" && (
        <p className="debug-status">
          Run completed ({trace.steps.length} steps).
        </p>
      )}
      {currentStep && (
        <div className="debug-current">
          <p>
            <strong>
              Paused at {currentStep.field}
              {currentStep.line !== undefined
                ? ` (line ${currentStep.line})`
                : ""}
            </strong>
          </p>
          <p>
            <strong>Expression:</strong>{" "}
            <code>{currentStep.expression}</code>
          </p>
          <p>
            <strong>Dependencies:</strong>{" "}
            {currentStep.dependencies.length > 0
              ? currentStep.dependencies.join(", ")
              : "none"}
          </p>
          <p>
            <strong>Value:</strong>{" "}
            <code>
              {currentStep.error
                ? `${currentStep.error.code}: ${currentStep.error.message}`
                : JSON.stringify(currentStep.value ?? null)}
            </code>
          </p>
        </div>
      )}
      {executedSteps.length > 0 && (
        <>
          <h3>Executed steps</h3>
          <ol className="debug-steps">
            {executedSteps.map((step, index) => (
              <li
                key={`${step.field}:${index}`}
                className={index === currentIndex ? "current" : ""}
              >
                {step.field}
                {step.line !== undefined ? ` (line ${step.line})` : ""} ={" "}
                {step.error
                  ? `${step.error.code}: ${step.error.message}`
                  : JSON.stringify(step.value ?? null)}
              </li>
            ))}
          </ol>
        </>
      )}
    </section>
  );
}
