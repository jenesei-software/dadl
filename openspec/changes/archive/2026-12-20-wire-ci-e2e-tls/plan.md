# Plan

## Approach

1. Edit `.github/workflows/ci.yml` rust job TLS step/cleanup and web job Playwright
   install/e2e.
2. Update docs/roadmap D-04 and X-05 notes.
3. Verify local e2e and TLS test (or document environment), run full repository checks.

## Affected files

- `.github/workflows/ci.yml`
- `docs/roadmap.md`

## Documentation impact

- `docs/roadmap.md`: D-04/X-05 CI wiring completed notes.

## Decisions and alternatives

- Run TLS harness on Ubuntu docker host rather than adding a second service container
  because cert generation uses openssl/docker volume population; script already
  cross-platform with cygpath guard.
- Install Playwright Chromium with deps because default config uses system Chrome on
  dev machines; CI overrides channel via env.

## Compatibility, risks, rollback

- CI-only workflow changes; local commands unchanged.
- Rollback: remove added steps and roadmap note changes.

## Verification

- Inspect workflow YAML; run local `pnpm --dir apps/web-runtime e2e` and TLS test if Docker available; cargo fmt/clippy/test; OpenSpec checks.
