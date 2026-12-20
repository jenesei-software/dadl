import { useEffect, useState } from "react";
import type { MouseEvent as ReactMouseEvent } from "react";
import { DocsPage } from "./DocsPage";
import { LandingPage } from "./LandingPage";
import {
  DEFAULT_DOC_LOCALE,
  getDoc,
  isDocLocale,
  type DocLocaleCode,
} from "./docs";
import {
  applyDocumentMeta,
  docMeta,
  docsIndexMeta,
  landingMeta,
  notFoundMeta,
} from "./meta";

type Route =
  | { kind: "landing" }
  | { kind: "docs"; locale: DocLocaleCode; slug?: string }
  | { kind: "not-found" };

function parseDocsRoute(rest: string): { locale: DocLocaleCode; slug?: string } {
  const trimmed = rest.replace(/\/+$/, "");
  if (!trimmed) return { locale: DEFAULT_DOC_LOCALE };
  let decoded = trimmed;
  try {
    decoded = decodeURIComponent(trimmed);
  } catch {
    decoded = trimmed;
  }
  const segments = decoded.split("/").filter(Boolean);
  const first = segments[0];
  if (first && isDocLocale(first)) {
    const slug = segments.slice(1).join("/");
    return { locale: first, slug: slug || undefined };
  }
  if (first === "en-US") {
    return { locale: "en-US" };
  }
  return { locale: DEFAULT_DOC_LOCALE, slug: decoded };
}

function parseRoute(pathname: string): Route {
  if (pathname === "/" || pathname === "") return { kind: "landing" };
  if (pathname === "/docs" || pathname === "/docs/") {
    return { kind: "docs", locale: DEFAULT_DOC_LOCALE };
  }
  if (pathname.startsWith("/docs/")) {
    return { kind: "docs", ...parseDocsRoute(pathname.slice("/docs/".length)) };
  }
  return { kind: "not-found" };
}

export function App() {
  const [location, setLocation] = useState(() => window.location.pathname);

  useEffect(() => {
    const onPopState = () => setLocation(window.location.pathname);
    window.addEventListener("popstate", onPopState);
    return () => window.removeEventListener("popstate", onPopState);
  }, []);

  useEffect(() => {
    const currentRoute = parseRoute(location);
    if (currentRoute.kind === "landing") {
      applyDocumentMeta(landingMeta());
      return;
    }
    if (currentRoute.kind === "docs") {
      if (!currentRoute.slug) {
        applyDocumentMeta(docsIndexMeta(currentRoute.locale));
        return;
      }
      const doc = getDoc(currentRoute.slug, currentRoute.locale);
      if (doc) {
        applyDocumentMeta(
          docMeta({
            slug: doc.slug,
            title: doc.title,
            description: doc.description,
            locale: currentRoute.locale,
          }),
        );
      } else {
        applyDocumentMeta(notFoundMeta(location, currentRoute.locale));
      }
      return;
    }
    applyDocumentMeta(notFoundMeta(location));
  }, [location]);

  const navigate = (to: string) => {
    const target = new URL(to, window.location.origin);
    if (
      target.pathname + target.search + target.hash !==
      window.location.pathname + window.location.search + window.location.hash
    ) {
      window.history.pushState({}, "", target.pathname + target.search + target.hash);
    }
    setLocation(target.pathname);
    if (target.hash) {
      window.setTimeout(() => {
        document
          .getElementById(target.hash.slice(1))
          ?.scrollIntoView?.({ behavior: "smooth" });
      }, 0);
    } else {
      window.scrollTo?.({ top: 0 });
    }
  };

  const handleClick = (event: ReactMouseEvent<HTMLDivElement>) => {
    const anchor = (event.target as Element | null)?.closest("a");
    if (!anchor) return;
    if (anchor.getAttribute("target") === "_blank") return;
    if (anchor.hasAttribute("download")) return;
    const href = anchor.getAttribute("href");
    if (!href) return;
    if (href.startsWith("#")) {
      event.preventDefault();
      const id = href.slice(1);
      document.getElementById(id)?.scrollIntoView?.({ behavior: "smooth" });
      return;
    }
    const url = new URL(href, window.location.href);
    if (url.origin !== window.location.origin) return;
    event.preventDefault();
    navigate(url.pathname + url.search + url.hash);
  };

  const route = parseRoute(location);

  return (
    <div className="site-root" onClick={handleClick}>
      {route.kind === "landing" && <LandingPage />}
      {route.kind === "docs" && (
        <DocsPage
          slug={route.slug}
          locale={route.locale}
          onNavigate={navigate}
        />
      )}
      {route.kind === "not-found" && (
        <main className="not-found-page">
          <h1>Page not found</h1>
          <p>The page `{location}` does not exist.</p>
          <div className="not-found-actions">
            <a href="/docs">Documentation</a>
            <a href="/">Landing</a>
          </div>
        </main>
      )}
    </div>
  );
}
