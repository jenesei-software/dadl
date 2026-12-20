## ADDED Requirements

### Requirement: Optional HTTP TLS termination

Runtime SHALL support `tls_cert_pem` and `tls_key_pem` (CLI `--tls-cert`/
`--tls-key`, env `DADL_TLS_CERT`/`DADL_TLS_KEY`): both must be configured together and
parse as native-tls PKCS#8 identity at startup, otherwise startup fails with config
error. `serve` MUST accept TLS connections on the bound listener using tokio-native-tls
and keep serving if a handshake fails.

#### Scenario: HTTPS runtime serves requests and rejects bad config

- **WHEN** runtime starts with valid cert/key PEM and serves HTTP API over TLS, or starts with only one/invalid PEM
- **THEN** HTTPS requests succeed through TLS listener and bad/missing pair fails startup before serving

### Requirement: Shared storage-backed rate limiter

Runtime SHALL support `rate_limit_shared` (CLI `--rate-limit-shared`, env
`DADL_RATE_LIMIT_SHARED`) requiring positive `rate_limit_rps` and PostgreSQL adapter
provider; when enabled middleware MUST use `StoragePort::take_rate_limit` token bucket
per key via storage lease (shared across runtime instances/app schema), return 429
`RATE_LIMITED` on denial, and fall back to local limiter only when adapter returns
None.

#### Scenario: Two runtime instances share rate limit

- **WHEN** two runtimes share the same PostgreSQL app schema with shared rate limiting rps=1 and a request succeeds on the first
- **THEN** an immediate request on the second returns 429 RATE_LIMITED, and after refill succeeds again
