# Plan

## Approach

1. **YAML example** (`examples/issue-tracker/dadl.yaml`):
   - add `project` and `comment` entities with fields/computed expressions per clarify;
   - extend `issue` fields with `project`, `priority` default medium, `project_label`;
   - extend permissions policies for project/comment;
   - add views navigation entries and six project/comment pages; extend issue
     list/form/detail with priority/project fields.
2. **JSON example** (`examples/issue-tracker/dadl.json`): mirror every entity,
   field, permission policy, workflow (unchanged), and view page structurally; verify
   `dadl check` on both and `--print-model` canonical equality.
3. **Template**: copy updated example YAML to `templates/issue-tracker/dadl.yaml`;
   remove accidental `templates/issue-tracker/dadl.json`.
4. **Tests updates**:
   - `crates/dadl-cli/tests/cli.rs`: expected `OK: issue-tracker (5 entities)` for
     YAML/JSON;
   - `crates/dadl-cli/tests/devtools_cli.rs`: inspect human/JSON counts/pages, init
     template check;
   - `crates/dadl-runtime/tests/postgres_runtime.rs`: rename added field
     `priority` to `estimate` in modified/failing model replacements/assertions.
   - run full workspace tests with PostgreSQL to confirm existing runtime tests stay
     green with additive example changes.
5. **Docs**:
   - `docs/runtime.md`: Issue Tracker example section permissions/entities lists and
     workflow mention; issue fields/comments/projects.
   - `docs/web-runtime.md`: navigation/walkthrough pages Projects/Comments + new issue
     fields.
   - `docs/studio.md`: template walkthrough counts (5 entities, 6 computed, 13 pages).
   - `docs/devtools.md`: inspect example counts snippets if present.

## Affected files and modules

- `examples/issue-tracker/dadl.yaml`, `examples/issue-tracker/dadl.json`
- `templates/issue-tracker/dadl.yaml`
- `crates/dadl-cli/tests/cli.rs`, `crates/dadl-cli/tests/devtools_cli.rs`
- `crates/dadl-runtime/tests/postgres_runtime.rs`
- `docs/runtime.md`, `docs/web-runtime.md`, `docs/studio.md`, `docs/devtools.md`

## Documentation impact

- `docs/runtime.md`, `docs/web-runtime.md`, `docs/studio.md`, `docs/devtools.md`: update
  Issue Tracker example entities/fields/views/walkthrough counts.

## Decisions and alternatives

- **Additive example changes** -> keeps existing computed expressions/workflow/policy
  behavior and tests stable while completing concept target.
- **Project/Comment direct references** -> models relations via existing reference
  fields; no new language constructs.
- **Separate Projects/Comments pages** -> uses existing view engine; nested comment
  panels deferred.

## Compatibility, risks, and rollback

- **Compatibility:** existing issue workflow/computed `display`/`assignee_label`
  unchanged; legacy permissions retained; new fields optional/defaulted.
- **Risk: test fixture/string manipulation collisions** -> PG runtime test uses
  inserted `estimate` field name instead of new built-in `priority`.
- **Risk: YAML/JSON drift** -> CLI parity test compares canonical models; update both
  carefully.
- **Rollback:** revert example/template/tests/docs; no runtime/data changes.

## Open assumptions

- `clarify.md` records entities/computed/permissions/views/test/doc decisions and
  deferrals.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL`
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml` and `.json`
- `cargo run -p dadl-cli -- inspect examples/issue-tracker/dadl.yaml`
- `pnpm --dir apps/web-runtime test`; `pnpm --dir apps/studio test`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
