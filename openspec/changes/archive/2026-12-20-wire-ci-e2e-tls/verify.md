# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: .github/workflows/ci.yml, docs/roadmap.md

Planning fingerprint: `sha256:f9175abfeec67fff6a4529710af67eff0acc2cec74a5e3d90bd3d6a3ef0b3961`

Implementation fingerprint: `sha256:cd78fcd3662d1770c7582f0f65b529f11fe8092e1a7d73799f46c70ef4964a95`

## Acceptance criteria

- [x] CI rust job runs `scripts/postgres-tls.sh up`, exports TLS env URL/CA, runs `verify_full_tls_connects_with_ca_and_rejects_untrusted`, and always calls `scripts/postgres-tls.sh down` - evidence: `.github/workflows/ci.yml` steps; local run of same script/up + cargo test + down passed (test ok).
- [x] CI web job installs Playwright Chromium with deps and runs `pnpm --dir apps/web-runtime e2e` with `PLAYWRIGHT_CHANNEL=chromium` - evidence: ci.yml steps; local Playwright e2e passed 1 test.
- [x] Roadmap D-04/X-05 updated to completed CI wiring - evidence: docs/roadmap.md.

## OpenSpec scenarios

### dadl-data-postgres-adapter

- [x] CI TLS verify-full coverage / CI executes TLS test env - evidence: local harness TLS PostgreSQL healthy, verify-full/require/untrusted test passed; workflow wires the same commands + cleanup.

### dadl-web-runtime

- [x] CI browser E2E coverage / CI executes browser E2E suite - evidence: local `pnpm --dir apps/web-runtime exec playwright test` passed `refresh login, history panel, CSV export, and sign out`; workflow installs chromium and runs e2e.

## Checks

- local `bash scripts/postgres-tls.sh up` + TLS verify-full test + down: passed
- `pnpm --dir apps/web-runtime exec playwright test`: 1 passed
- Prior full workspace checks passed for the commit baseline (no source changes in this change): cargo fmt/clippy/test with PostgreSQL env, web/website tests/build
- OpenSpec strict validate change/archive, `check-change-size`, `sdd-state check`: passed

## Specification deviations

- Local Windows teardown warning about shared `dadl_default` network being in use by default compose project; TLS container/volume removed; CI runs TLS compose in isolation so cleanup removes network.

## Residual gaps

- Live-backend browser E2E against PostgreSQL runtime remains optional future expansion.
