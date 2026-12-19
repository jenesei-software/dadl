## ADDED Requirements

### Requirement: Plugin section validation hooks

The kernel SHALL support registering plugin implementations implementing a `Plugin`
trait with a `validate_section(section, root, diagnostics)` hook defaulting to no-op.
The analyzer MUST invoke the hook for each declared root section provided by an enabled
plugin (after resolution), preserving diagnostics alongside built-in section validators.

#### Scenario: Enabled plugin validator runs for its section

- **WHEN** a model enables a plugin providing a custom root section and declares that section
- **THEN** the plugin's section validator runs and its diagnostics participate in model validity

#### Scenario: Disabled plugin validator does not run

- **WHEN** a model declares a custom section without enabling its provider plugin
- **THEN** the section fails with `DADL_MISSING_CAPABILITY` and no plugin validator for that disabled section is invoked
