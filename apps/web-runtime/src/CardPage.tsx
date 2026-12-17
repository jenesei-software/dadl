import { Fragment, useEffect, useState } from "react";
import type { DadlApi } from "./api";
import { evaluateCondition, recordContext } from "./conditions";
import { defaultActionLabel, formatError, formatValue, humanize } from "./format";
import type {
  CardPageModel,
  RecordJson,
  ViewActionModel,
  ViewRoute,
} from "./model";

interface CardPageProps {
  api: DadlApi;
  page: CardPageModel;
  recordId?: string;
  actor: string;
  fallbackView: string;
  onNavigate: (route: ViewRoute) => void;
}

export function CardPage({
  api,
  page,
  recordId,
  actor,
  fallbackView,
  onNavigate,
}: CardPageProps) {
  const [record, setRecord] = useState<RecordJson | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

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

  const context = recordContext(record);

  return (
    <>
      <div className="page-header">
        <h2>{page.title}</h2>
        <div className="toolbar">
          {(page.actions ?? [])
            .filter((action) => evaluateCondition(action.visible_when, context))
            .map((action, index) => (
              <button
                key={`${action.kind}-${action.label ?? index}`}
                type="button"
                className={action.kind === "delete" ? "danger" : ""}
                disabled={busy || loading}
                onClick={() => void runAction(action)}
              >
                {action.label ?? defaultActionLabel(action.kind)}
              </button>
            ))}
        </div>
      </div>

      {loading && <p>Loading record…</p>}
      {error && (
        <div className="error-banner" role="alert">
          {error}
        </div>
      )}
      {!loading && record && (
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
      )}
    </>
  );
}
