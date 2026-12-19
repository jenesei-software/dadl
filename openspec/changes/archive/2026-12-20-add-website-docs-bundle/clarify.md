# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **`docs.source_root`** -> decision: optional non-empty string, model-relative directory path. Validation rejects absolute paths, backslashes, `?`, `#`, `*`, trailing `/`, empty/`.` segments; allows `..` segments to support repository-root docs from `examples/website` (`../..`). Build resolves `source_root` relative to model dir, checks `is_dir` (`DADL_INVALID_DOCS` at `docs.source_root` if missing/not dir), then resolves source literals/patterns relative to that root. Error paths for sources stay `docs.sources.N`.
- **Schema docs/order** -> decision: add `source_root` to allowed docs keys and DocsSpec; parse before/after base_path; update docs plugin test valid config/invalid config with `source_root: /abs` or `../..\\bad`; add source_root build test using temp directories (root/model nested) proving resolution relative to root and missing root error.
- **Example cleanup** -> decision: update `examples/website/dadl.yaml` docs to `source_root: ../..`, remove `examples/website/README.md` and `examples/website/docs/*`; CLI website test iterates repository `docs/*.md` plus README to assert report pages/assets and checks representative content/sidebar links (`language`, `runtime`, `site`, etc.).
- **Docs** -> decision: update `docs/docs-plugin.md` schema with `source_root`, `docs/wordmark-plugin.md` example note full repo docs, `docs/site.md`/`language.md` optional mention, `docs/roadmap.md` remainders, `README.md` website section mention full docs bundle built from example model.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Browser visual/screenshot parity | Pixel parity | Remains follow-up | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
