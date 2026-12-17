# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-model/**, crates/dadl-analyzer/**, crates/dadl-runtime/**, docs/language.md, docs/runtime.md, docs/data-engine.md, README.md

Planning fingerprint: `sha256:a03d8fd6ce20326891166c00ab6bb32b7088e1b3388110d63f463bf962d9ead5`

Implementation fingerprint: `sha256:fd98b322cf6f8fe1fefa3c000fbd42e410353afb842ec48dd7568b251b3f5ba1`

## Acceptance criteria

- [x] Policy action mapping `{roles, where?, fields?}` validates with policy expression environment and field rules; legacy role lists still parse/normalize/deserialize - evidence: analyzer `validates_record_and_field_permission_rules` and `rejects_invalid_record_field_permission_rules`; model serde test `permission_action_policies_accept_legacy_and_detailed_forms`; existing legacy permission analyzer/runtime tests pass.
- [x] Runtime record `where` enforcement filters list/query totals/pages and denies read/update/delete by 403 without mutation - evidence: `record_conditions_and_field_masking_apply` asserts member list total=2 (owned only), query sort/limit/offset filtering total=2 and correct second item, admin sees 4, member read/update of others and orphan 403, admin delete succeeds.
- [x] Runtime field rules mask read/list/query/write responses and reject disallowed writes/queries with 403 - evidence: same test asserts status/secret/hidden_label omitted and owner_label retained in create/read/list/update responses; member AND admin query filter/sort on hidden status/secret 403; create/update write of secret/field outside allowlist 403.
- [x] Existing tests remain green; new tests/docs/SDD checks pass - evidence: workspace 150 Rust tests passed (including model 3, analyzer 32, runtime record-field test), web-runtime 7 + Studio 4 passed, fmt/clippy/OpenSpec/sdd-state pass; docs/language permissions section, docs/runtime record/field enforcement, data-engine/README updated.

## OpenSpec scenarios

### dadl-permissions

- [x] Permissions model and validation / Valid permissions declaration - evidence: detailed policy normalization test asserts roles/condition/fields and canonical JSON; legacy policies remain valid.
- [x] Permissions model and validation / Invalid permissions configuration - evidence: existing invalid permission tests plus new rule validation tests assert `DADL_INVALID_PERMISSIONS` paths.
- [x] Policy condition and field list validation / Valid policy condition and field rules - evidence: analyzer valid test compiles `actor.role == "admin" || owner.id == actor.id`, allows read computed field `owner_label`, preserves `roles`/`where`/`fields`.
- [x] Policy condition and field list validation / Invalid policy condition or field rules - evidence: invalid test asserts unknown rule property, invalid where type (`owner.name + 1`), where on create, duplicate/unknown/empty fields, computed write field, empty roles, non-string where.

### dadl-record-field-permissions

- [x] Record-level condition enforcement / List and query filter records before pagination - evidence: runtime test member list/query totals/items; offset/limit slicing after policy filter verified with `note4_id`.
- [x] Record-level condition enforcement / Forbidden record access denied - evidence: member GET/PATCH other's/orphan notes returns 403; update/delete run policy inside transaction; admin delete orphan succeeds.
- [x] Field-level read and write rules / Read response masks fields and computed values - evidence: response assertions omit status/secret/hidden_label, keep title/owner/owner_label; create/update responses masked by read fields.
- [x] Field-level read and write rules / Disallowed writes and query fields rejected - evidence: create/update with secret or disallowed fields 403; query filter status/sort secret 403 for member/admin.
- [x] Field-level read and write rules / Legacy role-list policies keep full access - evidence: existing issue tracker and permission/workflow runtime tests using bare role lists pass unchanged.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 150 tests total
- `cargo test -p dadl-model`: 3 passed
- `cargo test -p dadl-analyzer`: 32 passed
- `cargo test -p dadl-runtime --test record_field_permissions`: 1 passed
- `pnpm --dir apps/web-runtime test`: 7 passed; `pnpm --dir apps/studio test`: 4 passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. List/query record filtering is evaluated in runtime over fetched storage rows (correct totals/pagination); SQL predicate pushdown is deferred as documented in `clarify.md`.

## Residual gaps

- None for this change. SQL-level row predicate pushdown, policy conditions over computed/extra fields, per-field conditional rules, and audit logging remain follow-ups.
