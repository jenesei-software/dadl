import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { App } from "./App";
import {
  docSlugFromHref,
  extractHeadings,
  renderMarkdown,
  rewriteRenderedLinks,
} from "./docs";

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

describe("DADL website landing", () => {
  it("renders the wordmark stage and docs link safely without canvas support", () => {
    render(<App />);

    expect(screen.getByRole("heading", { name: "DADL" })).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Docs" })).toHaveAttribute(
      "href",
      "/docs",
    );
    expect(document.querySelector(".wordmark-canvas")).toBeInTheDocument();
    expect(document.body.style.overflow).not.toBe("hidden");
  });

  it("navigates from landing to documentation without a full reload", async () => {
    const user = userEvent.setup();
    render(<App />);

    await user.click(screen.getByRole("link", { name: "Docs" }));

    expect(window.location.pathname).toBe("/docs");
    expect(
      await screen.findByRole("heading", { level: 1, name: /DADL/i }),
    ).toBeInTheDocument();
    expect(document.querySelector(".docs-topbar-title")).toHaveTextContent(
      "Documentation",
    );
  });
});

describe("DADL website documentation", () => {
  it("renders a direct deep link with sidebar active state and TOC", () => {
    setPath("/docs/runtime");
    render(<App />);

    const active = screen.getByRole("link", { name: /Runtime/i, current: "page" });
    expect(active).toHaveAttribute("href", "/docs/runtime");
    expect(
      screen.getByRole("heading", { level: 1, name: /runtime/i }),
    ).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "On this page" })).toBeInTheDocument();
    expect(
      document.querySelector(".docs-toc ul li a[href^='#']"),
    ).toBeInTheDocument();
  });

  it("rewrites relative markdown links into internal doc routes", async () => {
    const user = userEvent.setup();
    setPath("/docs/overview");
    render(<App />);

    const languageLink = await waitFor(() => {
      const link = document.querySelector<HTMLAnchorElement>(
        ".markdown-body a[href='/docs/language']",
      );
      expect(link).not.toBeNull();
      return link as HTMLAnchorElement;
    });

    await user.click(languageLink);

    expect(window.location.pathname).toBe("/docs/language");
    expect(
      screen.getByRole("link", { name: /Language/i, current: "page" }),
    ).toHaveAttribute("href", "/docs/language");
    expect(
      screen.getByRole("heading", { level: 1, name: /language/i }),
    ).toBeInTheDocument();
    expect(
      document.querySelector(".docs-sidebar a.active")?.getAttribute("href"),
    ).toBe("/docs/language");
  });

  it("marks external markdown links to open in a new tab", () => {
    const container = document.createElement("div");
    container.innerHTML = [
      '<a id="ext" href="https://example.com/docs">External</a>',
      '<a id="rel" href="../docs/runtime.md#api">Runtime</a>',
      '<a id="anchor" href="#section">Section</a>',
    ].join("");
    rewriteRenderedLinks(container, "overview");

    const external = container.querySelector("#ext");
    expect(external).toHaveAttribute("target", "_blank");
    expect(external?.getAttribute("rel")).toContain("noopener");
    expect(container.querySelector("#rel")).toHaveAttribute(
      "href",
      "/docs/runtime#api",
    );
    expect(container.querySelector("#anchor")).toHaveAttribute("href", "#section");
  });

  it("shows a clear not-found message for unknown docs and routes", () => {
    setPath("/docs/does-not-exist");
    const { unmount } = render(<App />);

    expect(
      screen.getByRole("heading", { name: "Document not found" }),
    ).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Back to documentation" })).toHaveAttribute(
      "href",
      "/docs",
    );
    unmount();

    setPath("/somewhere/else");
    render(<App />);
    expect(screen.getByRole("heading", { name: "Page not found" })).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Documentation" })).toHaveAttribute(
      "href",
      "/docs",
    );
  });

  it("follows browser history popstate navigation", async () => {
    setPath("/");
    render(<App />);

    await waitFor(() =>
      expect(screen.getByRole("heading", { name: "DADL" })).toBeInTheDocument(),
    );
    setPath("/docs/language");
    window.dispatchEvent(new PopStateEvent("popstate"));

    expect(
      await screen.findByRole("link", { name: /Language/i, current: "page" }),
    ).toBeInTheDocument();
  });

  it("navigates back to the landing page from the docs top bar", async () => {
    const user = userEvent.setup();
    setPath("/docs/language");
    render(<App />);

    await user.click(screen.getByRole("button", { name: "Landing" }));

    expect(window.location.pathname).toBe("/");
    expect(screen.getByRole("heading", { name: "DADL" })).toBeInTheDocument();
  });

  it("uses concise localized navTitle labels in the sidebar while keeping full document titles", () => {
    setPath("/docs/language");
    const { unmount } = render(<App />);

    expect(screen.getByRole("link", { name: "Overview" })).toHaveAttribute(
      "href",
      "/docs",
    );
    expect(
      screen.getByRole("link", { name: "Language reference", current: "page" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("heading", { level: 1, name: /DADL MVP language reference/ }),
    ).toBeInTheDocument();
    unmount();

    setPath("/docs/ru-RU/language");
    render(<App />);

    expect(screen.getByRole("link", { name: "Обзор" })).toHaveAttribute(
      "href",
      "/docs/ru-RU",
    );
    expect(
      screen.getByRole("link", { name: "Справочник языка", current: "page" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("heading", { level: 1, name: /Справочник по языку DADL MVP/ }),
    ).toBeInTheDocument();
  });

  it("renders Russian docs with localized chrome, grouped navigation, and language switch", async () => {
    const user = userEvent.setup();
    setPath("/docs/ru-RU/language");
    render(<App />);

    expect(
      screen.getByRole("heading", { level: 1, name: /Справочник по языку DADL MVP/ }),
    ).toBeInTheDocument();
    expect(screen.getByText("Документация")).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Руководство" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "На этой странице" })).toBeInTheDocument();
    expect(screen.getByLabelText("Поиск по документации")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Меню" })).toHaveAttribute(
      "aria-controls",
      "docs-sidebar",
    );
    expect(screen.getByRole("link", { name: "RU-RU" })).toHaveAttribute(
      "href",
      "/docs/ru-RU/language",
    );
    await user.click(screen.getByRole("link", { name: "EN-US" }));
    expect(window.location.pathname).toBe("/docs/language");
    expect(
      screen.getByRole("heading", { level: 1, name: /DADL MVP language reference/ }),
    ).toBeInTheDocument();
  });

  it("toggles the mobile docs menu drawer and closes it on Escape or navigation", async () => {
    const user = userEvent.setup();
    setPath("/docs/language");
    render(<App />);

    const toggle = screen.getByRole("button", { name: "Menu" });
    const sidebar = document.getElementById("docs-sidebar");
    expect(toggle).toHaveAttribute("aria-controls", "docs-sidebar");
    expect(toggle).toHaveAttribute("aria-expanded", "false");
    expect(sidebar).not.toHaveClass("open");

    await user.click(toggle);
    expect(toggle).toHaveAttribute("aria-expanded", "true");
    expect(sidebar).toHaveClass("open");
    expect(document.body).toHaveClass("docs-menu-open");

    await user.keyboard("{Escape}");
    expect(toggle).toHaveAttribute("aria-expanded", "false");
    expect(sidebar).not.toHaveClass("open");
    expect(document.body).not.toHaveClass("docs-menu-open");

    await user.click(toggle);
    expect(sidebar).toHaveClass("open");
    const runtimeLink = document.querySelector<HTMLAnchorElement>(
      ".docs-sidebar a[href='/docs/runtime']",
    );
    expect(runtimeLink).not.toBeNull();
    await user.click(runtimeLink as HTMLAnchorElement);
    expect(window.location.pathname).toBe("/docs/runtime");
    expect(toggle).toHaveAttribute("aria-expanded", "false");
    expect(sidebar).not.toHaveClass("open");
    expect(document.body).not.toHaveClass("docs-menu-open");
  });

  it("shows a localized not-found state for a missing Russian doc", () => {
    setPath("/docs/ru-RU/does-not-exist");
    render(<App />);

    expect(
      screen.getByRole("heading", { name: "Документ не найден" }),
    ).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "К документации" })).toHaveAttribute(
      "href",
      "/docs/ru-RU",
    );
  });
});

