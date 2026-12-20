import { useEffect, useState } from "react";
import type { FormEvent } from "react";
import type { DadlApi } from "./api";
import { evaluateCondition, recordContext } from "./conditions";
import { formatError, humanize } from "./format";
import { SectionsRenderer } from "./LayoutSections";
import { permissionHint } from "./permissions";
import type {
  ApplicationModel,
  FieldModel,
  FormPageModel,
  IdentityResponseJson,
  RecordJson,
  ViewComponentModel,
  ViewFieldModel,
  ViewRoute,
  ViewSectionModel,
} from "./model";

interface FormPageProps {
  api: DadlApi;
  model: ApplicationModel;
  page: FormPageModel;
  recordId?: string;
  mode: "create" | "edit";
  actor: string;
  defaultView: string;
  successView?: string;
  identity?: IdentityResponseJson | null;
  components: Record<string, ViewComponentModel>;
  onNavigate: (route: ViewRoute) => void;
}

function collectSectionFields(sections: ViewSectionModel[]): ViewFieldModel[] {
  const fields: ViewFieldModel[] = [];
  for (const section of sections) {
    fields.push(...(section.fields ?? []));
    fields.push(...collectSectionFields(section.sections ?? []));
  }
  return fields;
}

interface FieldInputProps {
  api: DadlApi;
  fieldModel: FieldModel;
  id?: string;
  label: string;
  value: unknown;
  actor: string;
  onChange: (value: unknown) => void;
}

function optionLabel(record: RecordJson): string {
  for (const key of ["name", "title", "email"]) {
    const value = record.fields[key];
    if (typeof value === "string" && value.length > 0) {
      return value;
    }
  }
  return record.id;
}

function ReferenceInput({
  api,
  fieldModel,
  id,
  label,
  value,
  actor,
  onChange,
}: FieldInputProps) {
  const target = fieldModel.target;
  const [options, setOptions] = useState<RecordJson[] | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    if (!target) {
      setFailed(true);
      return;
    }
    let cancelled = false;
    api
      .list(target, 100, 0)
      .then((page) => {
        if (!cancelled) setOptions(page.items);
      })
      .catch(() => {
        if (!cancelled) setFailed(true);
      });
    return () => {
      cancelled = true;
    };
  }, [api, target, actor]);

  const stringValue =
    value === null || value === undefined ? "" : String(value);

  if (failed || !target) {
    return (
      <input
        id={id}
        aria-label={label}
        type="text"
        value={stringValue}
        placeholder="UUID"
        onChange={(event) =>
          onChange(event.target.value === "" ? null : event.target.value)
        }
      />
    );
  }
  if (options === null) {
    return (
      <select id={id} aria-label={label} disabled value={stringValue}>
        <option value={stringValue}>
          {stringValue || "Loading options…"}
        </option>
      </select>
    );
  }
  return (
    <select
      id={id}
      aria-label={label}
      value={stringValue}
      onChange={(event) =>
        onChange(event.target.value === "" ? null : event.target.value)
      }
    >
      <option value="">—</option>
      {options.map((option) => (
        <option key={option.id} value={option.id}>
          {optionLabel(option)}
        </option>
      ))}
    </select>
  );
}

function FieldInput(props: FieldInputProps) {
  const { fieldModel, id, label, value, onChange } = props;
  const textValue =
    value === null || value === undefined ? "" : String(value);
  switch (fieldModel.type) {
    case "string":
    case "email":
      return (
        <input
          id={id}
          aria-label={label}
          type={fieldModel.type === "email" ? "email" : "text"}
          value={textValue}
          onChange={(event) =>
            onChange(event.target.value === "" ? null : event.target.value)
          }
        />
      );
    case "text":
      return (
        <textarea
          id={id}
          aria-label={label}
          rows={3}
          value={textValue}
          onChange={(event) =>
            onChange(event.target.value === "" ? null : event.target.value)
          }
        />
      );
    case "date":
      return (
        <input
          id={id}
          aria-label={label}
          type="date"
          value={textValue}
          onChange={(event) =>
            onChange(event.target.value === "" ? null : event.target.value)
          }
        />
      );
    case "datetime":
      return (
        <input
          id={id}
          aria-label={label}
          type="text"
          placeholder="2026-12-17T12:00:00Z"
          value={textValue}
          onChange={(event) =>
            onChange(event.target.value === "" ? null : event.target.value)
          }
        />
      );
    case "integer":
      return (
        <input
          id={id}
          aria-label={label}
          type="number"
          value={textValue}
          onChange={(event) => {
            const raw = event.target.value;
            if (raw === "") {
              onChange(null);
            } else {
              const parsed = Number(raw);
              onChange(Number.isFinite(parsed) ? parsed : raw);
            }
          }}
        />
      );
    case "decimal":
      return (
        <input
          id={id}
          aria-label={label}
          type="text"
          inputMode="decimal"
          value={textValue}
          onChange={(event) =>
            onChange(event.target.value === "" ? null : event.target.value)
          }
        />
      );
    case "boolean":
      return (
        <input
          id={id}
          aria-label={label}
          type="checkbox"
          checked={Boolean(value)}
          onChange={(event) => onChange(event.target.checked)}
        />
      );
    case "enum":
      return (
        <select
          id={id}
          aria-label={label}
          value={textValue}
          onChange={(event) =>
            onChange(event.target.value === "" ? null : event.target.value)
          }
        >
          <option value="">—</option>
          {(fieldModel.values ?? []).map((option) => (
            <option key={option} value={option}>
              {option}
            </option>
          ))}
        </select>
      );
    case "reference":
      return <ReferenceInput {...props} />;
  }
}

