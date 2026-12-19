## ADDED Requirements

### Requirement: Optional storage session factory

The `StoragePort` trait SHALL expose an object-safe optional session factory
`open_session(&self) -> Option<Box<dyn StoragePort>>` defaulting to `None`. Adapters
that share an underlying pool MUST return independent transaction-capable session
handles; adapters without session support keep the default and existing behavior.

#### Scenario: Generic StoragePort implementation remains compatible

- **WHEN** a caller writes code generic over `StoragePort` and passes `InMemoryStorage`
- **THEN** all existing operations compile and behave identically, and `open_session()` returns `None`

#### Scenario: Pooled adapter provides independent sessions

- **WHEN** a `PostgresStorage` calls `open_session()`
- **THEN** it receives a new storage handle sharing the pool/app/schema/model metadata with no active transaction and independent transaction lifecycle
