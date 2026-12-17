import { useEffect, useMemo, useRef } from "react";
import {
  docs,
  getDoc,
  renderMarkdown,
  rewriteRenderedLinks,
} from "./docs";

interface DocsPageProps {
  slug?: string;
  onNavigate: (to: string) => void;
}

export function DocsPage({ slug, onNavigate }: DocsPageProps) {
  const doc = getDoc(slug);
  const articleRef = useRef<HTMLElement>(null);
  const rendered = useMemo(
    () => (doc ? renderMarkdown(doc.source) : { html: "", headings: [] }),
    [doc],
  );

  useEffect(() => {
    if (articleRef.current && doc) {
      rewriteRenderedLinks(articleRef.current, doc.slug);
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
