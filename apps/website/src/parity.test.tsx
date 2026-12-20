import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { cleanup, render } from "@testing-library/react";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { App } from "./App";
import {
  docLocales,
  docRoutePath,
  docUi,
  extractHeadings,
  getDoc,
  getDocLocale,
  getLocaleDocs,
  renderMarkdown,
  resolveDocNav,
  rewriteRenderedLinks,
} from "./docs";

const workspaceRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
let staticDir = "";

function readText(relativePath: string): string {
  return readFileSync(join(workspaceRoot, relativePath), "utf8");
}

function readStaticText(relativePath: string): string {
  return readFileSync(join(staticDir, relativePath), "utf8");
}

function loadStaticHtml(relativePath: string): Document {
  return new DOMParser().parseFromString(
    readStaticText(relativePath),
    "text/html",
  );
}

function setPath(path: string) {
  window.history.pushState({}, "", path);
}

beforeAll(() => {
  staticDir = mkdtempSync(join(tmpdir(), "dadl-website-parity-"));
  execFileSync(
    "cargo",
    [
      "run",
      "-q",
      "-p",
      "dadl-cli",
      "--",
      "build",
      "examples/website/dadl.yaml",
      "--out",
      staticDir,
    ],
    { cwd: workspaceRoot, stdio: "pipe" },
  );
}, 180_000);

afterAll(() => {
  if (staticDir) {
    rmSync(staticDir, { recursive: true, force: true });
  }
});

afterEach(() => {
  cleanup();
  setPath("/");
});

function normalizeDocsHref(href: string): string {
  const [base, ...hashParts] = href.split("#");
  const hash = hashParts.length > 0 ? `#${hashParts.join("#")}` : "";
  let normalized = base;
  if (normalized === "/docs/overview") {
    normalized = "/docs/";
  }
  if (normalized.startsWith("/docs/")) {
    normalized = normalized.replace(/\/+$/, "");
  }
  return `${normalized}${hash}`;
}

function anchorRecords(root: ParentNode) {
  return [...root.querySelectorAll("a")].map((anchor) => ({
    href: normalizeDocsHref(anchor.getAttribute("href") ?? ""),
    target: anchor.getAttribute("target"),
    rel: anchor.getAttribute("rel"),
  }));
}

function staticDocsPath(locale: string, slug: string): string {
  const prefix = locale === "en-US" ? "docs" : `docs/${locale}`;
  return slug === "overview"
    ? `${prefix}/index.html`
    : `${prefix}/${slug}/index.html`;
}

