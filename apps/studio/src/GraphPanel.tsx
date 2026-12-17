import type { GraphReport } from "./model";

interface GraphPanelProps {
  graph: GraphReport | null;
  error: string | null;
  loading: boolean;
  valid: boolean;
}

const NODE_WIDTH = 120;
const NODE_GAP = 170;
const SVG_HEIGHT = 96;

export function GraphPanel({
  graph,
  error,
  loading,
  valid,
}: GraphPanelProps) {
  return (
    <section className="panel" aria-label="Dependency graph">
      <h2>Dependency graph</h2>
      {!valid && <p>No graph for an invalid model.</p>}
      {valid && loading && <p>Loading graph…</p>}
      {valid && !loading && error && (
        <div className="error-banner" role="alert">
          {error}
        </div>
      )}
      {valid && !loading && !error && graph && graph.entities.length === 0 && (
        <p>No computed fields.</p>
      )}
      {valid && !loading && !error && graph?.entities.map((entity) => {
        const order = entity.evaluation_order;
        const indexByField = new Map(
          order.map((field, index) => [field, index]),
        );
        const width = Math.max(320, order.length * NODE_GAP + 40);
        const xFor = (field: string) => 20 + (indexByField.get(field) ?? 0) * NODE_GAP;
        const edges: Array<{ source: string; target: string }> = [];
        for (const node of entity.nodes) {
          for (const dependency of node.dependencies) {
            edges.push({ source: dependency, target: node.field });
          }
        }
        return (
          <div
            key={entity.entity}
            className="graph-entity"
            data-testid={`graph-${entity.entity}`}
          >
            <h3>Entity {entity.entity}</h3>
            <p className="muted">
              Evaluation order: {order.length > 0 ? order.join(" → ") : "none"}
            </p>
            <svg
              role="img"
              aria-label={`Dependency graph for ${entity.entity}`}
              width={width}
              height={SVG_HEIGHT}
              className="graph-svg"
            >
              {edges.map((edge, index) => {
                const sourceX = xFor(edge.source) + NODE_WIDTH / 2;
                const targetX = xFor(edge.target) + NODE_WIDTH / 2;
                const y = 48;
                return (
                  <line
                    key={`${edge.source}-${edge.target}-${index}`}
                    x1={sourceX}
                    y1={y}
                    x2={targetX}
                    y2={y}
                    stroke="#4a7fc1"
                    strokeWidth="2"
                  />
                );
              })}
              {order.map((field) => {
                const x = xFor(field);
                return (
                  <g key={field}>
                    <rect
                      x={x}
                      y={26}
                      width={NODE_WIDTH}
                      height={44}
                      rx={6}
                      fill="#eef6ff"
                      stroke="#4a7fc1"
                    />
                    <text
                      x={x + NODE_WIDTH / 2}
                      y={52}
                      textAnchor="middle"
                      fontSize="12"
                      fill="#1c2b3a"
                    >
                      {field}
                    </text>
                  </g>
                );
              })}
            </svg>
            <ul className="inspect-list">
              {entity.nodes.map((node) => (
                <li key={node.field}>
                  <code>
                    {node.field} = {node.expression}
                  </code>
                  ; dependencies:{" "}
                  {node.dependencies.length > 0
                    ? node.dependencies.join(", ")
                    : "none"}
                  ; external inputs:{" "}
                  {node.external_inputs.length > 0
                    ? node.external_inputs.join(", ")
                    : "none"}
                </li>
              ))}
            </ul>
          </div>
        );
      })}
    </section>
  );
}
