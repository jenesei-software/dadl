## Why

R-02 remaining gaps: rate limiting is process-local and runtime has no built-in
HTTP/TLS termination (expected reverse proxy).

## What Changes

- Add optional HTTP TLS termination (`--tls-cert <pem>`, `--tls-key <pkcs8-pem>` /
  `DADL_TLS_CERT`/`DADL_TLS_KEY`) using native-tls `Identity::from_pkcs8` +
  tokio-native-tls `TlsAcceptor`: `serve` wraps accepted TCP streams in TLS with
  handshake failures isolated per connection; Runtime startup validates both paths
  exist/parse together; `dadl-runtime` main reuses `dadl_runtime::serve`.
- Add advisory shared rate limiter: `StoragePort::take_rate_limit(bucket, capacity,
  refill_per_second) -> Result<Option<bool>>` default `None`; PostgreSQL adapter
  atomically updates `_dadl.rate_limits(app_id, bucket_key, tokens, updated_at)` token
  buckets (no penalty on denied requests); runtime flag `--rate-limit-shared` /
  `DADL_RATE_LIMIT_SHARED` requires rate-limit-rps and PostgreSQL adapter, uses
  storage-backed bucket via async lease in middleware with local fallback when adapter
  returns None.
- Add tests for TLS serving with generated/embedded cert, shared limiter storage
  behavior and two runtime instances sharing PostgreSQL buckets; docs/roadmap updates.

## Capabilities

- `dadl-runtime-security` (modified): TLS termination and shared limiter config.
- `dadl-data-port-api` (modified): optional shared rate-limit bucket operation.
- `dadl-data-postgres-adapter` (modified): `_dadl.rate_limits` table and atomic
  token-bucket update.

## Assumptions

- TLS uses PEM certificate chain + PKCS#8 private key (openssl 3 default output);
  only HTTPS on the bound socket when enabled (no plain HTTP listener).
- Shared limiter keys are per-app bucket strings (`global` or per-IP key) stored in
  `_dadl.rate_limits`; PostgreSQL row updates use clock_timestamp refill and only
  consume a token when >=1 available.
