# Plan

## Approach

1. Add root script `website:build:dadl` and ignore `dist-site/`.
2. Add `.github/workflows/ci.yml` and `.github/workflows/website-pages.yml`.
3. Update README, docs/roadmap.
4. Verify locally `pnpm website:build:dadl` output and full tests/builds.

## Affected files

- `package.json`, `.gitignore`
- `.github/workflows/ci.yml`, `.github/workflows/website-pages.yml` (new)
- `README.md`, `docs/roadmap.md`

## Documentation impact

- `README.md`: document `website:build:dadl`, CI, static artifact/Pages.
- `docs/roadmap.md`: X-05 CI/static deploy done; browser E2E remains.

## Decisions and alternatives

- GitHub Actions with PostgreSQL service keeps existing DB integration tests running.
- Pages workflow manual/main with root/custom-domain caveat; CI uploads artifact for any
  static host.
- Browser E2E suite deferred (no browser runner added in this slice).

## Compatibility, risks, rollback

- Additive scripts/workflows only; ignored `dist-site`.
- Risk: Pages project-subpath absolute links; documented.
- Rollback: remove script/workflows/docs entries.

## Verification

- `pnpm website:build:dadl` output check (`dist-site/index.html`, docs, assets)
- `cargo fmt/clippy/test --workspace` with PostgreSQL; pnpm website test/build/parity
- OpenSpec/SDD checks after verify.md
