---
navTitle: "Diagnostics & CLI"
---

# DADL diagnostics and CLI contract

## Diagnostic shape

Every diagnostic is a JSON object with four fields:

```json
{
  "severity": "error",
  "code": "DADL_UNKNOWN_REFERENCE",
  "path": "entities.issue.fields.assignee.target",
  "message": "unknown reference target `user`"
}
```

- `severity` is currently always `error`.
- `code` is a stable machine-readable upper-snake identifier.
- `path` uses dot notation for mappings and numeric segments for sequence indexes. `$`
  denotes the document root; top-level keys appear without a leading `$.`, for example
  `entities.issue.fields.assignee.target` and `entities.issue.fields.status.values.0`.
  Parse diagnostics use path `$` because the document path may not be knowable, and
  include line/column context in the message.
- Diagnostics are sorted deterministically by `(path, code, message)`.

## Code families

| Code | Meaning |
|---|---|
| `DADL_PARSE_SYNTAX` | YAML/JSON syntax error or empty/unsupported document structure |
| `DADL_PARSE_ANCHOR` | YAML anchor is not allowed by the restricted profile |
| `DADL_PARSE_ALIAS` | YAML alias is not allowed by the restricted profile |
| `DADL_PARSE_TAG` | YAML tag is not allowed by the restricted profile |
| `DADL_PARSE_NON_STRING_KEY` | Mapping key is not a string |
| `DADL_DUPLICATE_KEY` | Duplicate mapping key in YAML or JSON |
| `DADL_MISSING_PROPERTY` | Required property is missing |
| `DADL_UNKNOWN_PROPERTY` | Property is not part of the MVP language |
| `DADL_INVALID_TYPE` | Value has the wrong structural/type shape |
| `DADL_INVALID_VALUE` | Value violates a value rule (version, empty name/values, etc.) |
| `DADL_INVALID_NAME` | Application id, entity name, or field name is invalid |
| `DADL_INVALID_ID` | Explicit entity/field stable `id` does not match `^[a-z][a-z0-9_-]*$` |
| `DADL_DUPLICATE_ID` | Normalized entity or field stable id collides with another id |
| `DADL_INVALID_COMPUTED_FIELD` | Computed field uses unsupported type/property or invalid `computed` value |
| `DADL_INVALID_EXPRESSION` | Computed field expression fails parsing/type checking or result type mismatch |
| `DADL_DEPENDENCY_CYCLE` | Computed fields in an entity depend on each other cyclically |
| `DADL_INVALID_FIELD_TYPE` | Unknown or non-string field type |
| `DADL_INVALID_CONSTRAINT` | Constraint is not applicable or violates enum/reference rules |
| `DADL_INVALID_DEFAULT` | Default value does not match the field type or rules |
| `DADL_UNKNOWN_REFERENCE` | Reference target is not a declared entity |
| `DADL_UNSUPPORTED_FORMAT` | CLI input extension is not `.yaml`, `.yml`, or `.json` |
| `DADL_IO_ERROR` | CLI could not read the input file |

## `dadl check` CLI

```bash
dadl check <path> [--format human|json] [--print-model]
```

- `.yaml` and `.yml` are parsed with the restricted YAML profile.
- `.json` is parsed with duplicate-key detection and exact decimal preservation.
- Default `--format human`:
  - valid: stdout prints `OK: <application id> (<n> entities)`;
  - invalid: stderr prints `<path>: <message> (<code>)` for each diagnostic.
- `--format json`: stdout is one JSON object:
  - valid: `{"valid":true,"diagnostics":[]}`;
  - invalid: `{"valid":false,"diagnostics":[...]}`.
- `--print-model`:
  - human valid: stdout is the canonical JSON Application Model;
  - valid with `--format json`: the JSON result also contains `"model": {...}`;
  - invalid: no model is emitted, diagnostics are printed, exit code is `1`.

### Exit codes

| Code | Meaning |
|---|---|
| `0` | Document is valid |
| `1` | Document is invalid, unreadable, or has an unsupported extension |
| `2` | CLI usage error (missing path, unknown argument/flag) |
