# Plan

## Approach

Implement optional explicit stable ids in the analyzer and normalized Application
Model while keeping existing derived-id behavior unchanged:

1. **Analyzer (`crates/dadl-analyzer/src/lib.rs`)**:
   - allow `id` in entity and field property allowlists;
   - add `validate_optional_id` validating string type and
     `^[a-z][a-z0-9_-]*$` (`DADL_INVALID_TYPE`, `DADL_INVALID_ID`);
   - normalize entity id as `entity:<explicit>` or `entity:<name>` and field id as
     `field:<explicit>` or `field:<entity>.<field>`;
   - track seen normalized entity ids and field ids, reporting `DADL_DUPLICATE_ID`
     at explicit `.id` path or element path for derived collisions.
2. **Examples**:
   - add `examples/stable-ids/dadl.yaml` and `examples/stable-ids/dadl.json` using
     explicit entity/field ids.
3. **Tests**:
   - analyzer tests: explicit ids normalized; omitted ids unchanged; invalid id
     format/type paths; duplicate entity/field id paths (explicit and explicit-vs-
     derived); YAML/JSON equivalent with explicit ids; rename stability using same
     explicit ids on different names.
   - CLI integration tests: check/print-model with `examples/stable-ids/dadl.yaml`
     exposes `entity:...`/`field:...` explicit ids; YAML/JSON print identical models.
4. **Documentation**:
   - `docs/language.md`: entity/field `id` property, format, normalization, default
     derived ids, uniqueness, rename semantics, normalized model example.
   - `docs/diagnostics.md`: add `DADL_INVALID_ID` and `DADL_DUPLICATE_ID`.
   - `docs/data-engine.md` §6/§9: explicit stable ids now supported by language/model;
     physical planner rename execution remains follow-up.

## Affected files and modules

- `crates/dadl-analyzer/src/lib.rs` and its unit tests.
- `crates/dadl-cli/tests/cli.rs`.
- `examples/stable-ids/dadl.yaml`, `examples/stable-ids/dadl.json`.
- `docs/language.md`, `docs/diagnostics.md`, `docs/data-engine.md`.

## Documentation impact

- `docs/language.md`: document optional `id` property and normalized identity rules.
- `docs/diagnostics.md`: add new diagnostic codes and meanings.
- `docs/data-engine.md`: update stable identifier status from limitation to supported
  language/model capability with planner execution still deferred.

## Decisions and alternatives

- **Optional `id` property rather than required ids or lockfile** -> fully backward
  compatible and explicit in authored documents; no hidden generated file.
- **Kind-prefixed normalized ids (`entity:<id>`, `field:<id>`)** -> preserves existing
  model id convention and prevents entity/field namespace collisions; omitted ids
  stay byte-identical to current output.
- **Uniqueness across explicit+derived normalized ids** -> prevents ambiguous schema
  object mapping; collisions fail at analysis time with path-scoped diagnostics.
- **Physical names unchanged** -> explicit ids are logical identity only; namespace
  stays limited to model and schema metadata (`_dadl.schema_objects`).
- **No automatic planner rename yet** -> keeps this change focused on language/model;
  planner diff/rename execution remains a follow-up.

## Compatibility, risks, and rollback

- **Risk: existing models change** -> omitted id path untouched; existing analyzer/CLI
  tests protect byte-identical canonical models.
- **Risk: duplicate id bypasses mapping uniqueness** -> explicit seen-id sets across
  entities and fields with dedicated tests for explicit/explicit and explicit/derived
  collisions.
- **Risk: docs drift from diagnostics** -> update diagnostics table and verify code
  strings in tests.
- **Rollback:** revert analyzer allowlists/id logic, example, tests, and docs; existing
  behavior without `id` unaffected.

## Open assumptions

- References `clarify.md`: planner rename execution and existing-schema migration are
  deferred follow-ups.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` (with `DADL_TEST_DATABASE_URL` for PostgreSQL integration)
- CLI acceptance on `examples/stable-ids/dadl.yaml` and `.json` (`check`, `--print-model`)
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
