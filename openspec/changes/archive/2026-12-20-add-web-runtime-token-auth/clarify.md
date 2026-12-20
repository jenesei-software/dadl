# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **API** -> decision: `DadlApi` constructor `(baseUrl, getActor, getToken = () => "")`; request builds headers: token trimmed; if token non-empty `Authorization: Bearer ${token}`; else if actor non-empty `X-DADL-Actor = actor`.
- **App** -> decision: initialToken from `?token=` else localStorage `dadl.token`; state token/tokenDraft/tokenRef; api memo uses tokenRef; `applyCredentials` applies both actorDraft/tokenDraft storing/removing `dadl.actor`/`dadl.token`; UI adds label "Bearer token" input (type password, placeholder "DADL token ready") in actor-box before/after actor; single Apply button; view keys include token+actor to remount.
- **Tests** -> decision: extend FakeApi Call with `authorization` captured from `Authorization`/`authorization`; auth accepts `Bearer admin-token` or `X-DADL-Actor admin-uuid`; new test enters token, clicks Apply, asserts localStorage `dadl.token`, query call authorization header, actor null, list renders; existing actor test remains unchanged. Add test with localStorage token preloaded maybe.
- **Docs** -> decision: docs/web-runtime.md credential section update token usage/priority/localStorage note; roadmap R-04 token/login UX done, browser E2E remains.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| OIDC login/refresh UI | R-01 | Token input/storage only; OIDC refresh remains future | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
