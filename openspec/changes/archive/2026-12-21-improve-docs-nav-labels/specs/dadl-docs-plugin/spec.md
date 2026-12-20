## ADDED Requirements

### Requirement: Concise docs navigation labels

Docs Markdown front matter SHALL accept an optional `navTitle`/`nav_title` value used
as the sidebar navigation label, falling back to the document title when absent or
empty. The override MUST apply only to navigation rendering; page `title`/meta, H1,
TOC, and search entry titles MUST keep the full document title.

#### Scenario: navTitle overrides only the sidebar label

- **WHEN** a docs source declares `navTitle` in front matter alongside a different full title
- **THEN** the generated sidebar link uses the concise `navTitle`, while the page title/meta and article heading keep the full title

#### Scenario: Missing navTitle falls back to document title

- **WHEN** a docs source has no `navTitle` front matter
- **THEN** its sidebar link continues to use the document title
