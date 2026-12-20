import { Marked, Renderer } from "marked";
import overviewSource from "../../../README.md?raw";
import { extractDocDescription } from "./meta";

const docModules = import.meta.glob("../../../docs/*.md", {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>;

export interface DocEntry {
  slug: string;
  title: string;
  description: string;
  source: string;
}

export interface HeadingEntry {
  id: string;
  text: string;
  level: 2 | 3;
}

export interface DocSearchResult {
  slug: string;
  title: string;
  excerpt: string;
  headingId?: string;
  score: number;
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

const entries: DocEntry[] = [
  {
    slug: "overview",
    title: extractTitle(overviewSource, "Overview"),
    description: extractDocDescription(overviewSource),
    source: overviewSource,
  },
  ...Object.entries(docModules)
    .map(([path, source]) => {
      const slug = path.split("/").pop()?.replace(/\.md$/i, "") ?? path;
      return {
        slug,
        title: extractTitle(source, titleFromSlug(slug)),
        description: extractDocDescription(source),
        source,
      };
    })
    .sort((left, right) => left.slug.localeCompare(right.slug)),
];

export const docs: DocEntry[] = entries.filter(
  (entry, index) =>
    entries.findIndex((candidate) => candidate.slug === entry.slug) === index,
);

export function getDoc(slug: string | undefined): DocEntry | undefined {
  if (!slug) return docs.find((entry) => entry.slug === "overview") ?? docs[0];
  return docs.find((entry) => entry.slug === slug);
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

export function renderMarkdown(source: string): {
  html: string;
  headings: HeadingEntry[];
} {
  const headings = extractHeadings(source);
  const rawHtml = markdown.parse(source, { async: false }) as string;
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
  return { html, headings };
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

export function searchDocs(query: string): DocSearchResult[] {
  const terms = query
    .toLowerCase()
    .split(/\s+/)
    .map((term) => term.trim())
    .filter(Boolean);
  if (terms.length === 0) return [];
  const results: DocSearchResult[] = [];
  for (const doc of docs) {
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
      anchor.setAttribute("href", `/docs/${slug}${hash}`);
    }
  });
}
