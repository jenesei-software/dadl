import { Fragment, useEffect, useState } from "react";
import type { DadlApi } from "./api";
import { evaluateCondition, recordContext } from "./conditions";
import { defaultActionLabel, formatError, formatValue, humanize } from "./format";
import { SectionsRenderer } from "./LayoutSections";
import {
  deniedPermissionHints,
  permissionHint,
} from "./permissions";
import type {
  CardPageModel,
  HistoryPageJson,
  IdentityResponseJson,
  RecordJson,
  ViewActionModel,
  ViewComponentModel,
  ViewRoute,
} from "./model";

interface CardPageProps {
  api: DadlApi;
  page: CardPageModel;
  recordId?: string;
  actor: string;
  identity?: IdentityResponseJson | null;
  fallbackView: string;
  components: Record<string, ViewComponentModel>;
  onNavigate: (route: ViewRoute) => void;
}

export function CardPage({
  api,
  page,
  recordId,
  actor,
  identity,
  fallbackView,
  components,
  onNavigate,
}: CardPageProps) {
  const [record, setRecord] = useState<RecordJson | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [historyOpen, setHistoryOpen] = useState(false);
  const [history, setHistory] = useState<HistoryPageJson | null>(null);
  const [historyLoading, setHistoryLoading] = useState(false);
  const [historyError, setHistoryError] = useState<string | null>(null);
  const [exporting, setExporting] = useState(false);

  useEffect(() => {
    if (!recordId) {
      setError("No record selected");
      setLoading(false);
      return;
    }
    let cancelled = false;
    setLoading(true);
    setError(null);
    api
      .get(page.entity, recordId)
      .then((result) => {
        if (!cancelled) setRecord(result);
      })
      .catch((requestError: unknown) => {
        if (!cancelled) {
          setError(formatError(requestError));
          setRecord(null);
        }
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [api, page.entity, recordId, actor]);

  const runAction = async (action: ViewActionModel) => {
    if (action.kind === "back") {
      onNavigate({ pageId: action.view ?? fallbackView });
      return;
    }
    if (action.kind === "create") {
      if (action.view) onNavigate({ pageId: action.view, mode: "create" });
      return;
    }
    if (!record) return;
    if (action.kind === "edit") {
      if (action.view) {
        onNavigate({
          pageId: action.view,
          recordId: record.id,
          mode: "edit",
        });
      }
      return;
    }
    if (action.kind === "view") {
      if (action.view) {
        onNavigate({ pageId: action.view, recordId: record.id });
      }
      return;
    }
    if (action.kind === "delete") {
      setBusy(true);
      setError(null);
      try {
        await api.delete(page.entity, record.id, record.version);
        onNavigate({ pageId: action.view ?? fallbackView });
      } catch (requestError: unknown) {
        setError(formatError(requestError));
      } finally {
        setBusy(false);
      }
    }
  };

  const loadHistory = async () => {
    if (!recordId) return;
    setHistoryOpen(true);
    setHistoryLoading(true);
    setHistoryError(null);
    try {
      setHistory(await api.history(page.entity, recordId));
    } catch (requestError: unknown) {
      setHistoryError(formatError(requestError));
      setHistory(null);
    } finally {
      setHistoryLoading(false);
    }
  };

  const exportHistory = async () => {
    if (!record) return;
    setExporting(true);
    setHistoryError(null);
    try {
      const csv = await api.historyCsv(page.entity, record.id);
      if (typeof URL.createObjectURL === "function") {
        const blob = new Blob([csv], { type: "text/csv;charset=utf-8" });
        const url = URL.createObjectURL(blob);
        const anchor = document.createElement("a");
        anchor.href = url;
        anchor.download = `${page.entity}-${record.id}-history.csv`;
        document.body.appendChild(anchor);
        anchor.click();
        anchor.remove();
        URL.revokeObjectURL(url);
      }
    } catch (requestError: unknown) {
      setHistoryError(formatError(requestError));
    } finally {
      setExporting(false);
    }
  };

  const context = recordContext(record);
  const deniedHints = deniedPermissionHints(
    identity,
    page.entity,
    page.actions ?? [],
  );

  return (
    <>
      <div className="page-header">
        <h2>{page.title}</h2>
        <div className="toolbar">
          {(page.actions ?? [])
            .filter((action) => evaluateCondition(action.visible_when, context))
            .map((action, index) => {
              const hint = permissionHint(identity, page.entity, action.kind);
              return (
                <button
                  key={`${action.kind}-${action.label ?? index}`}
                  type="button"
                  className={action.kind === "delete" ? "danger" : ""}
                  disabled={
                    busy ||
                    loading ||
                    (hint !== null && !hint.allowed)
                  }
                  title={hint?.text}
                  onClick={() => void runAction(action)}
                >
                  {action.label ?? defaultActionLabel(action.kind)}
                </button>
              );
            })}
          {!historyOpen && (
            <button
              type="button"
              disabled={loading || !record}
              onClick={() => void loadHistory()}
            >
              History
            </button>
          )}
          {record && (
            <button
              type="button"
              disabled={exporting}
              onClick={() => void exportHistory()}
            >
              Export CSV
            </button>
          )}
        </div>
      </div>

      {deniedHints.length > 0 && (
        <div className="permission-hints" aria-label="Permission hints">
          {deniedHints.map((text) => (
            <span key={text}>{text}</span>
          ))}
        </div>
      )}

      {loading && <p>Loading record…</p>}
      {error && (
        <div className="error-banner" role="alert">
          {error}
        </div>
      )}
      {!loading && record && (
        <>
          <section className="card">
            <dl className="detail-grid">
              {page.fields
                .filter((field) =>
                  evaluateCondition(field.visible_when, context),
                )
                .map((field) => (
                  <Fragment key={field.field}>
                    <dt>{field.label ?? humanize(field.field)}</dt>
                    <dd>{formatValue(context[field.field])}</dd>
                  </Fragment>
                ))}
            </dl>
          </section>
          {(page.sections?.length ?? 0) > 0 && (
            <div className="card-layout">
              <SectionsRenderer
                sections={page.sections ?? []}
                components={components}
                context={context}
              />
            </div>
          )}
        </>
      )}
      {historyOpen && (
        <section className="card" aria-label="Workflow history">
          <h3>History</h3>
          {historyLoading && <p>Loading history…</p>}
          {historyError && (
            <div className="error-banner" role="alert">
              {historyError}
            </div>
          )}
          {history && history.items.length === 0 && (
            <p className="muted">No workflow transitions recorded.</p>
          )}
          {history && history.items.length > 0 && (
            <table>
              <thead>
                <tr>
                  <th>From</th>
                  <th>To</th>
                  <th>Actor</th>
                  <th>Role</th>
                  <th>Occurred</th>
                </tr>
              </thead>
              <tbody>
                {history.items.map((entry) => (
                  <tr key={entry.id}>
                    <td>{entry.from}</td>
                    <td>{entry.to}</td>
                    <td>{entry.actor_id ?? "—"}</td>
                    <td>{entry.actor_role ?? "—"}</td>
                    <td>{entry.occurred_at}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </section>
      )}
    </>
  );
}
