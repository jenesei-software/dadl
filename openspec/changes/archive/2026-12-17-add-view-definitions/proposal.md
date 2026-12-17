## Goal

Add declarative UI view definitions to the DADL Application Model and analyzer:
navigation, table/form/card pages, filters, actions, and conditional visibility
expressions validated against entities and fields, with Issue Tracker example views.

## Context

Stage 8 requires a React UI Runtime that receives view descriptions from the
Application Model and renders tables, forms, cards, navigation, filters, actions, and
conditional elements. The model currently has no UI/view section. This change adds the
optional root `views` section, validation/normalization, and example page definitions
consumed by the upcoming `implement-web-runtime` change via `/api/model`.

## In scope / out of scope

### In scope

- Model types `ViewsModel`, `NavigationItemModel`, `ViewPageModel` (`table`, `form`,
  `card`), `ViewFieldModel`, `ViewFilterModel`, `ViewFilterOperator`,
  `ViewActionModel`, `ViewActionKind`, `ViewConditionModel`, `ViewConditionOp`,
  `ViewConditionValue`; optional `ApplicationModel.views`.
- Analyzer validation for `views`:
  - required `default`, non-empty `navigation`, non-empty `pages`;
  - navigation/default page references, valid page names/ids, page `type`, existing
    `entity`, title, unique page definitions;
  - `table` columns/filters/actions; `form` fields/submit_label/cancel_view; `card`
    fields/actions;
  - field references and labels; computed fields allowed in display columns/card fields
    but rejected in form fields and filters; filters require declared non-computed
    fields and valid unique non-empty operators (default `[eq, ne]`);
  - actions `create`/`edit` require target form page for same entity, `view` requires
    target card page for same entity, `delete` has no target, `back` target optional;
  - `visible_when` condition field/op/value typing (`eq/ne/lt/lte/gt/gte/in/isnull`,
    including typed literals, enum values, list for `in`, optional bool for `isnull`);
  - path-scoped `DADL_INVALID_VIEW` diagnostics.
- Issue Tracker YAML/JSON example views: issue table with filters and conditional
  actions/columns, issue form, issue card detail, user/role tables and forms.
- Analyzer/CLI tests and docs updates.

### Out of scope

- React rendering and runtime serving (next sequential `implement-web-runtime`
  change).
- Studio visual editor, nested/repeatable form layouts, custom components/themes,
  field-level permissions/conditional expressions beyond declarative `visible_when`.

## Acceptance criteria

- [ ] Root `views` parses, validates, normalizes into canonical JSON, and invalid
  definitions produce path-scoped `DADL_INVALID_VIEW` diagnostics.
- [ ] Models without `views` remain valid and existing tests pass.
- [ ] Issue Tracker example declares table/form/card views, navigation, filters,
  actions, and conditional elements; YAML/JSON canonical models stay identical.
- [ ] Documentation and all workspace/SDD checks pass.

## Capabilities

### New Capabilities

- `dadl-view-definitions`: declarative views authoring, validation, normalization,
  filters, actions, and conditional visibility rules.

### Modified Capabilities

- `dadl-language`: optional root `views` section allowed.

## Assumptions

- `views.pages` keys are view ids; navigation items reference them; `default` is the
  startup page.
- `visible_when` is a declarative single condition (`field`, `op`, `value`) evaluated
  by the web runtime against stored fields and computed values; no arbitrary JS/CSS.
- Actions are fixed semantic kinds (`create`, `view`, `edit`, `delete`, `back`) mapped
  by the web runtime to API operations and navigation.
- Filters support operators subset of Data Engine query operators and are rendered as
  typed inputs by the web runtime.
