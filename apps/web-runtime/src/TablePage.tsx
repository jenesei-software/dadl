import { useEffect, useState } from "react";
import type { FormEvent } from "react";
import type { DadlApi } from "./api";
import { evaluateCondition, recordContext } from "./conditions";
import { defaultActionLabel, formatError, formatValue, humanize } from "./format";
import {
  deniedPermissionHints,
  permissionHint,
} from "./permissions";
import type {
  ApplicationModel,
  FieldModel,
  IdentityResponseJson,
  QueryFilterJson,
  RecordJson,
  TablePageModel,
  ViewActionKind,
  ViewActionModel,
  ViewFilterOperator,
  ViewRoute,
} from "./model";

interface TablePageProps {
  api: DadlApi;
  model: ApplicationModel;
  page: TablePageModel;
  actor: string;
  identity?: IdentityResponseJson | null;
  defaultView: string;
  onNavigate: (route: ViewRoute) => void;
}

interface FilterInput {
  op: ViewFilterOperator;
  value: string;
  nullChoice: "true" | "false";
}

const PAGE_LIMIT = 20;

function parseFilterValue(
  fieldModel: FieldModel | undefined,
  raw: string,
): unknown {
  if (!fieldModel) {
    return raw;
  }
  switch (fieldModel.type) {
    case "integer": {
      const parsed = Number(raw);
      return Number.isFinite(parsed) ? parsed : raw;
    }
    case "boolean":
      return raw === "true";
    case "decimal":
    case "string":
    case "email":
    case "text":
    case "date":
    case "datetime":
    case "enum":
    case "reference":
      return raw;
  }
}

function initialFilterInputs(page: TablePageModel): Record<string, FilterInput> {
  const inputs: Record<string, FilterInput> = {};
  for (const filter of page.filters ?? []) {
    inputs[filter.field] = {
      op: filter.operators[0] ?? "eq",
      value: "",
      nullChoice: "true",
    };
  }
  return inputs;
}

function isRowAction(kind: ViewActionKind): boolean {
  return kind === "view" || kind === "edit" || kind === "delete";
}

