## Why

D-01: Runtime currently serializes all request storage work through one global
`Mutex<Box<dyn StoragePort>>`, even though PostgreSQL already uses a connection pool.
Concurrent requests need independent storage sessions to avoid a single bottleneck.

## What Changes

- Extend `StoragePort` with an object-safe default `open_session(&self) ->
  Option<Box<dyn StoragePort>>` returning `None` by default.
- Implement `PostgresStorage::open_session` by cloning shared pool/app/schema/model
  metadata into a fresh session with no active transaction; InMemory keeps default
  `None`.
- Add runtime `StorageLease` helper: lock base storage only long enough to request a
  session; use the session without the global mutex when available, else keep current
  exclusive locked behavior (InMemory).
- Route HTTP handlers (`create`, `read`, `update`, `delete`, `history`, query/list) and
  schema state through the lease so PostgreSQL requests run concurrently in independent
  sessions/transactions while API precedence/transaction semantics remain unchanged.
- Add tests/docs/roadmap update.

## Capabilities

- `dadl-data-port-api` (modified): default `open_session` session factory hook.
- `dadl-runtime-api` (modified/added): concurrent request storage sessions for adapters
  supporting them, preserving exclusive fallback.

## Assumptions

- Sessions share pool/connection manager but have independent transaction state; schema
  migrations still happen once at startup through the base storage.
- InMemoryStorage remains a single-process adapter serialized by the runtime mutex
  (its transaction state is mutable state inside one struct).
- Session open is cheap and non-blocking (clones pool handle/metadata).
