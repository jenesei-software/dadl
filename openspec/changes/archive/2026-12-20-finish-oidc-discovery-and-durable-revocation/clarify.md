# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Remote fetch** -> decision: add `oidc.rs` HTTP(S) GET via native-tls/std TcpStream (timeouts 5s, max 1MB, redirects up to 3, chunked/content-length); `OidcState` in RuntimeInner caches JWKS JSON + fetched_at under std Mutex; discovery JSON `jwks_uri` used and `issuer` validated against configured `oidc_issuer` if present; source priority file > jwks_url > discovery_url.
- **Config** -> decision: SecurityOptions `oidc_discovery_url`, `oidc_jwks_url`, `oidc_jwks_cache_seconds`; CLI `--oidc-discovery-url`/`--oidc-jwks-url`/`--oidc-jwks-cache-seconds` defaults 300; startup validates URLs scheme/host and requires one source when issuer/audience/URLs configured.
- **Auth flow** -> decision: `authenticate_bearer(runtime, storage, headers).await`; on OIDC URL verification failure force refresh once and retry; token revocation check async checks static/local set, then `storage.is_token_revoked(hash,jti)`; hash = hex sha256(raw token).
- **Storage** -> decision: port default `is_token_revoked -> Ok(false)`, `revoke_token -> Ok(())`; memory State `revoked_tokens: BTreeSet<String>` with keys `h:<hash>`, `j:<jti>`; Postgres BOOTSTRAP adds `_dadl.revoked_tokens(app_id, token_value, revoked_at)` PK(app_id,token_value); Postgres is works in tx or checkout, revoke requires tx.
- **Endpoints** -> decision: refresh/revoke handlers lease storage, check revoked via async helper, wrap storage.revoke_token in begin/commit; refresh rotates old refresh in storage; revoke returns 204.
- **Tests/docs** -> decision: security_api local HTTP OIDC discovery/JWKS cache test with fixed RS256 vector; SharedStorage wrapper delegates revocation methods and test restart revocation; Postgres conformance revocation reconnect test; docs runtime/roadmap.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Hosted IdP authorization-code redirect in web runtime | Browser login UX | Token/refresh input remains; redirect flow tracked under R-04 UI follow-up | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