export function FormPage({
  api,
  model,
  page,
  recordId,
  mode,
  actor,
  defaultView,
  successView,
  identity,
  components,
  onNavigate,
}: FormPageProps) {
  const [record, setRecord] = useState<RecordJson | null>(null);
  const [draft, setDraft] = useState<Record<string, unknown>>({});
  const [loading, setLoading] = useState(mode === "edit");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const sectionFields = collectSectionFields(page.sections ?? []);
  const allFields: ViewFieldModel[] = [];
  const seenFields = new Set<string>();
  for (const viewField of [...page.fields, ...sectionFields]) {
    if (!seenFields.has(viewField.field)) {
      seenFields.add(viewField.field);
      allFields.push(viewField);
    }
  }

  useEffect(() => {
    if (mode !== "edit" || !recordId) {
      setLoading(false);
      return;
    }
    let cancelled = false;
    setLoading(true);
    setError(null);
    api
      .get(page.entity, recordId)
      .then((result) => {
        if (cancelled) return;
        setRecord(result);
        const initial: Record<string, unknown> = {};
        for (const viewField of allFields) {
          const fieldModel = model.entities[page.entity]?.fields[viewField.field];
          if (fieldModel?.computed) continue;
          initial[viewField.field] = result.fields[viewField.field] ?? null;
        }
        setDraft(initial);
      })
      .catch((requestError: unknown) => {
        if (!cancelled) setError(formatError(requestError));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [api, page.entity, page.fields, page.sections, model.entities, mode, recordId, actor]);

  const context = recordContext(record, draft);
  const visibleFields = allFields.filter((viewField) =>
    evaluateCondition(viewField.visible_when, context),
  );
  const cancelView = page.cancel_view ?? defaultView;
  const submitLabel = page.submit_label ?? "Save";
  const submitHint = permissionHint(
    identity,
    page.entity,
    mode === "edit" ? "edit" : "create",
  );

  const setFieldValue = (field: string, value: unknown) => {
    setDraft((previous) => ({ ...previous, [field]: value }));
  };

  const renderField = (viewField: ViewFieldModel) => {
    const fieldModel = model.entities[page.entity]?.fields[viewField.field];
    if (!fieldModel) return null;
    if (!evaluateCondition(viewField.visible_when, context)) return null;
    const label = viewField.label ?? humanize(viewField.field);
    const inputId = `field-${page.entity}-${viewField.field}`;
    return (
      <div className="form-field" key={viewField.field}>
        <label htmlFor={inputId}>{label}</label>
        <FieldInput
          api={api}
          fieldModel={fieldModel}
          id={inputId}
          label={label}
          value={draft[viewField.field]}
          actor={actor}
          onChange={(value) => setFieldValue(viewField.field, value)}
        />
      </div>
    );
  };

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    setError(null);
    const payload: Record<string, unknown> = {};
    for (const viewField of visibleFields) {
      const fieldModel = model.entities[page.entity]?.fields[viewField.field];
      if (!fieldModel || fieldModel.computed) continue;
      const value = draft[viewField.field];
      if (value === undefined) {
        payload[viewField.field] =
          fieldModel.type === "boolean" ? false : null;
      } else {
        payload[viewField.field] = value;
      }
    }
    setSaving(true);
    try {
      const saved =
        mode === "edit" && record
          ? await api.update(page.entity, record.id, record.version, payload)
          : await api.create(page.entity, payload);
      onNavigate(
        successView
          ? { pageId: successView, recordId: saved.id }
          : { pageId: cancelView },
      );
    } catch (requestError: unknown) {
      setError(formatError(requestError));
    } finally {
      setSaving(false);
    }
  };

  return (
    <>
      <div className="page-header">
        <h2>{page.title}</h2>
      </div>

      {submitHint && !submitHint.allowed && (
        <div className="permission-hints" aria-label="Permission hints">
          <span>{submitHint.text}</span>
        </div>
      )}

      {error && (
        <div className="error-banner" role="alert">
          {error}
        </div>
      )}

      {loading ? (
        <p>Loading record…</p>
      ) : (
        <form className="form-card" onSubmit={(event) => void handleSubmit(event)}>
          {page.fields.map(renderField)}
          {(page.sections?.length ?? 0) > 0 && (
            <div className="form-layout">
              <SectionsRenderer
                sections={page.sections ?? []}
                components={components}
                context={context}
                renderField={renderField}
              />
            </div>
          )}
          <div className="toolbar">
            <button
              type="submit"
              disabled={
                saving || (submitHint !== null && !submitHint.allowed)
              }
              title={submitHint?.text}
            >
              {saving ? "Saving…" : submitLabel}
            </button>
            <button
              type="button"
              onClick={() => onNavigate({ pageId: cancelView })}
            >
              Cancel
            </button>
          </div>
        </form>
      )}
    </>
  );
}
