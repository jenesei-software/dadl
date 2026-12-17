# Plan

## Approach

1. **Model DTOs** (`crates/dadl-model/src/lib.rs`):
   - add `PermissionsModel { user_entity, role_field, role_name_field, policies }`,
     `EntityPolicyModel { actions: BTreeMap<PermissionAction, Vec<String>> }`, and
     `PermissionAction::{Read, Create, Update, Delete}` with lowercase serde;
   - add optional `ApplicationModel.permissions` with serde default/skip none;
   - update test model constructors across workspace (`None`/`Default`).
2. **Analyzer** (`crates/dadl-analyzer/src/lib.rs`):
   - allow optional `permissions` root key;
   - add `validate_permissions` after `validate_entities`: required keys, mapping
     types, entity/field existence, non-computed reference `role_field` whose target
     entity has string-like non-computed `role_name_field`, policy entity/action
     validation, non-empty unique role names;
   - record normalized `PermissionsModel`; emit `DADL_INVALID_PERMISSIONS` at specific
     paths; add unit tests for valid/invalid cases.
3. **Runtime authorization** (`crates/dadl-runtime/src/access.rs`, `error.rs`,
   `api.rs`, `lib.rs`):
   - `Actor { id, role }`; `authorize(runtime, storage, headers, entity, action)`
     returns `Option<Actor>`; absent `permissions` -> `Ok(None)`;
   - resolve `x-dadl-actor` UUID -> user record -> role reference -> role record ->
     role name field; evaluate policy list (exact role or `*`);
   - add `ApiError::unauthenticated` (401) and `forbidden` (403);
   - extract `HeaderMap` in entity handlers; authorize before business operation:
     list/read/query `read`, create `create`, patch `update`, delete `delete`;
     `/health` and `/api/model` remain open.
4. **Issue Tracker permissions**:
   - add `permissions` root block to `examples/issue-tracker/dadl.yaml` and `.json`
     with `admin`/`member` policies for `role`, `user`, `issue` (bootstrap seeded);
   - update CLI example tests only if canonical output expectations need it.
5. **Tests**:
   - analyzer tests: valid permissions normalized; invalid path diagnostics table;
   - runtime in-memory tests: seed role/user records into shared storage, exercise
     admin allowed CRUD/query, member denied delete/role-create (403), missing/invalid
     actor (401), wildcard `*`, open model without permissions, permissions-only model
     revision bump, no mutation on denial;
   - adapt existing Issue Tracker runtime tests/PG test to seed admin/member records and
     send `X-DADL-Actor`, adding 401/403 assertions;
   - PostgreSQL runtime test verifies permissions enforcement with seeded actor records.

## Affected files and modules

- `crates/dadl-model/src/lib.rs`
- `crates/dadl-analyzer/src/lib.rs`
- `crates/dadl-runtime/src/{lib,access,error,api,runtime}.rs`
- `crates/dadl-runtime/tests/runtime_api.rs`, `postgres_runtime.rs`
- `crates/dadl-data/**`, `crates/dadl-data-postgres/**` test constructors (`permissions: None`)
- `examples/issue-tracker/dadl.yaml`, `dadl.json`
- `docs/language.md`, `docs/runtime.md`, `docs/data-engine.md`, `README.md`

## Documentation impact

- `docs/language.md`: document optional root `permissions` section, syntax, validation
  rules, normalized model shape; remove permissions from out-of-scope list.
- `docs/runtime.md`: document `X-DADL-Actor`, role resolution, action mapping, 401/403
  errors, bootstrap guidance, permissions example/commands.
- `docs/data-engine.md` §9: mark permissions implemented and record deferrals.
- `README.md`: update status/roadmap mention and diagram runtime/API policy note if
  useful.

## Decisions and alternatives

- **Trusted actor header** -> v1 keeps runtime free of identity provider dependencies
  and uses stored user/role entities; alternative JWT/OIDC is a larger deployment
  concern deferred to follow-up.
- **Default deny when configured** -> predictable authorization; absent section keeps
  backward compatibility for existing models.
- **Entity/action role policies** -> minimal declarative policies fitting DADL model;
  row-level expressions deferred.
- **Wildcard `*`** -> enables broad authenticated policies without enumerating every
  role; no anonymous wildcard.
- **Zero structural schema change** -> policy changes update active model revision via
  existing schema-plan apply path; tested.

## Compatibility, risks, and rollback

- **Compatibility:** models without `permissions` preserve existing open API behavior;
  canonical JSON only adds optional `permissions` when declared.
- **Risk: authorization bypass** -> every entity handler calls one shared `authorize`
  helper before storage access/mutation; tests cover all endpoints and denial atomicity.
- **Risk: bootstrap deadlock** -> example docs/tests seed actor records directly;
  follow-up may add bootstrap tooling.
- **Rollback:** remove permissions model/analyzer/API checks and example section; no
  storage schema migration is introduced.

## Open assumptions

- `clarify.md` records header trust boundary, default deny, role matching, example
  bootstrap, and deferred row-level filtering.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`
- `cargo test -p dadl-runtime`
- `cargo test -p dadl-analyzer`
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml` and `.json`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
