## ADDED Requirements

### Requirement: Studio editor autocomplete and breakpoints

Studio SHALL render the model source in an editor with a line-number gutter where
clicking a line toggles a per-file breakpoint. It MUST provide autocomplete via a
**Complete suggestions** control and Ctrl+Space calling `/api/dev/complete`, show a
listbox of suggestions, support arrow/Enter/Tab/Escape keys and click insertion
replacing the current identifier/path token.

#### Scenario: Autocomplete inserts suggestions and breakpoints toggle

- **WHEN** a user requests suggestions at a partial token and selects a suggestion, or toggles gutter breakpoint lines
- **THEN** the suggestion replaces the partial token in the active file source, and breakpoint state toggles per line/file and persists in the workspace

### Requirement: Studio breakpoint debugger panel

Studio SHALL provide a Breakpoint debugger panel with entity select, context JSON
input, and Start debug calling `/api/dev/trace`; invalid context JSON MUST fail locally.
The debugger MUST pause at the first trace step whose line has an active breakpoint,
display current field/expression/value/dependencies/computed values and executed step
list, and provide Step, Continue (next breakpoint or completion), and Stop controls;
traces without breakpoint hits report completion with all steps.

#### Scenario: Pause at breakpoint and continue/step

- **WHEN** a user sets a breakpoint on a computed-field line and starts debugging with valid context
- **THEN** the panel pauses at that step with its details, Step advances one step, Continue advances to the next breakpoint or completion, Stop clears the session, and trace errors/invalid context render safely
