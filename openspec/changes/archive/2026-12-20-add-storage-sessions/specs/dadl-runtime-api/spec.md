## ADDED Requirements

### Requirement: Concurrent request storage sessions

The runtime SHALL acquire storage through a lease: when the adapter's `open_session`
returns a session, request storage work MUST use that independent session without
holding the global storage mutex for the request duration; otherwise it MUST fall back
to the exclusive locked base storage. CRUD/query/transaction semantics and schema-state
reads MUST remain unchanged.

#### Scenario: Concurrent requests run without global mutex serialization

- **WHEN** two requests are handled by a runtime whose adapter provides `open_session`
- **THEN** both leases are acquired independently and each request uses its own session/transaction

#### Scenario: Non-session adapter keeps exclusive transaction safety

- **WHEN** a runtime uses an adapter whose `open_session` returns `None` (for example InMemoryStorage)
- **THEN** requests use the existing locked base storage and all transaction/rollback tests remain valid