export function TablePage({
  api,
  model,
  page,
  actor,
  identity,
  defaultView,
  onNavigate,
}: TablePageProps) {
  const [records, setRecords] = useState<RecordJson[]>([]);
  const [total, setTotal] = useState(0);
  const [offset, setOffset] = useState(0);
  const [inputs, setInputs] = useState<Record<string, FilterInput>>(() =>
    initialFilterInputs(page),
  );
  const [appliedFilters, setAppliedFilters] = useState<QueryFilterJson[]>([]);
  const [refreshKey, setRefreshKey] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [busyId, setBusyId] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    api
      .query(page.entity, {
        filters: appliedFilters.length > 0 ? appliedFilters : undefined,
        limit: PAGE_LIMIT,
        offset,
      })
      .then((result) => {
        if (cancelled) return;
        setRecords(result.items);
        setTotal(result.total);
      })
      .catch((requestError: unknown) => {
        if (cancelled) return;
        setError(formatError(requestError));
        setRecords([]);
        setTotal(0);
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [api, page.entity, appliedFilters, offset, actor, refreshKey]);

  const updateInput = (field: string, patch: Partial<FilterInput>) => {
    setInputs((previous) => ({
      ...previous,
      [field]: { ...previous[field], ...patch },
    }));
  };

  const applyFilters = (event: FormEvent) => {
    event.preventDefault();
    const filters: QueryFilterJson[] = [];
    for (const filter of page.filters ?? []) {
      const input = inputs[filter.field];
      if (!input) continue;
      if (input.op === "isnull") {
        filters.push({
          field: filter.field,
          op: "isnull",
          value: input.nullChoice === "true",
        });
        continue;
      }
      const raw = input.value.trim();
      if (!raw) continue;
      const fieldModel = model.entities[page.entity]?.fields[filter.field];
      if (input.op === "in") {
        const items = raw
          .split(",")
          .map((item) => item.trim())
          .filter((item) => item.length > 0)
          .map((item) => parseFilterValue(fieldModel, item));
        if (items.length === 0) continue;
        filters.push({ field: filter.field, op: "in", value: items });
      } else {
        filters.push({
          field: filter.field,
          op: input.op,
          value: parseFilterValue(fieldModel, raw),
        });
      }
    }
    setAppliedFilters(filters);
    setOffset(0);
  };

  const clearFilters = () => {
    setInputs(initialFilterInputs(page));
    setAppliedFilters([]);
    setOffset(0);
  };

  const visibleColumns = page.columns.filter((column) => {
    if (records.length === 0) {
      return evaluateCondition(column.visible_when, {});
    }
    return records.some((record) =>
      evaluateCondition(column.visible_when, recordContext(record)),
    );
  });

  const actions = page.actions ?? [];
  const topActions = actions.filter((action) => !isRowAction(action.kind));
  const rowActions = actions.filter((action) => isRowAction(action.kind));
  const deniedHints = deniedPermissionHints(identity, page.entity, actions);

  const runAction = async (action: ViewActionModel, record?: RecordJson) => {
    if (action.kind === "create") {
      if (action.view) onNavigate({ pageId: action.view, mode: "create" });
      return;
    }
    if (action.kind === "back") {
      onNavigate({ pageId: action.view ?? defaultView });
      return;
    }
    if (!record) return;
    if (action.kind === "view") {
      if (action.view) {
        onNavigate({ pageId: action.view, recordId: record.id });
      }
      return;
    }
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
    if (action.kind === "delete") {
      setBusyId(record.id);
      setError(null);
      try {
        await api.delete(page.entity, record.id, record.version);
        setRefreshKey((value) => value + 1);
      } catch (requestError: unknown) {
        setError(formatError(requestError));
      } finally {
        setBusyId(null);
      }
    }
  };

  const columnCount = Math.max(
    1,
    visibleColumns.length + (rowActions.length > 0 ? 1 : 0),
  );
  const pageEnd = Math.min(offset + PAGE_LIMIT, total);

  return (
    <>
      <div className="page-header">
        <h2>{page.title}</h2>
        <div className="toolbar">
          {topActions
            .filter((action) =>
              evaluateCondition(action.visible_when, { ...recordContext() }),
            )
            .map((action, index) => {
              const hint = permissionHint(identity, page.entity, action.kind);
              return (
                <button
                  key={`${action.kind}-${action.label ?? index}`}
                  type="button"
                  disabled={hint !== null && !hint.allowed}
                  title={hint?.text}
                  onClick={() => void runAction(action)}
                >
                  {action.label ?? defaultActionLabel(action.kind)}
                </button>
              );
            })}
        </div>
      </div>

      {deniedHints.length > 0 && (
        <div className="permission-hints" aria-label="Permission hints">
          {deniedHints.map((text) => (
            <span key={text}>{text}</span>
          ))}
        </div>
      )}

      {error && (
        <div className="error-banner" role="alert">
          {error}
        </div>
      )}

      {(page.filters ?? []).length > 0 && (
        <form className="filter-bar" onSubmit={applyFilters}>
          {(page.filters ?? []).map((filter) => {
            const label = filter.label ?? humanize(filter.field);
            const input = inputs[filter.field];
            if (!input) return null;
            return (
              <div className="filter-control" key={filter.field}>
                <label htmlFor={`filter-${page.entity}-${filter.field}`}>
                  {label}
                </label>
                <div className="filter-inline">
                  <select
                    aria-label={`${label} operator`}
                    value={input.op}
                    onChange={(event) =>
                      updateInput(filter.field, {
                        op: event.target.value as ViewFilterOperator,
                      })
                    }
                  >
                    {filter.operators.map((op) => (
                      <option key={op} value={op}>
                        {op}
                      </option>
                    ))}
                  </select>
                  {input.op === "isnull" ? (
                    <select
                      id={`filter-${page.entity}-${filter.field}`}
                      aria-label={`${label} value`}
                      value={input.nullChoice}
                      onChange={(event) =>
                        updateInput(filter.field, {
                          nullChoice: event.target.value as "true" | "false",
                        })
                      }
                    >
                      <option value="true">null</option>
                      <option value="false">not null</option>
                    </select>
                  ) : (
                    <input
                      id={`filter-${page.entity}-${filter.field}`}
                      aria-label={`${label} value`}
                      value={input.value}
                      placeholder={input.op === "in" ? "a, b" : ""}
                      onChange={(event) =>
                        updateInput(filter.field, { value: event.target.value })
                      }
                    />
                  )}
                </div>
              </div>
            );
          })}
          <button type="submit">Apply Filters</button>
          <button type="button" onClick={clearFilters}>
            Clear
          </button>
        </form>
      )}

      {loading ? (
        <p>Loading records…</p>
      ) : (
        <table className="data-table">
          <thead>
            <tr>
              {visibleColumns.map((column) => (
                <th key={column.field}>
                  {column.label ?? humanize(column.field)}
                </th>
              ))}
              {rowActions.length > 0 && <th>Actions</th>}
            </tr>
          </thead>
          <tbody>
            {records.length === 0 ? (
              <tr>
                <td colSpan={columnCount}>No records</td>
              </tr>
            ) : (
              records.map((record) => {
                const context = recordContext(record);
                return (
                  <tr key={record.id}>
                    {visibleColumns.map((column) => (
                      <td key={column.field}>
                        {evaluateCondition(column.visible_when, context)
                          ? formatValue(context[column.field])
                          : "—"}
                      </td>
                    ))}
                    {rowActions.length > 0 && (
                      <td>
                        <div className="row-actions">
                          {rowActions
                            .filter((action) =>
                              evaluateCondition(action.visible_when, context),
                            )
                            .map((action, index) => {
                              const hint = permissionHint(
                                identity,
                                page.entity,
                                action.kind,
                              );
                              return (
                                <button
                                  key={`${record.id}-${action.kind}-${action.label ?? index}`}
                                  type="button"
                                  className={
                                    action.kind === "delete" ? "danger" : ""
                                  }
                                  disabled={
                                    busyId === record.id ||
                                    (hint !== null && !hint.allowed)
                                  }
                                  title={hint?.text}
                                  onClick={() => void runAction(action, record)}
                                >
                                  {action.label ??
                                    defaultActionLabel(action.kind)}
                                </button>
                              );
                            })}
                        </div>
                      </td>
                    )}
                  </tr>
                );
              })
            )}
          </tbody>
        </table>
      )}

      <div className="pagination">
        <button
          type="button"
          disabled={offset === 0}
          onClick={() => setOffset(Math.max(0, offset - PAGE_LIMIT))}
        >
          Previous
        </button>
        <span>
          {total === 0 ? "0 of 0" : `${offset + 1}-${pageEnd} of ${total}`}
        </span>
        <button
          type="button"
          disabled={offset + PAGE_LIMIT >= total}
          onClick={() => setOffset(offset + PAGE_LIMIT)}
        >
          Next
        </button>
      </div>
    </>
  );
}
