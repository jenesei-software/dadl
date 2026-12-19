# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Devtools API** -> decision: add `crates/dadl-devtools/src/plugin_scaffold.rs` with `ScaffoldFile { path, bytes }`, `plugin_scaffold_files(id) -> Result<Vec<ScaffoldFile>, String>`, `write_plugin_scaffold(dir, id) -> Result<Vec<String>, String>`, `build_plugin_wat(dir) -> Result<PluginBuildReport, String>`. Add devtools deps `dadl-kernel` (for sha256_integrity) and `wat`; CLI uses these APIs.
- **Scaffold contents** -> decision: fixed section `example`, component `example_widget`; WAT data at offsets 40960 (validate `{"diagnostics":[]}`) and 41100 (render JSON `{"handled":true,"html":"<div class=\"example-widget\">Rendered by wasm plugin</div>","head_html":"<style>.example-widget{padding:1rem;border:1px solid #7cc2f5;border-radius:8px}</style>","assets":[]}`) with packed `(ptr<<32)|len` i64 constants; manifest pretty JSON with id/version `0.1.0`/dadl `^0.1`/description/sections/components/entry `plugin.wasm`/integrity computed; model.yaml enables plugin + `@dadl/preset-site`, declares `example: {enabled: true}` and site page with `component: example_widget` at `/`; README commands.
- **CLI commands** -> decision: add nested `Commands::Plugin { command: PluginCommands }` with `Init { directory: PathBuf, #[arg(long, default_value="@acme/plugin-example")] id: String }` and `Build { directory: PathBuf }`; init checks non-dir/existing target files before writes, creates dir, writes all files; build reads `plugin.wat`/`manifest.json`, parses manifest object, resolves safe relative `entry` default `plugin.wasm`, compiles wat via `wat::parse_str`, writes artifact, updates `integrity`, writes manifest pretty + newline.
- **Docs** -> decision: new `docs/plugin-authoring.md` with full guide; update `docs/plugins.md` status/link, `docs/devtools.md` plugin commands, `README.md` docs list + authoring quickstart, `docs/roadmap.md` P-08 Done and next steps.
- **Tests** -> decision: devtools unit test for scaffold files/integrity; CLI `devtools_cli` test `plugin_init_scaffolds_external_wasm_plugin` covering init files, plugins list, check, build component HTML/head, plugin build refreshing integrity after tamper, overwrite refusal, missing wat error.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Rust-to-WASM build tooling in scaffold | User may prefer Rust source | WAT scaffold + guide documents `wat`/Rust wasm target | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
