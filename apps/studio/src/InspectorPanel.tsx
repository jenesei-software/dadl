import type { InspectReport } from "./model";

interface InspectorPanelProps {
  inspect: InspectReport | null;
  valid: boolean;
}

export function InspectorPanel({ inspect, valid }: InspectorPanelProps) {
  return (
    <section className="panel" aria-label="Model inspector">
      <h2>Model inspector</h2>
      {!valid || !inspect ? (
        <p>No valid model.</p>
      ) : (
        <>
          <p>
            <strong>{inspect.application_id}</strong> —{" "}
            {inspect.application_name}
          </p>
          <p className="muted">
            Entities: {inspect.entity_count} · Fields: {inspect.field_count} ·
            Computed: {inspect.computed_field_count}
          </p>
          <h3>Entities</h3>
          <ul className="inspect-list">
            {inspect.entities.map((entity) => (
              <li key={entity.name}>
                <strong>{entity.name}</strong> ({entity.id})
                <ul>
                  {entity.fields.map((field) => (
                    <li key={field.name}>
                      <code>{field.name}</code>: {field.type}
                      {field.required ? " required" : ""}
                      {field.unique ? " unique" : ""}
                      {field.target ? ` → ${field.target}` : ""}
                      {field.values ? ` [${field.values.join(", ")}]` : ""}
                      {field.default ? ` default=${field.default}` : ""}
                      {field.computed ? ` computed=\`${field.computed}\`` : ""}
                    </li>
                  ))}
                </ul>
              </li>
            ))}
          </ul>
          {inspect.permissions && (
            <>
              <h3>Permissions</h3>
              <p>
                user_entity={inspect.permissions.user_entity} role_field=
                {inspect.permissions.role_field} role_name_field=
                {inspect.permissions.role_name_field}
              </p>
              <ul>
                {Object.entries(inspect.permissions.policies).map(
                  ([entity, actions]) => (
                    <li key={entity}>
                      <strong>{entity}</strong>:{" "}
                      {Object.entries(actions)
                        .map(
                          ([action, roles]) =>
                            `${action}=[${roles.join(", ")}]`,
                        )
                        .join(" ")}
                    </li>
                  ),
                )}
              </ul>
            </>
          )}
          {inspect.workflows.length > 0 && (
            <>
              <h3>Workflows</h3>
              <ul>
                {inspect.workflows.map((workflow) => (
                  <li key={workflow.entity}>
                    <strong>{workflow.entity}</strong>: field=
                    {workflow.field} initial={workflow.initial}
                    <ul>
                      {workflow.transitions.map((transition, index) => (
                        <li key={`${transition.from}-${transition.to}-${index}`}>
                          {transition.from} → {transition.to}
                          {transition.roles
                            ? ` roles=[${transition.roles.join(", ")}]`
                            : ""}
                          {Object.keys(transition.set).length > 0
                            ? ` set={${Object.entries(transition.set)
                                .map(([field, value]) => `${field}=${value}`)
                                .join(", ")}}`
                            : ""}
                        </li>
                      ))}
                    </ul>
                  </li>
                ))}
              </ul>
            </>
          )}
          {inspect.views && (
            <>
              <h3>Views</h3>
              <p>
                default={inspect.views.default} navigation=
                {inspect.views.navigation
                  .map((item) => `${item.label}->${item.view}`)
                  .join(", ")}
              </p>
              <ul>
                {inspect.views.pages.map((page) => (
                  <li key={page.id}>
                    <strong>{page.id}</strong> ({page.kind}, entity=
                    {page.entity}, title={page.title})
                  </li>
                ))}
              </ul>
            </>
          )}
        </>
      )}
    </section>
  );
}
