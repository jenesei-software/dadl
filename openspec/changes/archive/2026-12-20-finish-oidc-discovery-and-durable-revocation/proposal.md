## Why

R-01 remaining gaps: OIDC/JWKS only loaded a local file and revocation was
process-local, so deployments could not use remote discovery/JWKS or share revoked
tokens across runtime restarts/replicas.

## What Changes

- Add remote OIDC discovery/JWKS fetching (HTTP/HTTPS via native-tls) with discovery
  document parsing/issuer validation, JWKS URL support, in-process TTL caching, and
  one forced refresh retry on verification failure/key rotation.
- Add durable storage-backed token revocation to `StoragePort` (default no-op) with
  in-memory transactional storage and PostgreSQL `_dadl.revoked_tokens` persistence;
  runtime checks static/local/storage revocation during auth and persists revoke and
  refresh-rotation denials.
- Add CLI/runtime options (`--oidc-discovery-url`, `--oidc-jwks-url`,
  `--oidc-jwks-cache-seconds`) and validation; tests for HTTP discovery/cache and
  revocation surviving runtime restart/PostgreSQL reconnect; docs/roadmap updates.

## Capabilities

- `dadl-runtime-security` (modified): remote OIDC discovery/JWKS caching and durable
  storage-backed revocation.

## Assumptions

- Remote fetch uses native-tls with blocking std sockets and 5s timeouts; only HTTP/S
  GET JSON, basic redirects, content-length/chunked bodies are needed.
- Cache TTL defaults to 300s (0 disables caching); forced refresh attempts once on
  signature failure to pick up rotated keys.
- Storage adapters not implementing revocation keep backward-compatible no-op
  defaults; real adapters persist keys (`h:<sha256(token)>`, `j:<jti>`) in
  transaction state `_dadl.revoked_tokens`.
