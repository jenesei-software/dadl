export interface MermaidLike {
  initialize: (config: Record<string, unknown>) => void;
  run: (options: { nodes: HTMLElement[] }) => Promise<unknown>;
}

export type MermaidLoader = () => Promise<MermaidLike>;

async function loadMermaid(): Promise<MermaidLike> {
  const module = await import("mermaid");
  return module.default as unknown as MermaidLike;
}

export async function renderMermaidDiagrams(
  container: ParentNode,
  loader: MermaidLoader = loadMermaid,
): Promise<number> {
  const nodes = [...container.querySelectorAll<HTMLElement>(".mermaid")];
  if (nodes.length === 0) return 0;
  try {
    const mermaid = await loader();
    mermaid.initialize({
      startOnLoad: false,
      securityLevel: "strict",
      theme: "dark",
    });
    await mermaid.run({ nodes });
    for (const node of nodes) {
      node.dataset.mermaidState = "rendered";
    }
    return nodes.length;
  } catch {
    for (const node of nodes) {
      node.dataset.mermaidState = "error";
    }
    return 0;
  }
}
