import type { CheckResponse } from "./model";

interface DiagnosticsPanelProps {
  response: CheckResponse | null;
  error: string | null;
  checking: boolean;
}

export function DiagnosticsPanel({
  response,
  error,
  checking,
}: DiagnosticsPanelProps) {
  return (
    <section className="panel" aria-label="Diagnostics">
      <h2>Diagnostics</h2>
      {checking && <p>Checking model…</p>}
      {error && (
        <div className="error-banner" role="alert">
          {error}
        </div>
      )}
      {!checking && !error && !response && <p>No model source.</p>}
      {!checking && !error && response?.valid && (
        <p className="status-valid">Model is valid.</p>
      )}
      {!checking && !error && response && !response.valid && (
        <ul className="diagnostic-list">
          {response.diagnostics.map((diagnostic, index) => (
            <li key={`${diagnostic.path}-${diagnostic.code}-${index}`}>
              <code>{diagnostic.code}</code> at <code>{diagnostic.path}</code>:{" "}
              {diagnostic.message}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
