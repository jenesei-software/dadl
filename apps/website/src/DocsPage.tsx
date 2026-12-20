import { useEffect, useMemo, useRef, useState } from "react";
import {
  docLocaleSwitchTarget,
  docRoutePath,
  docUi,
  getDoc,
  getDocLocale,
  renderMarkdown,
  resolveDocNav,
  rewriteRenderedLinks,
  searchDocs,
  type DocLocaleCode,
} from "./docs";
import { renderMermaidDiagrams } from "./mermaid";

interface DocsPageProps {
  slug?: string;
  locale: DocLocaleCode;
  onNavigate: (to: string) => void;
}

export function DocsPage({ slug, locale, onNavigate }: DocsPageProps) {
  const doc = getDoc(slug, locale);
  const localeInfo = getDocLocale(locale);
  const ui = docUi(locale);
  const navGroups = resolveDocNav(locale);
  const articleRef = useRef<HTMLElement>(null);
  const [query, setQuery] = useState("");
  const [sidebarOpen, setSidebarOpen] = useState(false);
  const rendered = useMemo(
    () => (doc ? renderMarkdown(doc.source) : { html: "", headings: [] }),
    [doc],
  );
  const searchResults = useMemo(
    () => searchDocs(query, locale),
    [query, locale],
  );

  useEffect(() => {
    if (articleRef.current && doc) {
      rewriteRenderedLinks(articleRef.current, doc.slug, locale);
      void renderMermaidDiagrams(articleRef.current);
    }
  }, [doc, rendered.html, locale]);

  useEffect(() => {
    setSidebarOpen(false);
  }, [doc?.slug, locale]);

  useEffect(() => {
    if (!sidebarOpen) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") setSidebarOpen(false);
    };
    document.addEventListener("keydown", onKeyDown);
    document.body.classList.add("docs-menu-open");
    return () => {
      document.removeEventListener("keydown", onKeyDown);
      document.body.classList.remove("docs-menu-open");
    };
  }, [sidebarOpen]);

  if (!doc) {
    return (
      <main className="not-found-page">
        <h1>{locale === "ru-RU" ? "Документ не найден" : "Document not found"}</h1>
        <p>
          {locale === "ru-RU"
            ? `Страница документации «${slug}» не существует.`
            : `The documentation page \`${slug}\` does not exist.`}
        </p>
        <div className="not-found-actions">
          <a href={docRoutePath(locale, "overview")}>
            {locale === "ru-RU" ? "К документации" : "Back to documentation"}
          </a>
          <a href="/">{locale === "ru-RU" ? "На главную" : "Back to landing"}</a>
        </div>
      </main>
    );
  }

  const trimmedQuery = query.trim();
  const localeTargets = docLocaleSwitchTarget(locale, doc.slug);
  const showTopNav = navGroups.some((group) => group.entries.length > 0);

  return (
    <div className="docs-shell" data-docs-locale={locale}>
      <header className="docs-topbar">
        <a className="docs-brand" href="/">
          DADL
        </a>
        <button
          type="button"
          className="docs-menu-toggle"
          aria-controls="docs-sidebar"
          aria-expanded={sidebarOpen}
          onClick={() => setSidebarOpen((open) => !open)}
        >
          {ui.menu}
        </button>
        <span className="docs-topbar-title">{localeInfo.title}</span>
        {showTopNav && (
          <nav className="docs-topnav" aria-label={ui.docsAria}>
            {navGroups.map((group) => {
              const first = group.entries[0];
              if (!first) return null;
              return (
                <a key={group.title} href={docRoutePath(locale, first.slug)}>
                  {group.title}
                </a>
              );
            })}
          </nav>
        )}
        <div className="docs-locales" role="group" aria-label={ui.languageAria}>
          {localeTargets.map((target) => (
            <a
              key={target.locale.code}
              className={target.active ? "docs-locale active" : "docs-locale"}
              href={target.href}
              hrefLang={target.locale.lang}
              lang={target.locale.lang}
              title={target.locale.label}
              aria-current={target.active ? "true" : undefined}
            >
              {target.locale.code.toUpperCase()}
            </a>
          ))}
        </div>
        <button type="button" onClick={() => onNavigate("/")}>
          {ui.landing}
        </button>
      </header>
      <div className="docs-layout">
        <aside
          id="docs-sidebar"
          className={sidebarOpen ? "docs-sidebar open" : "docs-sidebar"}
          aria-label={ui.docsAria}
        >
          <form
            className="docs-search"
            role="search"
            onSubmit={(event) => event.preventDefault()}
          >
            <label htmlFor="docs-search-input">{ui.searchLabel}</label>
            <div className="docs-search-field">
              <input
                id="docs-search-input"
                type="search"
                placeholder={ui.searchPlaceholder}
                value={query}
                onChange={(event) => setQuery(event.target.value)}
              />
              {query && (
                <button
                  type="button"
                  className="docs-search-clear"
                  aria-label={ui.clearSearch}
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
                  {ui.noResults.replace("{query}", trimmedQuery)}
                </p>
              ) : (
                <ul>
                  {searchResults.map((result) => (
                    <li key={result.slug}>
                      <a
                        href={`${docRoutePath(locale, result.slug)}${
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
          {navGroups.map((group) => (
            <section className="docs-nav-group" key={group.title}>
              <h2>{group.title}</h2>
              <nav aria-label={group.title}>
                {group.entries.map((entry) => (
                  <a
                    key={entry.slug}
                    href={docRoutePath(locale, entry.slug)}
                    className={entry.slug === doc.slug ? "active" : ""}
                    aria-current={entry.slug === doc.slug ? "page" : undefined}
                  >
                    {entry.navTitle}
                  </a>
                ))}
              </nav>
            </section>
          ))}
        </aside>
        <main className="docs-main">
          <article
            ref={articleRef}
            className="markdown-body"
            // Documentation Markdown is trusted repository content bundled at build time.
            dangerouslySetInnerHTML={{ __html: rendered.html }}
          />
        </main>
        <aside className="docs-toc" aria-label={ui.tocTitle}>
          <h2>{ui.tocTitle}</h2>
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
            <p className="muted">{ui.noSections}</p>
          )}
        </aside>
      </div>
    </div>
  );
}
