## ADDED Requirements

### Requirement: Localized website docs navigation labels

The React website docs browser SHALL parse optional `navTitle`/`nav_title` front
matter from English and Russian docs sources and render it as the sidebar label,
falling back to the document title when absent. Page metadata, headings, TOC, and
search results MUST continue using the full document title.

#### Scenario: Website sidebar uses localized concise labels

- **WHEN** English and Russian docs front matter declare localized `navTitle` values
- **THEN** the React sidebar shows those concise labels for the active locale while document pages retain full titles and metadata

#### Scenario: Static and React navigation labels match

- **WHEN** parity tests compare generated static docs pages with the React docs browser
- **THEN** sidebar labels match across both renderers and locales
