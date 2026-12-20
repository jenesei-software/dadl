# Tasks

## 1. Implementation

- [x] 1.1 Add `Lockfile`/`LockedPlugin` schema, JSON render/parse, validation/self-hash verification, resolved/model comparison, and default lockfile path helper in `crates/dadl-kernel/src/lockfile.rs`; extend `ResolvedPlugin` metadata and expand kernel lock lines/hash to include platform/ABI/schema and dependency constraints; verification: kernel lockfile tests cover deterministic build/parse/validate/tamper/version/hash behavior.
- [x] 1.2 Add CLI `dadl plugins --model` lock flags (`--lockfile`, `--write-lock`, `--check-lock`/`--frozen`) with file IO and JSON/human output; verification: CLI plugin tests cover write/check/frozen/custom path/missing/invalid/stale/tampered lock.
- [x] 1.3 Add automatic sibling `dadl.lock` verification in CLI `check`/`build`/`dev` and runtime `load_model`, preserving behavior when no lockfile exists; verification: CLI/runtime tests reject stale/tampered sibling lock and accept valid/no-lock models.
- [x] 1.4 Generate checked-in `examples/issue-tracker/dadl.lock` and `examples/website/dadl.lock`, add CI `--frozen` checks, and verify `dadl check`/build examples accept them; verification: frozen commands pass and examples build/check.
- [x] 1.5 Update `docs/backlog.json` P-10 status/notes/snapshot and regenerate EN/RU roadmap pages; update bilingual plugins/plugin-authoring/devtools docs and README lock workflow/CI notes; verification: backlog check, docs inspections, website parity.

## 2. Documentation

- [x] 2.1 Update `docs/en-US/{plugins,plugin-authoring,devtools}.md` and `docs/ru-RU/{plugins,plugin-authoring,devtools}.md` for `dadl.lock` schema, lock hash expansion, CLI flags/frozen/auto-verification, and runtime verification.
- [x] 2.2 Update `README.md` and locale README mirrors with lockfile write/check/frozen commands and CI enforcement.
- [x] 2.3 Update `docs/backlog.json` P-10 done/notes/snapshot and regenerate `docs/en-US/roadmap.md` + `docs/ru-RU/roadmap.md`.

## 3. Verification

- [x] 3.1 Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` with PostgreSQL, `dadl plugins --model examples/... --frozen` for both examples, `node scripts/backlog.mjs check`, `node --test scripts/backlog.test.mjs`, website tests/parity; verification: all pass.
- [x] 3.2 Run `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, `node scripts/sdd-state.mjs check`, and `node scripts/check-change-size.mjs`; verification: all pass.
