## Goal

Implement the permissions half of Stage 7: declarative role-based access policies in
the DADL model, analyzer validation, and runtime enforcement on every entity HTTP
endpoint with structured 401/403 errors, plus an Issue Tracker permissions example.

## Context

The language toolchain, Data Engine, Runtime API, and computed fields are implemented.
Runtime endpoints currently have no authentication or authorization. Stage 7 of
`docs/concept.md` calls for users/roles, access policies, and operation checks.

This change adds an optional root `permissions` section, resolves the acting user via
the existing user/role entities, and enforces entity/action role policies in
`dadl-runtime`. The actor is identified by the `X-DADL-Actor` header containing the
UUID of a stored user-entity record; identity issuance/token validation is a later
deployment concern. Models without `permissions` keep the existing open behavior.

## In scope / out of scope

### In scope

- New model types `PermissionsModel`, `EntityPolicyModel`, `PermissionAction`, and
  optional `ApplicationModel.permissions` with deterministic canonical JSON.
- Analyzer validation of `permissions`: required `user_entity`, `role_field`,
  `role_name_field`, `policies`; referenced entity/field existence; reference target
  role entity; string-like role name field; policy entity/action/role validation;
  path-scoped `DADL_INVALID_PERMISSIONS` diagnostics.
- Runtime actor resolution from `X-DADL-Actor` via storage (`user_entity` record ->
  `role_field` reference -> role record `role_name_field`), wildcard `*` support.
- Runtime enforcement mapping: list/read/query -> `read`, create -> `create`,
  patch -> `update`, delete -> `delete`; default deny when permissions are declared.
- Structured errors: 401 `UNAUTHENTICATED` (missing/invalid/unknown actor), 403
  `FORBIDDEN` (no policy or role mismatch); `/health` and `/api/model` remain open.
- Issue Tracker example YAML/JSON with `permissions` (`admin`/`member` policies) and
  documentation of bootstrapping actor records.
- In-memory and PostgreSQL runtime tests covering allowed roles, denied roles, open
  models without permissions, and permission-only model revision.

### Out of scope

- Record-level/field-level row filtering, expression-based policy predicates, and
  query filtering by ownership (follow-up).
- Token/JWT/OIDC issuance, login endpoints, password storage, CORS/TLS.
- Workflows/state transitions (next sequential `add-workflows` change).

## Acceptance criteria

- [ ] `permissions` model section parses, validates, normalizes, and appears in
  canonical JSON; invalid configurations produce path-scoped diagnostics.
- [ ] Models without `permissions` keep existing unauthenticated runtime behavior and
  all existing tests pass.
- [ ] Runtime enforces entity/action policies for all entity endpoints using actor
  resolution from starter/header and role records.
- [ ] Missing/invalid/unknown actor returns 401 `UNAUTHENTICATED`; denied action
  returns 403 `FORBIDDEN`; data remains unchanged on denial.
- [ ] Issue Tracker example declares permissions; tests cover admin/member behavior
  in-memory and against PostgreSQL.
- [ ] Documentation (`docs/language.md`, `docs/runtime.md`, `docs/data-engine.md`,
  README) updated and all workspace/SDD checks pass.

## Capabilities

### New Capabilities

- `dadl-permissions`: permissions authoring/validation and runtime role-based
  authorization semantics.

### Modified Capabilities

- `dadl-language`: optional root `permissions` section allowed.
- `dadl-runtime-api`: structured 401/403 authorization errors and permission checks.

## Assumptions

- Actor header name is fixed as `X-DADL-Actor` carrying a UUID; users/roles remain
  ordinary model entities configured by `permissions`.
- Role names are compared as exact strings from the role record's role-name field;
  `*` matches any authenticated actor with a role.
- Permissions changes alter model content and bump stored revision, but produce no
  entity/field schema changes.
