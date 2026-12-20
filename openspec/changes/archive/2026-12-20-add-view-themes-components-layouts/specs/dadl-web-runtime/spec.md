## ADDED Requirements

### Requirement: Web runtime theme tokens and selector

The web runtime SHALL apply `views.theme.mode` (default system) and
`views.theme.tokens` as `data-theme` and `--dadl-<token>` CSS variables with built-in
light/dark defaults. A top-bar Theme selector MUST switch System/Light/Dark and
persist selection in `localStorage["dadl.theme"]`.

#### Scenario: Apply theme mode and token variables

- **WHEN** a model declares theme mode/tokens and the user opens the app or changes the Theme selector
- **THEN** the app shell exposes matching `data-theme` and `--dadl-*` variables and the selection persists in localStorage

### Requirement: Web runtime components and nested layouts

Card/form pages SHALL render recursive `sections` layouts (`stack`/`grid`/`columns`)
with display fields, same-entity reusable component panels, and nested sections. Form
section fields MUST follow `visible_when`, draft initialization, and submit payload
semantics with top-level fields.

#### Scenario: Render components, nested sections, and sectioned form fields

- **WHEN** a user opens a card with sections/components or uses a form whose section fields are conditional
- **THEN** nested layout classes/content render for cards, and form section fields appear when conditions hold and submit in the payload