describe("declarative website docs parity", () => {
  it(
    "matches docs metadata, sidebar, headings, TOC, and links for every locale and page",
    () => {
    for (const locale of docLocales) {
      const localeEntries = getLocaleDocs(locale.code);
      const navGroups = resolveDocNav(locale.code);
      const navEntries = navGroups.flatMap((group) => group.entries);
      const expectedSidebar = navEntries.map((entry) => entry.navTitle);
      const expectedSidebarHrefs = navEntries.map((entry) =>
        normalizeDocsHref(docRoutePath(locale.code, entry.slug)),
      );
      const ui = docUi(locale.code);

      for (const entry of localeEntries) {
        const dom = loadStaticHtml(staticDocsPath(locale.code, entry.slug));

        expect(dom.documentElement.getAttribute("lang")).toBe(locale.lang);
        expect(dom.querySelector("title")?.textContent).toContain(entry.title);
        expect(dom.querySelector(".docs-topbar-title")?.textContent).toBe(
          locale.title,
        );
        expect(dom.querySelector(".docs-brand")?.textContent).toBe("DADL");
        expect(
          dom.querySelector('meta[name="description"]')?.getAttribute("content"),
        ).toBeTruthy();
        expect(
          dom.querySelector('meta[property="og:title"]')?.getAttribute("content"),
        ).toContain(entry.title);

        const groupHeadings = [...dom.querySelectorAll(".docs-nav-group h2")].map(
          (heading) => heading.textContent?.trim(),
        );
        expect(groupHeadings).toEqual(navGroups.map((group) => group.title));

        const sidebar = [...dom.querySelectorAll(".docs-sidebar a")];
        expect(sidebar.map((anchor) => anchor.textContent?.trim())).toEqual(
          expectedSidebar,
        );
        expect(
          sidebar.map((anchor) => normalizeDocsHref(anchor.getAttribute("href") ?? "")),
        ).toEqual(expectedSidebarHrefs);
        const active = dom.querySelector(".docs-sidebar a.active");
        expect(active?.textContent?.trim()).toBe(entry.navTitle);
        expect(active?.getAttribute("aria-current")).toBe("page");

        const menuToggle = dom.querySelector(".docs-menu-toggle");
        expect(menuToggle?.textContent?.trim()).toBe(ui.menu);
        expect(menuToggle?.getAttribute("aria-controls")).toBe("docs-sidebar");
        expect(menuToggle?.getAttribute("aria-expanded")).toBe("false");
        expect(dom.querySelector("#docs-sidebar.docs-sidebar")).not.toBeNull();

        const searchLabel = dom.querySelector(".docs-search label")?.textContent?.trim();
        expect(searchLabel).toBe(ui.searchLabel);
        expect(
          dom.querySelector("#docs-search-input")?.getAttribute("placeholder"),
        ).toBe(ui.searchPlaceholder);
        expect(dom.querySelector(".docs-search-results")).not.toBeNull();

        const localeLinks = [...dom.querySelectorAll(".docs-locale")];
        expect(
          localeLinks.map((anchor) => ({
            text: anchor.textContent?.trim(),
            href: normalizeDocsHref(anchor.getAttribute("href") ?? ""),
            lang: anchor.getAttribute("lang"),
            title: anchor.getAttribute("title"),
            active: anchor.classList.contains("active"),
          })),
        ).toEqual(
          docLocales.map((target) => ({
            text: target.code.toUpperCase(),
            href: normalizeDocsHref(
              docRoutePath(
                target.code,
                getDoc(entry.slug, target.code) ? entry.slug : "overview",
              ),
            ),
            lang: target.lang,
            title: target.label,
            active: target.code === locale.code,
          })),
        );

        const expectedHeadings = extractHeadings(entry.source);
        const toc = [...dom.querySelectorAll(".docs-toc ul li")].map((item) => ({
          level3: item.classList.contains("toc-level-3"),
          href: item.querySelector("a")?.getAttribute("href"),
          text: item.querySelector("a")?.textContent?.trim(),
        }));
        expect(toc).toEqual(
          expectedHeadings.map((heading) => ({
            level3: heading.level === 3,
            href: `#${heading.id}`,
            text: heading.text,
          })),
        );

        const headings = [
          ...dom.querySelectorAll(".markdown-body h2[id], .markdown-body h3[id]"),
        ].map((heading) => ({
          tag: heading.tagName.toLowerCase(),
          id: heading.id,
          text: heading.textContent?.replace(/\s+/g, " ").trim(),
        }));
        expect(headings).toEqual(
          expectedHeadings.map((heading) => ({
            tag: `h${heading.level}`,
            id: heading.id,
            text: heading.text,
          })),
        );

        const reactContainer = document.createElement("div");
        reactContainer.innerHTML = renderMarkdown(entry.source).html;
        rewriteRenderedLinks(reactContainer, entry.slug, locale.code);

        expect(anchorRecords(dom.querySelector(".markdown-body")!)).toEqual(
          anchorRecords(reactContainer),
        );
      }
      expect(getDocLocale(locale.code).title).toBe(locale.title);
    }

    const script = readStaticText("docs/docs.js");
    expect(script).toContain('"en-US"');
    expect(script).toContain('"ru-RU"');
    },
    30_000,
  );
});

