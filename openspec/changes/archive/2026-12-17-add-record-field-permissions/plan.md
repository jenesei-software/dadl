# Plan

## Approach

1. **Model DTOs** (`crates/dadl-model/src/lib.rs`):
   - add `ActionPolicyModel { roles, condition (serde "where"), fields }` with custom
     `Deserialize` accepting legacy role-list or detailed mapping;
   - change `EntityPolicyModel.actions` to `BTreeMap<PermissionAction,
     ActionPolicyModel>`, keep `allowed_roles`, add `policy(action)`;
   - add serde test for legacy/detailed forms.
2. **Analyzer** (`crates/dadl-analyzer/src/lib.rs`):
   - extend permissions policy parser to accept sequences or mappings `{roles, where,
     fields}`; validate unknown keys, required roles, role lists, `where`/`fields`;
   - add `policy_type_environment(model, entity)` + internal entity map builder:
     non-computed fields, references typed `{id, ...stored target fields}`, `actor
     {id, role}`, `record_id`; validate `where` Boolean; reject on create;
   - validate fields declared/non-empty/unique/computed write rejection;
   - tests valid detailed policy model normalization/canonical JSON and invalid
     paths.
3. **Runtime policy enforcement**:
   - `access.rs`: `Actor { id, role }`, `Authorization { actor, policy, condition }`;
     compile `where` against policy env during authorization; keep token/header auth
     precedence and role check.
   - `policy.rs`: evaluate condition per record; build evaluation context with stored
     fields, async recursive reference objects including `id`/target fields and
     null-shape/cycle guard, `actor` object, `record_id`.
   - `json.rs`: `record_to_json_filtered` masks stored/computed maps by allowed fields.
   - `api.rs`: write field allowlist check for create/update; read field masking for
     read/list/query/create/update responses; query filter/sort field restriction;
     record condition checks in read/update/delete transactions; list/query fetch all
     matching rows + policy filter + slice pagination when condition present.
   - tests `record_field_permissions.rs` with ownership/admin condition, computed
     masking, query filtering/pagination/total, hidden filter/sort, write/create/update
     field denial, record update/delete denial, admin delete.
4. **Docs**:
   - `docs/language.md`: permissions rule syntax, policy env/where/fields, validation.
   - `docs/runtime.md`: record/field enforcement behavior, 403 semantics, query field
     restrictions, legacy compatibility.
   - `docs/data-engine.md` §9 item 5 update; README brief mention.

## Affected files and modules

- `crates/dadl-model/src/lib.rs`
- `crates/dadl-analyzer/src/lib.rs`
- `crates/dadl-runtime/src/{access,policy,json,api,lib}.rs`
- `crates/dadl-runtime/tests/record_field_permissions.rs`
- `docs/language.md`, `docs/runtime.md`, `docs/data-engine.md`, `README.md`

## Documentation impact

- `docs/language.md`: action rule mapping syntax, `where` expression environment,
  `fields` validation.
- `docs/runtime.md`: ownership/record filtering, field masking/write/query rejection,
  403 behavior, legacy role-list compatibility.
- `docs/data-engine.md` §9 status and README mention record/field permissions.

## Decisions and alternatives

- **Expression `where` reuse** -> leverages typed expression engine and existing
  references/computed infrastructure; alternative YAML filter DSL rejected.
- **Reference `id` in policy env** -> enables ownership checks `owner.id == actor.id`
  while preserving nested target field access.
- **Runtime list/query filtering before pagination** -> correct totals/visibility
  without storage API changes; SQL predicate pushdown deferred.
- **Legacy-compatible action model** -> existing examples/persisted models continue
  working; canonical serialization normalized to detailed mapping.

## Compatibility, risks, and rollback

- **Compatibility:** legacy role-list policies deserialize to `ActionPolicyModel`
  without condition/fields, preserving full record/field access; existing tests
  unchanged.
- **Risk: fail-open on policy errors** -> policy eval errors return 403 (fail closed);
  analyzer validates conditions at model load.
- **Risk: performance on list queries** -> fetch-all chunk loop only when condition is
  present; documented as runtime filtering without SQL pushdown.
- **Rollback:** remove action policy detail/condition/fields and runtime filtering;
  legacy behavior restored.

## Open assumptions

- `clarify.md` records rule syntax, expression environment, enforcement semantics,
  performance note, and deferrals.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL`
- `cargo test -p dadl-analyzer`, `cargo test -p dadl-model`,
  `cargo test -p dadl-runtime --test record_field_permissions`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
