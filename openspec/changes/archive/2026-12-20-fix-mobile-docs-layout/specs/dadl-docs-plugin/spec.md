## ADDED Requirements

### Requirement: Responsive mobile docs navigation

Static docs pages MUST render a localized mobile Menu toggle (`Menu`/`Меню`) controlling
a sidebar drawer (`aria-expanded`, `aria-controls`, `.docs-sidebar.open`) with vertical
grouped navigation/search, vertical non-wrapping sidebar links, compact topbar that hides
secondary title on narrow screens, and non-wrapping locale switch/landing actions at
phone widths. Generated `docs.js` MUST toggle the drawer, close it on Escape, and keep
desktop layout/behavior unchanged.

#### Scenario: Mobile docs page starts with article content visible

- **WHEN** a docs page is opened at phone width with no menu interaction
- **THEN** the topbar controls fit in one compact row, the sidebar drawer is hidden, and the article is visible without scrolling past navigation

#### Scenario: Mobile menu toggle opens and closes drawer

- **WHEN** a visitor taps the localized Menu toggle or presses Escape
- **THEN** the sidebar opens/closes with `.open` and updated `aria-expanded`, showing vertical grouped navigation and search without horizontal link wrapping
