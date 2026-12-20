import { useEffect, useRef, useState } from "react";
import { formatError, type StudioApi } from "./api";
import type {
  MigrationApplyResponse,
  MigrationPreviewResponse,
  ModelFormat,
} from "./model";

interface MigrationPanelProps {
  api: StudioApi;
  source: string;
  format: ModelFormat;
  modelValid: boolean;
}

type ParsedBackfills =
  | { values: Record<string, unknown>; error: null }
  | { values: null; error: string };

function parseBackfills(text: string): ParsedBackfills {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text || "{}");
  } catch (error) {
    return {
      values: null,
      error: `INVALID_BACKFILLS: ${error instanceof Error ? error.message : String(error)}`,
    };
  }
  if (parsed === null || typeof parsed !== "object" || Array.isArray(parsed)) {
    return {
      values: null,
      error: "INVALID_BACKFILLS: backfills must be a JSON object",
    };
  }
  const values: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(parsed as Record<string, unknown>)) {
    const trimmed = key.trim();
    if (!trimmed || !trimmed.includes(".")) {
      return {
        values: null,
        error: `INVALID_BACKFILLS: invalid key \`${key}\` (expected entity.field)`,
      };
    }
    if (
      value !== null &&
      typeof value !== "string" &&
      typeof value !== "boolean" &&
      typeof value !== "number"
    ) {
      return {
        values: null,
        error: `INVALID_BACKFILLS: value for \`${key}\` must be a JSON scalar`,
      };
    }
    values[trimmed] = value;
  }
  return { values, error: null };
}

export function MigrationPanel({
  api,
  source,
  format,
  modelValid,
}: MigrationPanelProps) {
  const [backfillsText, setBackfillsText] = useState("{}");
  const [allowDestructive, setAllowDestructive] = useState(false);
  const [preview, setPreview] = useState<MigrationPreviewResponse | null>(null);
  const [applied, setApplied] = useState<MigrationApplyResponse | null>(null);
  const [localError, setLocalError] = useState<string | null>(null);
  const [requestError, setRequestError] = useState<string | null>(null);
  const [loading, setLoading] = useState<"preview" | "apply" | null>(null);

  const currentKey = `${source}\u0000${format}\u0000${backfillsText}`;
  const keyRef = useRef(currentKey);
  keyRef.current = currentKey;

  useEffect(() => {
    setPreview(null);
    setApplied(null);
    setRequestError(null);
  }, [source, format, backfillsText]);

  const requestPreview = async () => {
    const parsed = parseBackfills(backfillsText);
    if (!parsed.values) {
      setLocalError(parsed.error);
      return;
    }
    setLocalError(null);
    setRequestError(null);
    setApplied(null);
    const requestKey = currentKey;
    setLoading("preview");
    try {
      const response = await api.previewMigration(
        source,
        format,
        parsed.values,
      );
      if (keyRef.current === requestKey) {
        setPreview(response);
      }
    } catch (error) {
      if (keyRef.current === requestKey) {
        setRequestError(formatError(error));
      }
    } finally {
      setLoading(null);
    }
  };

  const requestApply = async () => {
    const parsed = parseBackfills(backfillsText);
    if (!parsed.values) {
      setLocalError(parsed.error);
      return;
    }
    setLocalError(null);
    setRequestError(null);
    const requestKey = currentKey;
    setLoading("apply");
    try {
      const response = await api.applyMigration(
        source,
        format,
        parsed.values,
        allowDestructive,
      );
      if (keyRef.current === requestKey) {
        setApplied(response);
      }
    } catch (error) {
      if (keyRef.current === requestKey) {
        setRequestError(formatError(error));
      }
    } finally {
      setLoading(null);
    }
  };

  const destructive =
    preview?.plan?.changes.some((change) => change.class === "destructive") ??
    false;
  const canApply =
    modelValid &&
    preview !== null &&
    preview.valid &&
    !preview.up_to_date &&
    (!destructive || allowDestructive);

  return (
    <section className="panel" aria-label="Schema migrations">
      <h2>Schema migrations</h2>
      {!modelValid && <p>Fix model diagnostics before planning migrations.</p>}
      <div className="form-row">
        <label htmlFor="migration-backfills">Backfill values (JSON)</label>
        <textarea
          id="migration-backfills"
          rows={3}
          value={backfillsText}
          onChange={(event) => setBackfillsText(event.target.value)}
        />
      </div>
      <label className="checkbox-row">
        <input
          type="checkbox"
          checked={allowDestructive}
          onChange={(event) => setAllowDestructive(event.target.checked)}
        />
        Allow destructive changes
      </label>
      <div className="button-row">
        <button
          type="button"
          disabled={!modelValid || loading !== null}
          onClick={() => void requestPreview()}
        >
          {loading === "preview" ? "Previewing…" : "Preview migration"}
        </button>
        <button
          type="button"
          disabled={!canApply || loading !== null}
          onClick={() => void requestApply()}
        >
          {loading === "apply" ? "Applying…" : "Apply migration"}
        </button>
      </div>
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
      {preview && !preview.valid && preview.diagnostics.length > 0 && (
        <div className="error-banner" role="alert">
          {preview.diagnostics[0].code} at {preview.diagnostics[0].path}:{" "}
          {preview.diagnostics[0].message}
        </div>
      )}
      {preview && preview.valid && preview.up_to_date && (
        <p className="migration-status">
          Schema is up to date (version {preview.active_version}, migrations{" "}
          {preview.migrations}).
        </p>
      )}
      {preview?.plan && (
        <div className="migration-plan">
          <p>
            <strong>
              Plan v{preview.plan.from_version ?? "none"} → v
              {preview.plan.to_version}
            </strong>{" "}
            <code>{preview.plan.plan_hash}</code>
          </p>
          {preview.plan.changes.length === 0 ? (
            <p className="muted">No schema changes.</p>
          ) : (
            <ul className="migration-changes">
              {preview.plan.changes.map((change, index) => (
                <li key={`${change.kind}:${change.entity}:${change.field ?? index}`}>
                  <span className={`migration-class ${change.class}`}>
                    {change.class}
                  </span>{" "}
                  {change.kind} {change.entity}
                  {change.field ? `.${change.field}` : ""}
                  {change.detail ? ` (${change.detail})` : ""}
                  {change.transformation
                    ? ` — ${change.transformation}`
                    : ""}
                </li>
              ))}
            </ul>
          )}
          {destructive && (
            <p className="migration-warning">
              This plan contains destructive changes; check Allow destructive
              changes before applying.
            </p>
          )}
        </div>
      )}
      {applied && (
        <div className="migration-result" role="status">
          {applied.up_to_date
            ? "Schema is already up to date; no migration applied."
            : applied.applied
              ? `Applied migration v${applied.migration?.from_version ?? "none"} → v${applied.migration?.to_version ?? applied.active_version} (${applied.migration?.plan_hash ?? ""}, status ${applied.migration?.status ?? "applied"}).`
              : "Migration was not applied."}
        </div>
      )}
    </section>
  );
}
