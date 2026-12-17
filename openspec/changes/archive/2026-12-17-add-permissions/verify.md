# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-model/**, crates/dadl-analyzer/**, crates/dadl-runtime/**, crates/dadl-data/**, crates/dadl-data-postgres/**, examples/issue-tracker/**, docs/**, README.md

Planning fingerprint: `sha256:8e273ec8d57bda668c14c07e20c951a2414528d4ac73301ee52e5728eea29719`

Implementation fingerprint: `sha256:af14807aed3047b7affa31e322d66ff13a7edcfb1fab0b13b6d3ce9bd798d22d`

## Acceptance criteria

- [x] `permissions` model section parses, validates, normalizes, and appears in canonical JSON; invalid configurations produce path-scoped diagnostics - evidence: model types `PermissionsModel`/`EntityPolicyModel`/`PermissionAction`; analyzer tests `validates_and_normalizes_permissions`, `rejects_invalid_permissions_references`, `rejects_invalid_permission_policy_entries`; CLI YAML/JSON print-model parity test passes with permissions section.
- [x] Models without `permissions` keep existing unauthenticated runtime behavior and all existing tests pass - evidence: `open_model_without_permissions_requires_no_actor` plus existing custom-model runtime tests call endpoints without actor header; workspace suite passes 120 tests.
- [x] Runtime enforces entity/action policies for all entity endpoints using actor resolution from header and role records - evidence: `permissions_enforce_issue_tracker_roles` covers list/read/query/create/patch/delete; `seeded_issue_tracker` resolves stored admin/member users through role references; PG runtime test exercises admin/member and missing actor.
- [x] Missing/invalid/unknown actor returns 401 `UNAUTHENTICATED`; denied action returns 403 `FORBIDDEN`; data remains unchanged on denial - evidence: permission test asserts absent/malformed/unknown UUID headers 401 and member delete/role-create 403 with role count/issues unchanged; PG test asserts missing header 401 and member delete 403.
- [x] Issue Tracker example declares permissions; tests cover admin/member behavior in-memory and against PostgreSQL - evidence: `examples/issue-tracker/dadl.yaml`/`.json` permissions block; `permissions_enforce_issue_tracker_roles`, lifecycle admin calls, `postgres_issue_tracker_vertical_slice_and_restarts`.
- [x] Documentation (`docs/language.md`, `docs/runtime.md`, `docs/data-engine.md`, README) updated and all workspace/SDD checks pass - evidence: language permissions section/rules, runtime auth/action mapping/error/bootstrap, data-engine status item 5, README status/diagram; fmt/clippy/test/openspec/sdd-state pass.

## OpenSpec scenarios

### dadl-permissions

- [x] Permissions model and validation / Valid permissions declaration - evidence: analyzer `validates_and_normalizes_permissions` asserts normalized fields, policies, and action role lists.
- [x] Permissions model and validation / Invalid permissions configuration - evidence: analyzer invalid-reference and policy-entry tests assert `DADL_INVALID_PERMISSIONS` at `permissions.role_field`, `permissions.role_name_field`, `permissions.user_entity`, policy paths and role indexes.
- [x] Runtime actor authentication and authorization / Allowed role action succeeds - evidence: `permissions_enforce_issue_tracker_roles` member read/create/patch/query and admin delete succeed; `permissions_revision_and_wildcard_policy_apply` viewer read via `*` succeeds.
- [x] Runtime actor authentication and authorization / Missing or unknown actor rejected - evidence: permission test iterates None/bad UUID/unknown UUID and asserts 401 `UNAUTHENTICATED`; PG test asserts 401 with no header.
- [x] Runtime actor authentication and authorization / Forbidden role action rejected - evidence: member delete and role create 403; viewer create denied until policy update; missing `secret` policy 403; data unchanged checks pass.
- [x] Endpoint action mapping and open-model compatibility / Endpoint actions map to policies - evidence: `permissions_enforce_issue_tracker_roles` covers list/read/query/create/patch/delete with member/admin policies.
- [x] Endpoint action mapping and open-model compatibility / Models without permissions remain open - evidence: `open_model_without_permissions_requires_no_actor` creates/lists without header; existing custom-model tests remain green.

### dadl-language

- [x] Document root and versioning / Valid minimal document - evidence: CLI and analyzer valid-document tests pass.
- [x] Document root and versioning / Invalid root structure - evidence: analyzer `rejects_invalid_root` unknown-root tests pass; permissions root key accepted only through validated section.

### dadl-runtime-api

- [x] Authorization error responses / Authentication error shape - evidence: 401 assertions check `{error:{code:"UNAUTHENTICATED",message}}` and unchanged data.
- [x] Authorization error responses / Authorization error shape - evidence: 403 assertions check `{error:{code:"FORBIDDEN",message}}` and unchanged role/issue state.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 120 tests total
- `cargo test -p dadl-analyzer`: 24 passed
- `cargo test -p dadl-runtime` with env: runtime_api 9 passed, postgres_runtime 1 passed
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml` and `.json`: passed; CLI parity tests 11 passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. Permissions v1 is entity/action role-based with trusted `X-DADL-Actor` identity; record-level/field filtering and token authentication are explicitly deferred in `clarify.md`.

## Residual gaps

- None for this change. Record/field-level policy predicates, query pushdown filtering, token/JWT/OIDC auth, CORS/TLS, workflows (next change), and UI/Studio remain follow-ups.
