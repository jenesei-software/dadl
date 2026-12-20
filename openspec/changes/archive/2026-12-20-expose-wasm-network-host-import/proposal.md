## Why

P-07 residual: external WASM plugins can declare `network` permissions but the host
exposes only env/fs read imports, so plugins cannot perform permission-gated HTTP
requests.

## What Changes

- Add sandboxed WASM host import `dadl.http_get(url_ptr, url_len) -> i64` performing a
  blocking HTTP(S) GET bounded to 16 KiB response bytes with 5s timeouts, returning
  packed `(HOST_OUTPUT_OFFSET, len)` on success and 0 on denied/error.
- Enforce manifest `network` permissions `http:<host|*>` against the URL host before
  any network connection; support http and https via native-tls; reject malformed URLs,
  non-http schemes, oversized bodies, and non-2xx responses (returns 0).
- Add WAT-based tests with a local HTTP fixture for allowed/denied host and request
  count; update plugin authoring/docs/roadmap.

## Capabilities

- `dadl-wasm-plugin-host` (modified): permission-gated network host import.

## Assumptions

- Permission pattern matching is host-only (`http:<host>` exact case-insensitive or
  `http:*`); ports/schemes are not part of the permission string.
- No redirects are followed; only 2xx responses return body bytes; errors/denials are
  represented as `0` (same convention as denied env/fs reads), documented for authors.
