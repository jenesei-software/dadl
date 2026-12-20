import { Fragment } from "react";
import type { ReactNode } from "react";
import { evaluateCondition } from "./conditions";
import { formatValue, humanize } from "./format";
import type {
  ViewComponentModel,
  ViewFieldModel,
  ViewSectionModel,
} from "./model";

interface SectionsRendererProps {
  sections: ViewSectionModel[];
  components: Record<string, ViewComponentModel>;
  context: Record<string, unknown>;
  renderField?: (field: ViewFieldModel) => ReactNode;
}

export function DisplayComponent({
  name,
  component,
  context,
}: {
  name: string;
  component: ViewComponentModel;
  context: Record<string, unknown>;
}) {
  const layout = component.layout ?? "stack";
  return (
    <section
      className={`view-component card layout-${layout}`}
      aria-label={`Component ${name}`}
    >
      {component.title && <h3>{component.title}</h3>}
      {component.description && (
        <p className="muted">{component.description}</p>
      )}
      <dl className="detail-grid">
        {component.fields
          .filter((field) => evaluateCondition(field.visible_when, context))
          .map((field) => (
            <Fragment key={field.field}>
              <dt>{field.label ?? humanize(field.field)}</dt>
              <dd>{formatValue(context[field.field])}</dd>
            </Fragment>
          ))}
      </dl>
    </section>
  );
}

export function SectionsRenderer({
  sections,
  components,
  context,
  renderField,
}: SectionsRendererProps) {
  return (
    <>
      {sections.map((section, index) => (
        <section
          key={`${section.title ?? "section"}:${index}`}
          className={`view-section layout-${section.layout ?? "stack"}`}
          aria-label={section.title ?? `Section ${index + 1}`}
        >
          {section.title && <h3>{section.title}</h3>}
          {section.description && (
            <p className="muted">{section.description}</p>
          )}
          {renderField && (section.fields?.length ?? 0) > 0 && (
            <div className="section-fields">
              {section.fields!
                .filter((field) => evaluateCondition(field.visible_when, context))
                .map(renderField)}
            </div>
          )}
          {!renderField && (section.fields?.length ?? 0) > 0 && (
            <dl className="detail-grid">
              {section.fields!
                .filter((field) => evaluateCondition(field.visible_when, context))
                .map((field) => (
                  <Fragment key={field.field}>
                    <dt>{field.label ?? humanize(field.field)}</dt>
                    <dd>{formatValue(context[field.field])}</dd>
                  </Fragment>
                ))}
            </dl>
          )}
          {(section.components?.length ?? 0) > 0 && (
            <div className="section-components">
              {section.components!.map((name) => {
                const component = components[name];
                return component ? (
                  <DisplayComponent
                    key={name}
                    name={name}
                    component={component}
                    context={context}
                  />
                ) : null;
              })}
            </div>
          )}
          {(section.sections?.length ?? 0) > 0 && (
            <SectionsRenderer
              sections={section.sections!}
              components={components}
              context={context}
              renderField={renderField}
            />
          )}
        </section>
      ))}
    </>
  );
}
