export type MetaLocale = "en-US" | "ru-RU";

export interface RouteMeta {
  title: string;
  description: string;
  path: string;
  type: "website" | "article";
}

export interface DocMetaInput {
  slug: string;
  title: string;
  description?: string;
  locale?: MetaLocale;
}

export const SITE_NAME = "DADL";
export const SITE_TITLE = "DADL — Declarative Application Definition Language";
export const SITE_DESCRIPTION =
  "DADL (Declarative Application Definition Language) is a declarative language and platform for describing, validating, and executing applications from one model.";

export function extractDocDescription(source: string): string {
  const paragraph: string[] = [];
  let inFence = false;
  for (const line of source.split(/\r?\n/)) {
    const trimmed = line.trim();
    if (trimmed.startsWith("```")) {
      inFence = !inFence;
      if (paragraph.length > 0) break;
      continue;
    }
    if (inFence) continue;
    if (!trimmed) {
      if (paragraph.length > 0) break;
      continue;
    }
    if (
      trimmed.startsWith("#") ||
      trimmed.startsWith("<") ||
      /^[-*_]{3,}$/.test(trimmed)
    ) {
      if (paragraph.length > 0) break;
      continue;
    }
    paragraph.push(trimmed);
  }
  const raw = paragraph.join(" ");
  const plain = raw
    .replace(/!\[[^\]]*\]\([^)]*\)/g, "")
    .replace(/\[([^\]]+)\]\([^)]*\)/g, "$1")
    .replace(/[`*_~]/g, "")
    .replace(/\s+/g, " ")
    .trim();
  if (plain.length <= 160) return plain;
  return `${plain.slice(0, 157).trimEnd()}…`;
}

export function landingMeta(): RouteMeta {
  return {
    title: SITE_TITLE,
    description: SITE_DESCRIPTION,
    path: "/",
    type: "website",
  };
}

export function docsIndexMeta(locale: MetaLocale = "en-US"): RouteMeta {
  if (locale === "ru-RU") {
    return {
      title: `Документация — ${SITE_NAME}`,
      description:
        "Документация DADL: язык, выражения, runtime, data engine, плагины, workflows и инструменты разработчика.",
      path: "/docs/ru-RU",
      type: "website",
    };
  }
  return {
    title: `Documentation — ${SITE_NAME}`,
    description:
      "Browse DADL documentation: language, expressions, runtime, data engine, plugins, workflows, and developer tooling.",
    path: "/docs",
    type: "website",
  };
}

function docRoute(locale: MetaLocale, slug: string): string {
  const prefix = locale === "ru-RU" ? "/docs/ru-RU" : "/docs";
  if (slug === "overview") return prefix;
  return `${prefix}/${slug}`;
}

export function docMeta(doc: DocMetaInput): RouteMeta {
  const locale = doc.locale ?? "en-US";
  const description =
    doc.description?.trim() ||
    (locale === "ru-RU"
      ? `Документация по разделу «${doc.title}» на платформе ${SITE_NAME}.`
      : `Documentation for ${doc.title} in the ${SITE_NAME} platform.`);
  return {
    title: `${doc.title} — ${SITE_NAME}`,
    description,
    path: docRoute(locale, doc.slug),
    type: "article",
  };
}

export function notFoundMeta(
  path: string,
  locale: MetaLocale = "en-US",
): RouteMeta {
  if (locale === "ru-RU") {
    return {
      title: `Страница не найдена — ${SITE_NAME}`,
      description: `Страница ${path} не найдена на сайте ${SITE_NAME}.`,
      path,
      type: "website",
    };
  }
  return {
    title: `Page not found — ${SITE_NAME}`,
    description: `The page ${path} does not exist on the ${SITE_NAME} website.`,
    path,
    type: "website",
  };
}

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function metaTag(attribute: "name" | "property", key: string, content: string) {
  return `<meta ${attribute}="${escapeHtml(key)}" content="${escapeHtml(content)}" />`;
}

export function renderHeadTags(meta: RouteMeta, origin = ""): string {
  const url = origin ? `${origin.replace(/\/+$/, "")}${meta.path}` : meta.path;
  return [
    `<title>${escapeHtml(meta.title)}</title>`,
    metaTag("name", "description", meta.description),
    `<link rel="canonical" href="${escapeHtml(url)}" />`,
    metaTag("property", "og:title", meta.title),
    metaTag("property", "og:description", meta.description),
    metaTag("property", "og:type", meta.type),
    metaTag("property", "og:url", url),
    metaTag("property", "og:site_name", SITE_NAME),
    metaTag("name", "twitter:card", "summary"),
    metaTag("name", "twitter:title", meta.title),
    metaTag("name", "twitter:description", meta.description),
  ].join("\n    ");
}

function replaceHeadTag(
  html: string,
  pattern: RegExp,
  tag: string,
  fallback: (value: string) => string = (value) => `${value}\n  </head>`,
): string {
  if (pattern.test(html)) {
    pattern.lastIndex = 0;
    return html.replace(pattern, tag);
  }
  return html.replace("</head>", fallback(tag));
}

export function injectMetaIntoHtml(
  template: string,
  meta: RouteMeta,
  origin = "",
): string {
  const url = origin ? `${origin.replace(/\/+$/, "")}${meta.path}` : meta.path;
  let html = template;
  html = replaceHeadTag(html, /<title>[\s\S]*?<\/title>/i, `<title>${escapeHtml(meta.title)}</title>`);
  html = replaceHeadTag(
    html,
    /<meta\s+name="description"[^>]*>/i,
    metaTag("name", "description", meta.description),
  );
  html = replaceHeadTag(
    html,
    /<link\s+rel="canonical"[^>]*>/i,
    `<link rel="canonical" href="${escapeHtml(url)}" />`,
  );
  const properties: Array<[string, string]> = [
    ["og:title", meta.title],
    ["og:description", meta.description],
    ["og:type", meta.type],
    ["og:url", url],
    ["og:site_name", SITE_NAME],
  ];
  for (const [property, content] of properties) {
    const escapedProperty = property.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    html = replaceHeadTag(
      html,
      new RegExp(`<meta\\s+property="${escapedProperty}"[^>]*>`, "i"),
      metaTag("property", property, content),
    );
  }
  const names: Array<[string, string]> = [
    ["twitter:card", "summary"],
    ["twitter:title", meta.title],
    ["twitter:description", meta.description],
  ];
  for (const [name, content] of names) {
    const escapedName = name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    html = replaceHeadTag(
      html,
      new RegExp(`<meta\\s+name="${escapedName}"[^>]*>`, "i"),
      metaTag("name", name, content),
    );
  }
  return html;
}

function ensureMetaTag(
  attribute: "name" | "property",
  key: string,
  content: string,
  document: Document,
): void {
  let tag = document.head.querySelector<HTMLMetaElement>(
    `meta[${attribute}="${key}"]`,
  );
  if (!tag) {
    tag = document.createElement("meta");
    tag.setAttribute(attribute, key);
    document.head.appendChild(tag);
  }
  tag.setAttribute("content", content);
}

export function applyDocumentMeta(
  meta: RouteMeta,
  options: { origin?: string; document?: Document } = {},
): void {
  const doc = options.document ?? document;
  const origin =
    options.origin ??
    (typeof window !== "undefined" ? window.location.origin : "");
  const url = origin ? `${origin.replace(/\/+$/, "")}${meta.path}` : meta.path;
  doc.title = meta.title;
  ensureMetaTag("name", "description", meta.description, doc);
  ensureMetaTag("property", "og:title", meta.title, doc);
  ensureMetaTag("property", "og:description", meta.description, doc);
  ensureMetaTag("property", "og:type", meta.type, doc);
  ensureMetaTag("property", "og:url", url, doc);
  ensureMetaTag("property", "og:site_name", SITE_NAME, doc);
  ensureMetaTag("name", "twitter:card", "summary", doc);
  ensureMetaTag("name", "twitter:title", meta.title, doc);
  ensureMetaTag("name", "twitter:description", meta.description, doc);
  let canonical = doc.head.querySelector<HTMLLinkElement>(
    'link[rel="canonical"]',
  );
  if (!canonical) {
    canonical = doc.createElement("link");
    canonical.setAttribute("rel", "canonical");
    doc.head.appendChild(canonical);
  }
  canonical.setAttribute("href", url);
}
