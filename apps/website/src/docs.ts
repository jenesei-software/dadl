import { marked } from "marked";
import overviewSource from "../../../README.md?raw";

const docModules = import.meta.glob("../../../docs/*.md", {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>;

export interface DocEntry {
  slug: string;
  title: string;
  source: string;
}

export interface HeadingEntry {
  id: string;
  text: string;
  level: 2 | 3;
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
    source: overviewSource,
  },
  ...Object.entries(docModules)
    .map(([path, source]) => {
      const slug = path.split("/").pop()?.replace(/\.md$/i, "") ?? path;
      return {
        slug,
        title: extractTitle(source, titleFromSlug(slug)),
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

export function renderMarkdown(source: string): {
  html: string;
  headings: HeadingEntry[];
} {
  const headings = extractHeadings(source);
  const rawHtml = marked.parse(source, { gfm: true, breaks: false }) as string;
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
