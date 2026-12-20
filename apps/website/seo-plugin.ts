import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Plugin } from "vite";
import {
  docMeta,
  docsIndexMeta,
  extractDocDescription,
  injectMetaIntoHtml,
  landingMeta,
  type MetaLocale,
  type RouteMeta,
} from "./src/meta.ts";

interface FrontMatter {
  title?: string;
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

function titleFromSource(source: string, fallback: string): string {
  const line = source
    .split(/\r?\n/)
    .find((candidate) => candidate.startsWith("# "));
  return line ? line.slice(2).trim() : fallback;
}

function titleFromSlug(slug: string): string {
  return slug
    .split("-")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}

function collectLocaleRoutes(
  rootDir: string,
  locale: MetaLocale,
  docsDir: string,
  overviewPath: string,
): RouteMeta[] {
  const overviewRaw = readFileSync(join(rootDir, overviewPath), "utf8");
  const overview = splitFrontMatter(overviewRaw);
  const docs = readdirSync(join(rootDir, docsDir))
    .filter((name) => name.toLowerCase().endsWith(".md"))
    .map((name) => {
      const slug = name.replace(/\.md$/i, "");
      if (slug.toLowerCase() === "readme") return null;
      const raw = readFileSync(join(rootDir, docsDir, name), "utf8");
      const { body, frontMatter } = splitFrontMatter(raw);
      return docMeta({
        slug,
        title: frontMatter.title ?? titleFromSource(body, titleFromSlug(slug)),
        description: frontMatter.description ?? extractDocDescription(body),
        locale,
      });
    })
    .filter((route): route is RouteMeta => route !== null)
    .sort((left, right) => left.path.localeCompare(right.path));
  const index = docsIndexMeta(locale);
  if (overview.frontMatter.title || overview.frontMatter.description) {
    // Index metadata still represents the docs home; the overview body is rendered by the SPA.
  }
  return [index, ...docs];
}

export function collectStaticRouteMetadata(rootDir: string): RouteMeta[] {
  const en = collectLocaleRoutes(
    rootDir,
    "en-US",
    "docs/en-US",
    "docs/en-US/README.md",
  );
  const ru = collectLocaleRoutes(rootDir, "ru-RU", "docs/ru-RU", "docs/ru-RU/README.md");
  return [...en, ...ru];
}

export function writeStaticRoutePages(
  distDir: string,
  routes: RouteMeta[],
  origin = "",
): string[] {
  const template = readFileSync(join(distDir, "index.html"), "utf8");
  const written: string[] = [];
  for (const route of routes) {
    if (route.path === "/") continue;
    const relative = route.path.replace(/^\/+|\/+$/g, "");
    const targetDir = join(distDir, relative);
    mkdirSync(targetDir, { recursive: true });
    const targetFile = join(targetDir, "index.html");
    writeFileSync(targetFile, injectMetaIntoHtml(template, route, origin), "utf8");
    written.push(targetFile);
  }
  return written;
}

export function seoRoutePlugin(workspaceRoot: string): Plugin {
  let outDir = "";
  return {
    name: "dadl-website-seo-routes",
    apply: "build",
    configResolved(config) {
      outDir = join(config.root, config.build.outDir);
    },
    closeBundle() {
      const origin = process.env.DADL_SITE_URL?.trim() ?? "";
      const landingTemplate = readFileSync(join(outDir, "index.html"), "utf8");
      writeFileSync(
        join(outDir, "index.html"),
        injectMetaIntoHtml(landingTemplate, landingMeta(), origin),
        "utf8",
      );
      const routes = collectStaticRouteMetadata(workspaceRoot);
      writeStaticRoutePages(outDir, routes, origin);
    },
  };
}
