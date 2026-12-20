# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Import** -> decision: `linker.func_wrap("dadl","http_get",host_http_get)`; host_http_get reads URL string (max 16KiB via read_guest), parses scheme http/https + host/port/path, checks caller.permissions.network any `http:*` or `http:<host>` case-insensitive; on deny returns 0 before connect; fetch with std TcpStream + native_tls (5s timeouts, response <=16KiB body, no redirects, require 2xx); write_guest body bytes returns packed/0.
- **HTTP parsing** -> decision: send GET HTTP/1.1 Host header Connection: close; read until EOF max 64KiB headers+body; parse status line/headers; support content-length truncation; chunked decode optional simple; non-2xx/errors -> 0.
- **Tests/docs** -> decision: plugin-wasm test local TcpListener serving JSON render response, WAT component imports http_get and returns its result from render; allowed network host renders html, denied host returns 0 -> render error and server request count remains 1/0; docs/plugin-authoring.md + docs/plugins.md host imports update; roadmap P-07 note.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| POST/headers/redirect support | Advanced HTTP plugins | Only GET/no redirects/2xx body; future extension | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