describe("documentation helpers", () => {
  it("derives doc slugs from relative markdown hrefs", () => {
    expect(docSlugFromHref("docs/language.md")).toBe("language");
    expect(docSlugFromHref("../README.md")).toBe("overview");
    expect(docSlugFromHref("./runtime.md#section")).toBe("runtime");
    expect(docSlugFromHref("https://example.com/x.md")).toBeNull();
    expect(docSlugFromHref("docs/language.yaml")).toBeNull();
  });

  it("extracts headings outside fenced code blocks with ids", () => {
    const source = [
      "# Title",
      "## First Section",
      "```md",
      "## not a heading",
      "```",
      "### Details `code`",
      "## First Section",
    ].join("\n");
    expect(extractHeadings(source)).toEqual([
      { id: "first-section", text: "First Section", level: 2 },
      { id: "details-code", text: "Details code", level: 3 },
      { id: "first-section-1", text: "First Section", level: 2 },
    ]);
    const { html } = renderMarkdown(source);
    expect(html).toContain('<h2 id="first-section">First Section</h2>');
    expect(html).toContain('<h3 id="details-code">Details <code>code</code></h3>');

    const setext = extractHeadings("Setext heading\n---\n\nIgnored h1\n===\n");
    expect(setext).toEqual([
      { id: "setext-heading", text: "Setext heading", level: 2 },
    ]);
  });
});
