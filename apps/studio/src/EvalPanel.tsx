import { useEffect, useState } from "react";
import { formatError, type StudioApi } from "./api";
import type { EntityInspect, EvalResponse, ModelFormat } from "./model";

interface EvalPanelProps {
  api: StudioApi;
  source: string;
  format: ModelFormat;
  entities: EntityInspect[];
  modelValid: boolean;
}

export function EvalPanel({
  api,
  source,
  format,
  entities,
  modelValid,
}: EvalPanelProps) {
  const [entity, setEntity] = useState("");
  const [expression, setExpression] = useState("");
  const [contextText, setContextText] = useState("{}");
  const [response, setResponse] = useState<EvalResponse | null>(null);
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

  const evaluate = async () => {
    setLocalError(null);
    setRequestError(null);
    setResponse(null);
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
      const result = await api.evaluate(
        source,
        format,
        entity,
        expression,
        context as Record<string, unknown>,
      );
      setResponse(result);
    } catch (error) {
      setRequestError(formatError(error));
    } finally {
      setLoading(false);
    }
  };

  return (
    <section className="panel" aria-label="Expression debugger">
      <h2>Expression debugger</h2>
      {!modelValid && <p>Fix model diagnostics before evaluating.</p>}
      <div className="form-row">
        <label htmlFor="eval-entity">Entity</label>
        <select
          id="eval-entity"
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
        <label htmlFor="eval-expression">Expression</label>
        <input
          id="eval-expression"
          type="text"
          value={expression}
          placeholder="price * quantity"
          onChange={(event) => setExpression(event.target.value)}
        />
      </div>
      <div className="form-row">
        <label htmlFor="eval-context">Context JSON</label>
        <textarea
          id="eval-context"
          rows={3}
          value={contextText}
          onChange={(event) => setContextText(event.target.value)}
        />
      </div>
      <button
        type="button"
        disabled={loading || !entity || expression.trim().length === 0}
        onClick={() => void evaluate()}
      >
        {loading ? "Evaluating…" : "Evaluate"}
      </button>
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
      {response && response.valid && response.result && (
        <div className="eval-result">
          <p>
            <strong>Result:</strong>{" "}
            <code>{JSON.stringify(response.result.value)}</code>
          </p>
          <p>
            <strong>Type:</strong> {response.result.type}
          </p>
          <p>
            <strong>References:</strong>{" "}
            {response.result.references.length > 0
              ? response.result.references.join(", ")
              : "none"}
          </p>
        </div>
      )}
      {response && !response.valid && response.error && (
        <div className="error-banner" role="alert">
          {response.error.code}: {response.error.message}
        </div>
      )}
      {response &&
        !response.valid &&
        !response.error &&
        response.diagnostics.length > 0 && (
          <div className="error-banner" role="alert">
            {response.diagnostics[0].code} at {response.diagnostics[0].path}:{" "}
            {response.diagnostics[0].message}
          </div>
        )}
    </section>
  );
}
