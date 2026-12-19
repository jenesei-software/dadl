# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Config** -> decision: add `SecurityOptions.dev_token: Option<String>`; Runtime::new rejects `Some(empty/whitespace)` with `RuntimeError::Config("dev token must not be empty")` similar token_secret. Runtime binary arg `--dev-token` env `DADL_DEV_TOKEN`; CLI dev reads env `DADL_DEV_TOKEN` filtered non-empty into SecurityOptions.dev_token. Docs describe env/flag.
- **Middleware** -> decision: create dev router in api.rs with routes `/api/dev/templates`, `/api/dev/check`, `/api/dev/graph`, `/api/dev/eval`, layer `middleware::from_fn_with_state(runtime.clone(), crate::security::dev_auth_middleware)`, merge into main router when enabled. Middleware if `dev_token` None -> next; if Some compare `Authorization: Bearer <token>` byte equality constant-time helper (xor accumulate lengths) and return 401 `UNAUTHENTICATED` on mismatch.
- **Tests** -> decision: security_api tests: minimal_runtime with dev_endpoints true + dev_token `Some("dev-secret")`: POST /api/dev/check no auth 401; wrong bearer 401; bearer dev-secret 200 valid response; GET /api/dev/templates bearer 200; minimal with dev_endpoints true no token existing dev_api test still passes; Runtime::new empty token returns Config error.
- **Docs/roadmap** -> decision: update docs/runtime.md dev endpoints section + runtime flags; docs/roadmap X-02 note authenticated dev endpoints done, model watcher/hot reload remains follow-up.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Runtime model watcher/hot reload | Live model changes | Separate X-02 follow-up | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
