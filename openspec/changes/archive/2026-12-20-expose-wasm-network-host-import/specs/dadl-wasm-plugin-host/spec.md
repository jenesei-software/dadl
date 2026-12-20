## ADDED Requirements

### Requirement: Permission-gated WASM HTTP host import

The WASM plugin host SHALL expose `dadl.http_get(url_ptr, url_len) -> i64` performing an
HTTP(S) GET only when manifest `network` permissions include `http:<host>` matching the
URL host or `http:*`. Requests use 5s timeouts, no redirects, and a 16 KiB body bound;
success returns packed `(HOST_OUTPUT_OFFSET, len)` with the 2xx body, otherwise 0.

#### Scenario: Allowed host fetches response

- **WHEN** a WASM plugin declares `network: ["http:127.0.0.1"]` and calls `dadl.http_get` for a local HTTP server returning a JSON response
- **THEN** the host performs the GET, writes response bytes into guest memory, and the plugin render hook succeeds

#### Scenario: Undeclared host is denied before connection

- **WHEN** a plugin without matching network permission calls `dadl.http_get`
- **THEN** the host returns 0 without connecting to the server and the plugin sees no ambient network access
