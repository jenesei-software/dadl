# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **TLS** -> decision: SecurityOptions add tls_cert_pem/tls_key_pem Option<PathBuf>; Runtime::new validates both-or-neither and parses Identity::from_pkcs8(read cert, read key) -> Config errors; serve reads again, builds TlsAcceptor, wraps listener in TlsListener implementing axum::serve::Listener with async accept (TlsStream<TcpStream>, SocketAddr), on handshake error continue loop; main delegates to dadl_runtime::serve; add tokio-native-tls workspace dep. Test uses embedded self-signed PEM or openssl-generated? Prefer embedded test PEM constants to avoid external tool.
- **Port** -> decision: StoragePort::take_rate_limit(&mut self,bucket:&str,capacity:f64,refill:f64)->Result<Option<bool>,DataError> default Ok(None); export no new types.
- **Postgres** -> decision: BOOTSTRAP table `_dadl.rate_limits(app_id text references applications, bucket_key text, tokens double precision, updated_at timestamptz default now(), primary key(app_id,bucket_key))`; take_rate_limit via client (transaction or checkout): INSERT ... tokens=$3-1 ON CONFLICT DO NOTHING RETURNING TRUE; if none then CTE prev/upd UPDATE tokens=CASE WHEN LEAST(cap, prev+elapsed*rate)>=1 THEN LEAST(...)-1 ELSE LEAST(...) END updated_at=clock_timestamp() RETURNING allowed bool; parse bool; map errors.
- **Runtime middleware** -> decision: SecurityOptions rate_limit_shared bool; Runtime::new validates shared requires rate_limit_rps>0 and storage provider_ids contains storage:postgres; middleware if shared: async lease->take_rate_limit(key,rps,rps) and map Some(true)/Some(false)/None fallback local/Err response; drop lease before next; rate limiter local still constructed.
- **CLI/docs/tests** -> decision: runtime flags --tls-cert/--tls-key env, --rate-limit-shared env; docs runtime flags/TLS/rate limit; Postgres conformance test take_rate_limit + postgres_runtime shared runtime test; TLS test in runtime_api using embedded cert/key + native-tls connector; roadmap R-02 complete.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Multi-instance TLS cert reload/watching | Cert rotation | Restart required for cert changes; future hot reload | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
