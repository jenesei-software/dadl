import { useEffect, useMemo, useRef, useState } from "react";
import {
  docs,
  getDoc,
  renderMarkdown,
  rewriteRenderedLinks,
  searchDocs,
} from "./docs";
import { renderMermaidDiagrams } from "./mermaid";

interface DocsPageProps {
  slug?: string;
  onNavigate: (to: string) => void;
}

export function DocsPage({ slug, onNavigate }: DocsPageProps) {
  const doc = getDoc(slug);
  const articleRef = useRef<HTMLElement>(null);
  const [query, setQuery] = useState("");
  const rendered = useMemo(
    () => (doc ? renderMarkdown(doc.source) : { html: "", headings: [] }),
    [doc],
  );
  const searchResults = useMemo(() => searchDocs(query), [query]);

  useEffect(() => {
    if (articleRef.current && doc) {
      rewriteRenderedLinks(articleRef.current, doc.slug);
      void renderMermaidDiagrams(articleRef.current);
    }
  }, [doc, rendered.html]);

  if (!doc) {
    return (
      <main className="not-found-page">
        <h1>Document not found</h1>
        <p>The documentation page `{slug}` does not exist.</p>
        <div className="not-found-actions">
          <a href="/docs">Back to documentation</a>
          <a href="/">Back to landing</a>
        </div>
      </main>
    );
  }

  const trimmedQuery = query.trim();

  return (
    <div className="docs-shell">
      <header className="docs-topbar">
        <a className="docs-brand" href="/">
          DADL
        </a>
        <span className="docs-topbar-title">Documentation</span>
        <button type="button" onClick={() => onNavigate("/")}>
          Landing
        </button>
      </header>
      <div className="docs-layout">
        <aside className="docs-sidebar" aria-label="Documentation">
          <form
            className="docs-search"
            role="search"
            onSubmit={(event) => event.preventDefault()}
          >
            <label htmlFor="docs-search-input">Search documentation</label>
            <div className="docs-search-field">
              <input
                id="docs-search-input"
                type="search"
                placeholder="Search docs…"
                value={query}
                onChange={(event) => setQuery(event.target.value)}
              />
              {query && (
                <button
                  type="button"
                  aria-label="Clear search"
                  onClick={() => setQuery("")}
                >
                  ×
                </button>
              )}
            </div>
          </form>
          {trimmedQuery && (
            <div className="docs-search-results" aria-live="polite">
              {searchResults.length === 0 ? (
                <p className="docs-search-empty">
                  No matching documents for `{trimmedQuery}`.
                </p>
              ) : (
                <ul>
                  {searchResults.map((result) => (
                    <li key={result.slug}>
                      <a
                        href={`/docs/${result.slug}${
                          result.headingId ? `#${result.headingId}` : ""
                        }`}
                        onClick={() => setQuery("")}
                      >
                        <strong>{result.title}</strong>
                        <span>{result.excerpt}</span>
                      </a>
                    </li>
                  ))}
                </ul>
              )}
            </div>
          )}
          <nav>
            {docs.map((entry) => (
              <a
                key={entry.slug}
                href={`/docs/${entry.slug}`}
                className={entry.slug === doc.slug ? "active" : ""}
                aria-current={entry.slug === doc.slug ? "page" : undefined}
              >
                {entry.title}
              </a>
            ))}
          </nav>
        </aside>
        <main className="docs-main">
          <article
            ref={articleRef}
            className="markdown-body"
            // Documentation Markdown is trusted repository content bundled at build time.
            dangerouslySetInnerHTML={{ __html: rendered.html }}
          />
        </main>
        <aside className="docs-toc" aria-label="On this page">
          <h2>On this page</h2>
          {rendered.headings.length > 0 ? (
            <ul>
              {rendered.headings.map((heading) => (
                <li
                  key={heading.id}
                  className={heading.level === 3 ? "toc-level-3" : ""}
                >
                  <a href={`#${heading.id}`}>{heading.text}</a>
                </li>
              ))}
            </ul>
          ) : (
            <p className="muted">No sections</p>
          )}
        </aside>
      </div>
    </div>
  );
}