describe("bilingual docs content parity", () => {
  it("mirrors every English docs slug in Russian and records the X-01 follow-up backlog", () => {
    const enSlugs = getLocaleDocs("en-US")
      .map((entry) => entry.slug)
      .sort();
    const ruSlugs = getLocaleDocs("ru-RU")
      .map((entry) => entry.slug)
      .sort();
    expect(ruSlugs).toEqual(enSlugs);
    for (const locale of docLocales) {
      for (const entry of getLocaleDocs(locale.code)) {
        expect(entry.title.trim().length).toBeGreaterThan(0);
        expect(entry.source.trimStart().startsWith("# ")).toBe(true);
      }
    }
    const roadmapEn = getDoc("roadmap", "en-US")?.source ?? "";
    const roadmapRu = getDoc("roadmap", "ru-RU")?.source ?? "";
    for (const token of [
      "X-06",
      "X-07",
      "X-08",
      "cross-file",
      "JSON-RPC LSP",
      "stepping debugger",
    ]) {
      expect(roadmapEn).toContain(token);
    }
    for (const token of ["X-06", "X-07", "X-08", "LSP"]) {
      expect(roadmapRu).toContain(token);
    }
  });
});

function cssVariable(css: string, name: string): string | undefined {
  const match = new RegExp(`${name}\\s*:\\s*([^;]+);`).exec(css);
  return match?.[1].trim();
}

function cssDeclaration(
  css: string,
  selector: string,
  property: string,
): string | undefined {
  const escapedSelector = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const blockPattern = new RegExp(
    `(?:^|\\})\\s*${escapedSelector}\\s*\\{([^}]*)\\}`,
    "g",
  );
  let block: string | undefined;
  for (const match of css.matchAll(blockPattern)) {
    block = match[1];
  }
  if (!block) {
    return undefined;
  }
  const propertyPattern = new RegExp(
    `(?:^|;)\\s*${property.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}\\s*:\\s*([^;]+);`,
    "g",
  );
  let value: string | undefined;
  for (const match of block.matchAll(propertyPattern)) {
    value = match[1].trim();
  }
  return value;
}

function expectDeclarations(
  prototypeCss: string,
  generatedCss: string,
  expected: Record<string, string[]>,
) {
  for (const [selector, properties] of Object.entries(expected)) {
    for (const property of properties) {
      const normalize = (value: string | undefined) =>
        value?.replace(/var\((--[a-z-]+),\s*[^)]+\)/g, "var($1)");
      const prototypeValue = normalize(
        cssDeclaration(prototypeCss, selector, property),
      );
      const generatedValue = normalize(
        cssDeclaration(generatedCss, selector, property),
      );
      expect(
        generatedValue,
        `${selector} { ${property} } missing in generated CSS`,
      ).toBe(prototypeValue);
    }
  }
}

