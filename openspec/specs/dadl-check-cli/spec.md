# dadl-check-cli Specification

## Purpose

Define the developer-facing `dadl check` command that validates a DADL document, reports
diagnostics, exposes exit codes, and can print the normalized Application Model.

## Requirements

### Requirement: Check command and input selection

The CLI MUST provide `dadl check <path>`. Files ending in `.yaml` or `.yml` MUST be
parsed as YAML, files ending in `.json` MUST be parsed as JSON, and other extensions
MUST be rejected with a CLI diagnostic. The command MUST exit `0` for a valid document,
`1` for an invalid or unreadable document, and `2` for CLI usage errors such as a
missing path.

#### Scenario: Valid document exits successfully

- **WHEN** the user runs `dadl check ./dadl.yaml` on a valid document
- **THEN** the command validates the document and exits with code `0`

#### Scenario: Invalid or unreadable document fails

- **WHEN** the document has validation or parse errors, or the path cannot be read
- **THEN** the command reports diagnostics and exits with code `1`

#### Scenario: Usage error

- **WHEN** the command is invoked with a missing path or unknown arguments
- **THEN** the command prints usage information and exits with code `2`

### Requirement: Human-readable output

In the default human output mode the CLI MUST print a concise success summary for a
valid document, and MUST print each diagnostic's path and message for an invalid
document.

#### Scenario: Human output for valid and invalid documents

- **WHEN** `dadl check` runs without `--format`
- **THEN** a valid document prints a success summary with the application id, and an invalid document prints each diagnostic path and message

### Requirement: Machine-readable JSON output

The CLI MUST support `--format json`. For a valid document the JSON result MUST contain
`valid: true` and an empty `diagnostics` array; for an invalid document it MUST contain
`valid: false` and the full diagnostics array. The JSON result MUST use the diagnostic
fields defined by the model analysis capability.

#### Scenario: JSON output contract

- **WHEN** `dadl check <path> --format json` runs
- **THEN** stdout is a single JSON object with a boolean `valid` field and a `diagnostics` array containing severity, code, path, and message for each error

### Requirement: Model inspection output

The CLI MUST support `--print-model`. For a valid document, the normalized Application
Model MUST be emitted as canonical JSON. For an invalid document, no model MUST be
emitted and the command MUST exit with code `1`.

#### Scenario: Print normalized model

- **WHEN** `dadl check <path> --print-model` runs on a valid document
- **THEN** stdout contains the canonical JSON of the normalized Application Model and the command exits with code `0`
