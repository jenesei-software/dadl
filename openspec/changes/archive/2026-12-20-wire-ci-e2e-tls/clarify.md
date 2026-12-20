# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Rust CI** -> decision: after existing workspace tests add step "Run TLS PostgreSQL verify-full test" with bash scripts/postgres-tls.sh up + env exports + cargo test -p dadl-data-postgres --test postgres_pool_tls verify_full_tls_connects_with_ca_and_rejects_untrusted; add separate cleanup step `if: always()` bash scripts/postgres-tls.sh down.
- **Web CI** -> decision: after website tests add `pnpm --dir apps/web-runtime exec playwright install --with-deps chromium` and `pnpm --dir apps/web-runtime e2e` env PLAYWRIGHT_CHANNEL=chromium.
- **Docs/tests** -> decision: update docs/roadmap D-04/X-05 notes; local run e2e + TLS test where docker available (or validate script/test via targeted run).

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| GitHub network access for Playwright browser download | CI e2e setup | Standard runner has internet and apt sudo | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
