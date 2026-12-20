## ADDED Requirements

### Requirement: Responsive mobile website docs navigation

The React website docs browser MUST render a localized mobile Menu toggle controlling a
sidebar drawer with `aria-expanded`/`aria-controls` and `.docs-sidebar.open`, close the
drawer on Escape and route/locale changes, use vertical non-wrapping sidebar links, and
provide a compact single-row topbar with non-wrapping locale switch and landing action at
phone widths matching the static docs CSS contract.

#### Scenario: Mobile toggle and navigation close drawer

- **WHEN** a visitor opens docs at phone width and activates Menu, then navigates to another doc or presses Escape
- **THEN** the drawer opens with grouped vertical nav/search and closes on navigation/Escape while updating aria state

#### Scenario: Mobile static and React docs controls match

- **WHEN** the parity/build tests compare generated static docs markup/styles/script with the React docs output
- **THEN** both include the Menu toggle/sidebar id/aria contract, shared responsive CSS rules, and updated localized UI labels
