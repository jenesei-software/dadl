# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Root script** -> decision: add `"website:build:dadl": "cargo run -p dadl-cli -- build examples/website/dadl.yaml --out dist-site --format json"` and `.gitignore /dist-site/`.
- **CI workflow** -> decision: `.github/workflows/ci.yml` with `rust` job (actions/checkout@v4, dtolnay/rust-toolchain@stable with rustfmt, clippy, postgres:16-alpine service 5432 env, DADL_TEST_DATABASE_URL, fmt check/clippy/tests), `web` job (rust toolchain + pnpm/action-setup@v4 10.34.9 + actions/setup-node@v4 node 22 cache pnpm + install frozen lockfile + web-runtime/studio/website tests/build + website:parity), `website-artifact` job (needs rust+web, rust toolchain, run `cargo run -p dadl-cli -- build examples/website/dadl.yaml --out dist-site --format json`, upload-artifact@v4 name dadl-website path dist-site).
- **Pages workflow** -> decision: `.github/workflows/website-pages.yml` trigger push main + workflow_dispatch, permissions contents read/pages write/id-token write, concurrency pages, build job checkout+rust toolchain+build dist-site+configure-pages@v5+upload-pages-artifact@v3 path dist-site, deploy job environment github-pages needs build actions/deploy-pages@v4 with page_url. Document absolute-path root/custom-domain caveat; manual workflow dispatch available.
- **Docs/tests** -> decision: update README (scripts/CI), docs/roadmap X-05 note CI/static deploy workflow added, browser E2E remains; verify locally `pnpm website:build:dadl` and parse/inspect YAML perhaps via node yaml parser if available `npx`? Use `node` check file existence; maybe `python -c 'import yaml'` if available; otherwise manual. Add no spec code tests besides script run.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Browser E2E playwright suite | Runtime UI behavior | Follow-up | architect |
| Project-subpath GitHub Pages | Absolute links | Root/custom-domain requirement documented | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
