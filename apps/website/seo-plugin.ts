import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Plugin } from "vite";
import {
  docMeta,
  docsIndexMeta,
  extractDocDescription,
  injectMetaIntoHtml,
  landingMeta,
  type RouteMeta,
} from "./src/meta.ts";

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

export function collectStaticRouteMetadata(rootDir: string): RouteMeta[] {
  const readme = readFileSync(join(rootDir, "README.md"), "utf8");
  const docsDir = join(rootDir, "docs");
  const docs = readdirSync(docsDir)
    .filter((name) => name.toLowerCase().endsWith(".md"))
    .map((name) => {
      const slug = name.replace(/\.md$/i, "");
      const source = readFileSync(join(docsDir, name), "utf8");
      return docMeta({
        slug,
        title: titleFromSource(source, titleFromSlug(slug)),
        description: extractDocDescription(source),
      });
    })
    .sort((left, right) => left.path.localeCompare(right.path));
  const overview = docMeta({
    slug: "overview",
    title: titleFromSource(readme, "Overview"),
    description: extractDocDescription(readme),
  });
  return [docsIndexMeta(), overview, ...docs];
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
