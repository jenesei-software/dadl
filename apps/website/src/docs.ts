import { Marked, Renderer } from "marked";
import overviewSourceRaw from "../../../docs/en-US/README.md?raw";
import ruOverviewSourceRaw from "../../../docs/ru-RU/README.md?raw";
import { extractDocDescription } from "./meta";

const enDocModules = import.meta.glob("../../../docs/en-US/*.md", {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>;

const ruDocModules = import.meta.glob("../../../docs/ru-RU/*.md", {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>;

export type DocLocaleCode = "en-US" | "ru-RU";

export interface DocLocale {
  code: DocLocaleCode;
  label: string;
  lang: string;
  title: string;
}

export interface DocUiStrings {
  docsAria: string;
  menu: string;
  searchLabel: string;
  searchPlaceholder: string;
  clearSearch: string;
  landing: string;
  tocTitle: string;
  noSections: string;
  languageAria: string;
  other: string;
  noResults: string;
}

export interface DocEntry {
  locale: DocLocaleCode;
  slug: string;
  title: string;
  navTitle: string;
  description: string;
  source: string;
}

export interface DocNavGroup {
  title: string;
  slugs: string[];
}

export interface ResolvedDocNavGroup {
  title: string;
  entries: DocEntry[];
}

export interface HeadingEntry {
  id: string;
  text: string;
  level: 2 | 3;
}

export interface DocSearchResult {
  locale: DocLocaleCode;
  slug: string;
  title: string;
  excerpt: string;
  headingId?: string;
  score: number;
}

export const docLocales: DocLocale[] = [
  {
    code: "en-US",
    label: "English",
    lang: "en-US",
    title: "Documentation",
  },
  {
    code: "ru-RU",
    label: "Русский",
    lang: "ru-RU",
    title: "Документация",
  },
];

export const DEFAULT_DOC_LOCALE: DocLocaleCode = "en-US";

export function isDocLocale(value: string | undefined): value is DocLocaleCode {
  return docLocales.some((locale) => locale.code === value);
}

export function getDocLocale(code: DocLocaleCode): DocLocale {
  return docLocales.find((locale) => locale.code === code) ?? docLocales[0];
}

const uiByLocale: Record<DocLocaleCode, DocUiStrings> = {
  "en-US": {
    docsAria: "Documentation",
    menu: "Menu",
    searchLabel: "Search documentation",
    searchPlaceholder: "Search docs…",
    clearSearch: "Clear search",
    landing: "Landing",
    tocTitle: "On this page",
    noSections: "No sections",
    languageAria: "Language",
    other: "Other",
    noResults: "No matching documents for `{query}`.",
  },
  "ru-RU": {
    docsAria: "Документация",
    menu: "Меню",
    searchLabel: "Поиск по документации",
    searchPlaceholder: "Поиск по документации…",
    clearSearch: "Очистить поиск",
    landing: "На главную",
    tocTitle: "На этой странице",
    noSections: "Нет разделов",
    languageAria: "Язык",
    other: "Другое",
    noResults: "Ничего не найдено по запросу `{query}`.",
  },
};

export function docUi(locale: DocLocaleCode): DocUiStrings {
  return uiByLocale[locale] ?? uiByLocale[DEFAULT_DOC_LOCALE];
}

export const docNavigation: Record<DocLocaleCode, DocNavGroup[]> = {
  "en-US": [
    { title: "Getting started", slugs: ["overview", "concept"] },
    {
      title: "Guide",
      slugs: [
        "language",
        "expressions",
        "data-engine",
        "runtime",
        "web-runtime",
        "studio",
        "devtools",
        "dependencies",
        "diagnostics",
      ],
    },
    {
      title: "Platform",
      slugs: [
        "plugins",
        "plugin-authoring",
        "site",
        "docs-plugin",
        "wordmark-plugin",
      ],
    },
    { title: "Roadmap", slugs: ["roadmap"] },
  ],
  "ru-RU": [
    { title: "Начало работы", slugs: ["overview", "concept"] },
    {
      title: "Руководство",
      slugs: [
        "language",
        "expressions",
        "data-engine",
        "runtime",
        "web-runtime",
        "studio",
        "devtools",
        "dependencies",
        "diagnostics",
      ],
    },
    {
      title: "Платформа",
      slugs: [
        "plugins",
        "plugin-authoring",
        "site",
        "docs-plugin",
        "wordmark-plugin",
      ],
    },
    { title: "Дорожная карта", slugs: ["roadmap"] },
  ],
};

interface FrontMatter {
  title?: string;
  navTitle?: string;
  seoTitle?: string;
  description?: string;
}

function splitFrontMatter(source: string): { body: string; frontMatter: FrontMatter } {
  const text = source.replace(/^\uFEFF/, "");
  const lines = text.split(/\r?\n/);
  if (lines[0]?.trim() !== "---") {
    return { body: text, frontMatter: {} };
  }
  const frontMatter: FrontMatter = {};
  let closeIndex = -1;
  for (let index = 1; index < lines.length; index += 1) {
    if (lines[index].trim() === "---") {
      closeIndex = index;
      break;
    }
    const separator = lines[index].indexOf(":");
    if (separator < 0) continue;
    const key = lines[index].slice(0, separator).trim();
    let value = lines[index].slice(separator + 1).trim();
    if (
      (value.startsWith('"') && value.endsWith('"')) ||
      (value.startsWith("'") && value.endsWith("'"))
    ) {
      value = value.slice(1, -1);
    }
    if (!value) continue;
    if (key === "title") frontMatter.title = value;
    if (key === "navTitle" || key === "nav_title") frontMatter.navTitle = value;
    if (key === "seoTitle" || key === "seo_title") frontMatter.seoTitle = value;
    if (key === "description") frontMatter.description = value;
  }
  if (closeIndex < 0) {
    return { body: text, frontMatter: {} };
  }
  return {
    body: lines.slice(closeIndex + 1).join("\n"),
    frontMatter,
  };
}

function extractTitle(source: string, fallback: string): string {
  const line = source.split(/\r?\n/).find((candidate) => candidate.startsWith("# "));
  return line ? line.slice(2).trim() : fallback;
}

function titleFromSlug(slug: string): string {
  return slug
    .split("-")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}

function buildEntries(
  locale: DocLocaleCode,
  overviewSource: string,
  modules: Record<string, string>,
): DocEntry[] {
  const overview = splitFrontMatter(overviewSource);
  const overviewTitle =
    overview.frontMatter.title ?? extractTitle(overview.body, "Overview");
  const entries: DocEntry[] = [
    {
      locale,
      slug: "overview",
      title: overviewTitle,
      navTitle: overview.frontMatter.navTitle?.trim() || overviewTitle,
      description:
        overview.frontMatter.description ??
        extractDocDescription(overview.body),
      source: overview.body,
    },
    ...Object.entries(modules)
      .filter(([path]) => path.split("/").pop()?.toLowerCase() !== "readme.md")
      .map(([path, rawSource]) => {
        const slug = path.split("/").pop()?.replace(/\.md$/i, "") ?? path;
        const { body, frontMatter } = splitFrontMatter(rawSource);
        const title =
          frontMatter.title ?? extractTitle(body, titleFromSlug(slug));
        return {
          locale,
          slug,
          title,
          navTitle: frontMatter.navTitle?.trim() || title,
          description:
            frontMatter.description ?? extractDocDescription(body),
          source: body,
        };
      })
      .sort((left, right) => left.slug.localeCompare(right.slug)),
  ];
  return entries.filter(
    (entry, index) =>
      entries.findIndex((candidate) => candidate.slug === entry.slug) === index,
  );
}

const entriesByLocale: Record<DocLocaleCode, DocEntry[]> = {
  "en-US": buildEntries("en-US", overviewSourceRaw, enDocModules),
  "ru-RU": buildEntries("ru-RU", ruOverviewSourceRaw, ruDocModules),
};

export const docs: DocEntry[] = entriesByLocale[DEFAULT_DOC_LOCALE];

export function getDoc(
  slug: string | undefined,
  locale: DocLocaleCode = DEFAULT_DOC_LOCALE,
): DocEntry | undefined {
  const entries = entriesByLocale[locale] ?? entriesByLocale[DEFAULT_DOC_LOCALE];
  if (!slug) return entries.find((entry) => entry.slug === "overview") ?? entries[0];
  return entries.find((entry) => entry.slug === slug);
}

export function getLocaleDocs(locale: DocLocaleCode): DocEntry[] {
  return entriesByLocale[locale] ?? entriesByLocale[DEFAULT_DOC_LOCALE];
}

export function resolveDocNav(locale: DocLocaleCode): ResolvedDocNavGroup[] {
  const entries = getLocaleDocs(locale);
  const bySlug = new Map(entries.map((entry) => [entry.slug, entry]));
  const listed = new Set<string>();
  const groups: ResolvedDocNavGroup[] = [];
  for (const group of docNavigation[locale] ?? []) {
    const resolved: DocEntry[] = [];
    for (const slug of group.slugs) {
      const entry = bySlug.get(slug);
      if (!entry || listed.has(slug)) continue;
      listed.add(slug);
      resolved.push(entry);
    }
    if (resolved.length > 0) {
      groups.push({ title: group.title, entries: resolved });
    }
  }
  const remaining = entries.filter((entry) => !listed.has(entry.slug));
  if (remaining.length > 0) {
    groups.push({ title: docUi(locale).other, entries: remaining });
  }
  return groups;
}

export function docRoutePath(locale: DocLocaleCode, slug: string): string {
  const prefix = locale === DEFAULT_DOC_LOCALE ? "/docs" : `/docs/${locale}`;
  return slug === "overview" ? prefix : `${prefix}/${slug}`;
}

export function docLocaleSwitchTarget(
  locale: DocLocaleCode,
  currentSlug: string,
): { locale: DocLocale; href: string; active: boolean }[] {
  return docLocales.map((targetLocale) => {
    const hasSlug = Boolean(getDoc(currentSlug, targetLocale.code));
    const targetSlug = hasSlug ? currentSlug : "overview";
    return {
      locale: targetLocale,
      href: docRoutePath(targetLocale.code, targetSlug),
      active: targetLocale.code === locale,
    };
  });
}

export function slugifyHeading(text: string): string {
  return text
    .toLowerCase()
    .replace(/[`*_~[\]()]/g, "")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
}

export function extractHeadings(source: string): HeadingEntry[] {
  const headings: HeadingEntry[] = [];
  const seen = new Map<string, number>();
  let inFence = false;
  let paragraph: string[] = [];

  const pushHeading = (level: number, rawText: string) => {
    if (level !== 2 && level !== 3) return;
    const text = rawText.replace(/`/g, "").trim();
    if (!text) return;
    const base = slugifyHeading(text) || "section";
    const count = seen.get(base) ?? 0;
    seen.set(base, count + 1);
    const id = count === 0 ? base : `${base}-${count}`;
    headings.push({ id, text, level: level as 2 | 3 });
  };

  for (const line of source.split(/\r?\n/)) {
    if (line.trimStart().startsWith("```")) {
      inFence = !inFence;
      paragraph = [];
      continue;
    }
    if (inFence) continue;

    const leadingSpaces = line.length - line.trimStart().length;
    const marker = line.trim();
    const isSetext =
      leadingSpaces <= 3 &&
      marker.length > 0 &&
      (/^-+$/.test(marker) || /^=+$/.test(marker));
    if (isSetext && paragraph.length > 0) {
      const level = marker.startsWith("=") ? 1 : 2;
      const rawText = paragraph.join(" ").replace(/\s+/g, " ").trim();
      paragraph = [];
      pushHeading(level, rawText);
      continue;
    }

    const match = /^(##|###)\s+(.+?)\s*$/.exec(line);
    if (match) {
      paragraph = [];
      pushHeading(match[1] === "##" ? 2 : 3, match[2]);
      continue;
    }

    if (!line.trim()) {
      paragraph = [];
    } else {
      paragraph.push(line);
    }
  }
  return headings;
}

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

const defaultRenderer = new Renderer();
const markdown = new Marked({
  gfm: true,
  breaks: false,
  renderer: {
    code(token) {
      const language = (token.lang ?? "").trim().split(/\s+/)[0]?.toLowerCase();
      if (language === "mermaid") {
        return `<div class="mermaid" data-mermaid-block="true">${escapeHtml(token.text)}</div>`;
      }
      return defaultRenderer.code(token);
    },
  },
});

function applyCallouts(html: string): string {
  return html.replace(
    /<blockquote>(\s*<p><strong>([^<]+)<\/strong>)/g,
    (match, prefix: string, rawLabel: string) => {
      const label = rawLabel.trim().replace(/:$/, "").trim().toLowerCase();
      const kind =
        label === "note" || label === "примечание"
          ? "callout-note"
          : label === "tip" || label === "совет"
            ? "callout-tip"
            : label === "warning" || label === "внимание"
              ? "callout-warning"
              : label === "danger" || label === "осторожно"
                ? "callout-danger"
                : null;
      return kind ? `<blockquote class="${kind}">${prefix}` : match;
    },
  );
}

export function renderMarkdown(source: string): {
  html: string;
  headings: HeadingEntry[];
} {
  const { body } = splitFrontMatter(source);
  const headings = extractHeadings(body);
  const rawHtml = markdown.parse(body, { async: false }) as string;
  let headingIndex = 0;
  const html = rawHtml.replace(
    /<h([23])>([\s\S]*?)<\/h\1>/g,
    (_match, level: string, inner: string) => {
      const heading = headings[headingIndex];
      headingIndex += 1;
      const id = heading?.id ?? `section-${headingIndex}`;
      return `<h${level} id="${id}">${inner}</h${level}>`;
    },
  );
  return { html: applyCallouts(html), headings };
}

export function searchableText(source: string): string {
  return source
    .replace(/```[^\n]*\n?/g, " ")
    .replace(/!\[[^\]]*\]\([^)]*\)/g, " ")
    .replace(/\[([^\]]+)\]\([^)]*\)/g, "$1")
    .replace(/[`*_~>#|]/g, " ")
    .replace(/\s+/g, " ")
    .trim();
}

function excerptAround(text: string, terms: string[]): string {
  const lower = text.toLowerCase();
  let index = -1;
  for (const term of terms) {
    const found = lower.indexOf(term);
    if (found >= 0 && (index < 0 || found < index)) {
      index = found;
    }
  }
  if (index < 0) {
    return text.length > 160 ? `${text.slice(0, 157).trimEnd()}…` : text;
  }
  const start = Math.max(0, index - 60);
  const end = Math.min(text.length, index + 110);
  const prefix = start > 0 ? "…" : "";
  const suffix = end < text.length ? "…" : "";
  return `${prefix}${text.slice(start, end).trim()}${suffix}`;
}

export function searchDocs(
  query: string,
  locale: DocLocaleCode = DEFAULT_DOC_LOCALE,
): DocSearchResult[] {
  const terms = query
    .toLowerCase()
    .split(/\s+/)
    .map((term) => term.trim())
    .filter(Boolean);
  if (terms.length === 0) return [];
  const results: DocSearchResult[] = [];
  for (const doc of getLocaleDocs(locale)) {
    const title = doc.title.toLowerCase();
    const headings = extractHeadings(doc.source);
    const body = searchableText(doc.source);
    const bodyLower = body.toLowerCase();
    const headingMatches = headings.filter((heading) =>
      terms.every((term) => heading.text.toLowerCase().includes(term)),
    );
    const haystack = `${title}\n${headings.map((h) => h.text).join("\n")}\n${bodyLower}`;
    if (!terms.every((term) => haystack.includes(term))) continue;
    let score = 0;
    for (const term of terms) {
      if (title.includes(term)) score += 12;
      if (headings.some((heading) => heading.text.toLowerCase().includes(term))) {
        score += 5;
      }
      let offset = bodyLower.indexOf(term);
      while (offset >= 0) {
        score += 1;
        offset = bodyLower.indexOf(term, offset + term.length);
      }
    }
    const matchedHeading =
      headingMatches[0] ??
      headings.find((heading) =>
        terms.some((term) => heading.text.toLowerCase().includes(term)),
      );
    results.push({
      locale,
      slug: doc.slug,
      title: doc.title,
      excerpt: excerptAround(body, terms),
      headingId: matchedHeading?.id,
      score,
    });
  }
  return results.sort(
    (left, right) =>
      right.score - left.score || left.slug.localeCompare(right.slug),
  );
}

export function docSlugFromHref(href: string): string | null {
  if (/^[a-z][a-z0-9+.-]*:/i.test(href) || href.startsWith("//")) return null;
  const withoutHash = href.split("#")[0].split("?")[0].trim();
  if (!withoutHash.toLowerCase().endsWith(".md")) return null;
  const basename = withoutHash.split("/").pop() ?? withoutHash;
  if (basename.toLowerCase() === "readme.md") return "overview";
  return basename.replace(/\.md$/i, "").toLowerCase();
}

export function rewriteRenderedLinks(
  container: HTMLElement,
  _currentSlug: string,
  locale: DocLocaleCode = DEFAULT_DOC_LOCALE,
): void {
  const anchors = container.querySelectorAll("a");
  anchors.forEach((anchor) => {
    const href = anchor.getAttribute("href");
    if (!href) return;
    if (/^https?:\/\//i.test(href) || href.startsWith("mailto:")) {
      anchor.setAttribute("target", "_blank");
      anchor.setAttribute("rel", "noopener noreferrer");
      return;
    }
    if (href.startsWith("#")) return;
    const slug = docSlugFromHref(href);
    if (slug) {
      const hashIndex = href.indexOf("#");
      const hash = hashIndex >= 0 ? href.slice(hashIndex) : "";
      anchor.setAttribute("href", `${docRoutePath(locale, slug)}${hash}`);
    }
  });
}
