import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import { renderMarkdown, searchDocs } from "./docs";
import { renderMermaidDiagrams } from "./mermaid";
import {
  applyDocumentMeta,
  docMeta,
  injectMetaIntoHtml,
  landingMeta,
} from "./meta";
import {
  collectStaticRouteMetadata,
  writeStaticRoutePages,
} from "../seo-plugin";

const workspaceRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

function setPath(path: string) {
  window.history.pushState({}, "", path);
}

beforeEach(() => {
  setPath("/");
});

afterEach(() => {
  cleanup();
  setPath("/");
});

describe("website SEO and social metadata", () => {
  it("applies route metadata to document head and injects it into static HTML", () => {
    applyDocumentMeta(docMeta({ slug: "runtime", title: "Runtime" }), {
      origin: "https://example.test",
    });
    expect(document.title).toBe("Runtime — DADL");
    expect(
      document.head.querySelector('meta[name="description"]')?.getAttribute("content"),
    ).toContain("Documentation for Runtime");
    expect(
      document.head.querySelector('meta[property="og:type"]')?.getAttribute("content"),
    ).toBe("article");
    expect(
      document.head.querySelector('link[rel="canonical"]')?.getAttribute("href"),
    ).toBe("https://example.test/docs/runtime");

    const html = injectMetaIntoHtml(
      "<html><head><title>DADL</title></head><body></body></html>",
      landingMeta(),
      "https://example.test",
    );
    expect(html).toContain(
      "<title>DADL — Declarative Application Definition Language</title>",
    );
    expect(html).toContain('property="og:url" content="https://example.test/"');
    expect(html).toContain('name="twitter:card" content="summary"');
  });

  it("emits baked static metadata HTML for docs routes", () => {
    const routes = collectStaticRouteMetadata(workspaceRoot);
    expect(routes[0].path).toBe("/docs");
    expect(routes.some((route) => route.path === "/docs/runtime")).toBe(true);
    expect(routes.some((route) => route.path === "/docs/ru-RU")).toBe(true);
    expect(routes.some((route) => route.path === "/docs/ru-RU/language")).toBe(true);
    const dir = mkdtempSync(join(tmpdir(), "dadl-website-seo-"));
    try {
      writeFileSync(
        join(dir, "index.html"),
        readFileSync(join(workspaceRoot, "apps/website/index.html"), "utf8"),
      );
      const written = writeStaticRoutePages(dir, routes, "https://example.test");
      expect(written.length).toBe(routes.length);
      const docsIndex = readFileSync(join(dir, "docs/index.html"), "utf8");
      expect(docsIndex).toContain("<title>Documentation — DADL</title>");
      expect(docsIndex).toContain(
        'property="og:url" content="https://example.test/docs"',
      );
      const runtime = readFileSync(join(dir, "docs/runtime/index.html"), "utf8");
      expect(runtime).toContain("<title>DADL Runtime API — DADL</title>");
      expect(runtime).toContain(
        'property="og:type" content="article"',
      );
      expect(runtime).toContain(
        'link rel="canonical" href="https://example.test/docs/runtime"',
      );
      const ruIndex = readFileSync(join(dir, "docs/ru-RU/index.html"), "utf8");
      expect(ruIndex).toContain("<title>Документация — DADL</title>");
      expect(ruIndex).toContain(
        'property="og:url" content="https://example.test/docs/ru-RU"',
      );
      const ruLanguage = readFileSync(
        join(dir, "docs/ru-RU/language/index.html"),
        "utf8",
      );
      expect(ruLanguage).toContain(
        "<title>Справочник по языку DADL MVP — DADL</title>",
      );
      expect(ruLanguage).toContain(
        'link rel="canonical" href="https://example.test/docs/ru-RU/language"',
      );
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it("updates document metadata when the SPA navigates routes", async () => {
    setPath("/docs/runtime");
    render(<App />);
    await waitFor(() =>
      expect(document.title).toBe("DADL Runtime API — DADL"),
    );
    expect(
      document.head.querySelector('meta[property="og:title"]')?.getAttribute("content"),
    ).toBe("DADL Runtime API — DADL");
    expect(
      document.head.querySelector('link[rel="canonical"]')?.getAttribute("href"),
    ).toContain("/docs/runtime");
  });

  it("updates document metadata for Russian docs routes", async () => {
    setPath("/docs/ru-RU/language");
    render(<App />);
    await waitFor(() =>
      expect(document.title).toBe("Справочник по языку DADL MVP — DADL"),
    );
    expect(
      document.head.querySelector('link[rel="canonical"]')?.getAttribute("href"),
    ).toContain("/docs/ru-RU/language");
  });
});

describe("documentation search", () => {
  it("ranks and excerpts matching docs and returns nothing for unknown queries", () => {
    const results = searchDocs("shared rate limit");
    expect(results.length).toBeGreaterThan(0);
    expect(results[0].slug).toBe("runtime");
    expect(results[0].excerpt.toLowerCase()).toContain("rate");
    expect(searchDocs("zzzz-no-such-term")).toEqual([]);
    expect(searchDocs("   ")).toEqual([]);
  });

  it("searches and navigates from the docs sidebar", async () => {
    const user = userEvent.setup();
    setPath("/docs/language");
    render(<App />);

    const input = screen.getByLabelText("Search documentation");
    await user.type(input, "shared rate limit");
    const result = await waitFor(() => {
      const link = document.querySelector<HTMLAnchorElement>(
        ".docs-search-results a",
      );
      expect(link).not.toBeNull();
      return link as HTMLAnchorElement;
    });
    expect(result.getAttribute("href")).toContain("/docs/runtime");
    await user.click(result);
    expect(window.location.pathname).toMatch(/^\/docs\/runtime\/?$/);
    expect(
      screen.getByRole("link", { name: /Runtime/i, current: "page" }),
    ).toBeInTheDocument();

    await user.type(screen.getByLabelText("Search documentation"), "zzzz-missing");
    expect(
      screen.getByText(/No matching documents for/),
    ).toBeInTheDocument();
  });

  it("scopes search to the active locale and navigates to localized docs", async () => {
    const user = userEvent.setup();
    const results = searchDocs("языку", "ru-RU");
    expect(results.length).toBeGreaterThan(0);
    expect(results.every((result) => result.locale === "ru-RU")).toBe(true);
    expect(results[0].slug).toBe("language");
    expect(searchDocs("языку", "en-US")).toEqual([]);

    setPath("/docs/ru-RU/language");
    render(<App />);
    const input = screen.getByLabelText("Поиск по документации");
    await user.type(input, "языку");
    const result = await waitFor(() => {
      const link = document.querySelector<HTMLAnchorElement>(
        ".docs-search-results a",
      );
      expect(link).not.toBeNull();
      return link as HTMLAnchorElement;
    });
    expect(result.getAttribute("href")).toMatch(/^\/docs\/ru-RU\/language/);

    await user.clear(input);
    await user.type(input, "zzzz-missing");
    expect(
      screen.getByText(/Ничего не найдено по запросу/),
    ).toBeInTheDocument();
  });
});

describe("Mermaid diagram rendering", () => {
  it("renders mermaid fences as diagram containers without changing other code blocks", () => {
    const source = [
      "## Diagram",
      "",
      "```mermaid",
      "flowchart TD",
      "  A --> B",
      "```",
      "",
      "```json",
      "{\"ok\": true}",
      "```",
    ].join("\n");
    const rendered = renderMarkdown(source);
    expect(rendered.html).toContain(
      '<div class="mermaid" data-mermaid-block="true">flowchart TD',
    );
    expect(rendered.html).toContain('<code class="language-json">');
    expect(rendered.headings).toEqual([
      { id: "diagram", text: "Diagram", level: 2 },
    ]);
  });

  it("renders callouts, strips front matter, and keeps localized mermaid blocks", () => {
    const rendered = renderMarkdown(
      [
        "---",
        "title: Front Matter Title",
        "description: Front matter description",
        "---",
        "# Body Title",
        "",
        "> **Note:** Read carefully.",
        "",
        "> **Осторожно:** Опасно.",
        "",
        "```mermaid",
        "flowchart TD",
        "  A --> B",
        "```",
      ].join("\n"),
    );
    expect(rendered.html).not.toContain("Front Matter Title");
    expect(rendered.html).toContain("<h1>Body Title</h1>");
    expect(rendered.html).toContain('<blockquote class="callout-note">');
    expect(rendered.html).toContain('<blockquote class="callout-danger">');
    expect(rendered.html).toContain(
      '<div class="mermaid" data-mermaid-block="true">flowchart TD',
    );
    expect(rendered.headings).toEqual([]);
  });

  it("uses the injected loader and preserves fallback source on failure", async () => {
    const container = document.createElement("div");
    container.innerHTML =
      '<div class="mermaid" data-mermaid-block="true">flowchart TD\nA --> B</div>';
    let initialized = false;
    let ranNodes = 0;
    const count = await renderMermaidDiagrams(container, async () => ({
      initialize() {
        initialized = true;
      },
      async run({ nodes }) {
        ranNodes = nodes.length;
        (nodes[0] as HTMLElement).innerHTML = "<svg role=\"graphics-document\"></svg>";
      },
    }));
    expect(count).toBe(1);
    expect(initialized).toBe(true);
    expect(ranNodes).toBe(1);
    expect(container.querySelector(".mermaid")?.getAttribute("data-mermaid-state")).toBe(
      "rendered",
    );
    expect(container.querySelector("svg")).not.toBeNull();

    const broken = document.createElement("div");
    broken.innerHTML =
      '<div class="mermaid" data-mermaid-block="true">flowchart TD\nA --> B</div>';
    expect(
      await renderMermaidDiagrams(broken, async () => {
        throw new Error("mermaid unavailable");
      }),
    ).toBe(0);
    const node = broken.querySelector<HTMLElement>(".mermaid")!;
    expect(node.dataset.mermaidState).toBe("error");
    expect(node.textContent).toContain("flowchart TD");
  });
});
