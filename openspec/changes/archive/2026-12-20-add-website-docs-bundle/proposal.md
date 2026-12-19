## Why

`examples/website/dadl.yaml` currently documents a small local subset under
`examples/website/docs` because docs sources resolve relative to the model directory
and reject `..`. The website parity target requires the declarative model to bundle the
repository `README.md` and every `docs/*.md` page.

## What Changes

- Add optional `docs.source_root` (model-relative directory; `..` allowed) to the docs
  schema. Sources/patterns resolve relative to that root; missing/non-directory roots
  fail `DADL_INVALID_DOCS` at `docs.source_root` before writes.
- Update `examples/website/dadl.yaml` to use `source_root: ../..` with
  `sources: [README.md, docs/*.md]` and remove the local placeholder docs copies.
- Extend docs/CLI tests to assert all repository docs slugs/pages build and link
  rewriting matches, plus docs/roadmap updates.

## Capabilities

- `dadl-docs-plugin` (modified): `docs.source_root` config/validation/resolution.
- `dadl-wordmark-plugin` (modified): example model bundles repository docs.

## Assumptions

- `source_root` is an explicit trusted-build option for repository layouts; source
  entries themselves remain safe relative paths without `..`.
- Slugs remain lowercased file stems with `README.md` as `overview`; duplicate stems or
  reserved `overview.md` still fail `DADL_INVALID_DOCS`.
