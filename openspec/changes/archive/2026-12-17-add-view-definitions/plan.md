# Plan

## Approach

1. **Model DTOs** (`crates/dadl-model/src/lib.rs`):
   - add `ViewsModel { default_view: String, navigation: Vec<NavigationItemModel>,
     pages: BTreeMap<String, ViewPageModel> }` serialized with field names `default`,
     `navigation`, `pages`;
   - `ViewPageModel` internally tagged `type` with `Table(TableViewModel)`,
     `Form(FormViewModel)`, `Card(CardViewModel)` variants carrying entity/title/fields
     or columns/filters/actions/submit/cancel;
   - `ViewFieldModel`, `ViewFilterModel`, `ViewFilterOperator`, `ViewActionModel`,
     `ViewActionKind`, `ViewConditionModel`, `ViewConditionOp`, `ViewConditionValue`;
   - add optional `ApplicationModel.views` (`Option<ViewsModel>`, serde default/skip
     none); update workspace constructors with `views: None`.
2. **Analyzer** (`crates/dadl-analyzer/src/lib.rs`):
   - allow optional `views` root key;
   - `validate_views(value, entities)` after entities: root mapping keys
     `default`/`navigation`/`pages`; pages mapping names validated (`^[a-z][a-z0-9_]*$`)
     and non-empty; page validation per type with allowed/unknown property checks,
     existing entity/fields, computed restrictions, labels/titles non-empty;
   - navigation/default page existence; actions validation per kind/target page
     type/entity; filters operator lists/default `[eq,ne]`, stored fields;
   - `visible_when` condition validator with typed literal conversion
     (`ViewConditionValue`) and field/op/value rules;
   - emit `DADL_INVALID_VIEW` with exact paths; return normalized `ViewsModel`; add
     tests for valid normalization and invalid tables/actions/conditions.
3. **Issue Tracker example**:
   - add `views` section to `examples/issue-tracker/dadl.yaml` and `.json` with issue
     table/form/card, user/role tables/forms, navigation, filters, conditional
     column/field/actions; keep YAML/JSON canonical parity.
4. **Tests**:
   - analyzer valid views normalized/canonical JSON assertions;
   - analyzer invalid cases paths for pages/fields/filters/actions/navigation/conditions;
   - CLI example valid + parity tests remain green.

## Affected files and modules

- `crates/dadl-model/src/lib.rs`
- `crates/dadl-analyzer/src/lib.rs`
- `crates/dadl-data/**`, `crates/dadl-data-postgres/**` model constructors (`views: None`)
- `examples/issue-tracker/dadl.yaml`, `dadl.json`
- `docs/language.md`, `docs/runtime.md`, `docs/data-engine.md`, `README.md`

## Documentation impact

- `docs/language.md`: add views section (root shape, pages, fields/forms, filters,
  actions, visible_when, diagnostics) and normalized model bullets; remove views from
  out-of-scope wording.
- `docs/runtime.md`: note `/api/model` exposes `views` consumed by the web runtime.
- `docs/data-engine.md` §9 and `README.md`: status/diagram mention declarative views and
  upcoming web runtime.

## Decisions and alternatives

- **Declarative fixed page types** -> table/form/card map directly to the Stage 8 UI
  requirements and are statically verifiable; arbitrary component trees deferred.
- **Simple condition DSL (`visible_when`)** -> evaluated by the web runtime without
  bundling a JS expression engine; backend remains enforcement point.
- **Normalized operators default** -> deterministic canonical JSON and predictable UI
  filter behavior.
- **Computed fields allowed in display only** -> matches Data Engine rejection of
  computed filters/writes.

## Compatibility, risks, and rollback

- **Compatibility:** `views` optional; existing models/tests unchanged except
  constructors adding `views: None`; Issue Tracker gains views consumed by future UI.
- **Risk: invalid references** -> analyzer validates every entity/field/view/action
  reference with exact paths; tests cover.
- **Risk: YAML/JSON drift** -> example updated together and CLI parity test enforces
  canonical equality.
- **Rollback:** remove views model/analyzer/example section; no storage schema changes.

## Open assumptions

- `clarify.md` records page/action/filter/condition semantics and deferrals.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL`
- `cargo test -p dadl-analyzer`
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml` and `.json`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