describe("declarative website landing and style parity", () => {
  it("renders matching landing semantic DOM, head tags, and not-found page", () => {
    setPath("/");
    render(<App />);
    const reactStage = document.querySelector("main#stage.stage");
    expect(reactStage).not.toBeNull();

    const landing = loadStaticHtml("index.html");
    const staticStage = landing.querySelector("main#stage.stage");
    expect(staticStage).not.toBeNull();

    for (const stage of [reactStage, staticStage]) {
      const canvas = stage!.querySelector(".wordmark-canvas");
      expect(canvas?.getAttribute("aria-hidden")).toBe("true");
      const wordmark = stage!.querySelector("h1.wordmark");
      expect(wordmark?.textContent?.trim()).toBe("DADL");
      const docsLink = stage!.querySelector("a.landing-docs-link");
      expect(docsLink?.getAttribute("href")).toBe("/docs");
      expect(docsLink?.textContent?.trim()).toBe("Docs");
    }

    const head = landing.querySelector("head")!;
    expect(
      head.querySelector(
        'link[rel="stylesheet"][href="/site.css"]',
      ),
    ).not.toBeNull();
    expect(
      head.querySelector('link[href*="Bricolage+Grotesque:opsz,wght@12..96,800"]'),
    ).not.toBeNull();
    expect(
      head.querySelector('link[href="/assets/particle-wordmark.css"]'),
    ).not.toBeNull();
    expect(
      head.querySelector('script[src="/assets/particle-wordmark.js"][defer]'),
    ).not.toBeNull();
    expect(
      head.querySelector('script[src="/assets/site.js"][defer]'),
    ).not.toBeNull();

    const notFound = loadStaticHtml("404.html");
    expect(notFound.querySelector("main.not-found-page")).not.toBeNull();
    expect(notFound.querySelector("#not-found-title")?.textContent).toBe(
      "Page not found",
    );
    expect(notFound.querySelector("#not-found-message")).not.toBeNull();
    const actions = [...notFound.querySelectorAll(".not-found-actions a")].map(
      (anchor) => ({
        href: anchor.getAttribute("href"),
        text: anchor.textContent?.trim(),
      }),
    );
    expect(actions).toEqual([
      { href: "/docs", text: "Documentation" },
      { href: "/", text: "Landing" },
    ]);
  });

  it("matches prototype CSS tokens and key landing/docs declarations", () => {
    // The prototype splits landing/wordmark/docs styles across apps/website and the
    // wordmark plugin; the generated site splits them across site/docs/wordmark CSS.
    const prototypeCss = readText("apps/website/src/styles.css");
    const generatedSiteCss = readStaticText("site.css");
    const generatedWordmarkCss = readStaticText(
      "assets/particle-wordmark.css",
    );
    const generatedDocsCss = readStaticText("docs/docs.css");

    for (const token of [
      "--bg",
      "--ink",
      "--display",
      "--accent",
      "--muted",
      "--panel-border",
    ]) {
      expect(cssVariable(generatedSiteCss, token)).toBe(
        cssVariable(prototypeCss, token),
      );
    }

    expectDeclarations(prototypeCss, generatedSiteCss, {
      ".stage": [
        "display",
        "align-items",
        "justify-content",
        "width",
        "height",
        "padding",
        "background",
        "overflow",
      ],
      ".landing-docs-link": [
        "position",
        "top",
        "right",
        "z-index",
        "color",
        "text-decoration",
        "font-size",
        "letter-spacing",
        "text-transform",
        "opacity",
        "border-bottom",
        "padding-bottom",
        "transition",
      ],
      ".not-found-page": [
        "min-height",
        "display",
        "flex-direction",
        "align-items",
        "justify-content",
        "gap",
        "padding",
        "text-align",
        "background",
      ],
      ".not-found-page h1": [
        "font-size",
        "margin",
        "letter-spacing",
      ],
      ".not-found-page p": ["color", "margin"],
      ".not-found-actions": ["display", "gap", "margin-top"],
      ".not-found-actions a": [
        "color",
        "text-decoration",
        "border",
        "border-radius",
        "padding",
      ],
    });

    expectDeclarations(prototypeCss, generatedWordmarkCss, {
      ".wordmark-canvas": [
        "position",
        "inset",
        "width",
        "height",
        "pointer-events",
      ],
      ".wordmark-wrap": ["width", "max-width", "margin", "cursor"],
      ".wordmark": [
        "margin",
        "font-weight",
        "font-size",
        "line-height",
        "letter-spacing",
        "color",
        "text-align",
        "white-space",
        "transition",
        "user-select",
      ],
      ".wordmark.is-drawn": ["color"],
    });

    expectDeclarations(prototypeCss, generatedDocsCss, {
      ".docs-topbar": [
        "position",
        "top",
        "z-index",
        "display",
        "align-items",
        "gap",
        "padding",
        "border-bottom",
        "backdrop-filter",
      ],
      ".docs-topbar-title": ["color", "font-size", "flex"],
      ".docs-topbar button.docs-menu-toggle": [
        "display",
        "border",
        "background",
        "color",
        "border-radius",
        "padding",
        "cursor",
      ],
      ".docs-locales": ["display", "align-items", "gap", "margin-left"],
      ".docs-locale": ["white-space"],
      ".docs-sidebar.open": ["display"],
      ".docs-layout": [
        "display",
        "grid-template-columns",
        "gap",
        "padding",
        "max-width",
        "width",
        "margin",
        "align-items",
      ],
      ".docs-sidebar": [
        "position",
        "top",
        "max-height",
        "overflow-y",
        "border-right",
        "padding-right",
      ],
      ".docs-sidebar a.active": ["color", "background", "border-left"],
      ".docs-main": ["min-width"],
      ".docs-toc": [
        "position",
        "top",
        "max-height",
        "overflow-y",
        "border-left",
        "padding-left",
        "font-size",
      ],
      ".markdown-body": ["max-width", "font-size"],
      ".markdown-body h2": [
        "font-size",
        "margin-top",
        "padding-bottom",
        "border-bottom",
      ],
    });
  });
});
