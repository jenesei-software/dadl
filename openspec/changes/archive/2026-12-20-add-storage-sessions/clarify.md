# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Port hook** -> decision: add default method to `StoragePort`:
  `fn open_session(&self) -> Option<Box<dyn StoragePort>> { None }` (object-safe, no async needed because session creation just clones pool/metadata). InMemory unchanged. PostgresStorage implements by cloning `pool`/`options`/`app_id`/`schema_name`/`active_model`, `transaction: None`.
- **Runtime lease** -> decision: add `pub(crate) enum StorageLease<'a> { Session(Box<dyn StoragePort>), Exclusive(tokio::sync::MutexGuard<'a, Box<dyn StoragePort>>) }` with `as_port(&mut self) -> &mut dyn StoragePort`; `Runtime::storage_lease(&self) -> StorageLease<'_>` locks base mutex briefly, calls `open_session`, drops guard and returns Session if Some else Exclusive. Update API handlers (`create/read/update/delete/history/execute_query`) to use `let mut lease = runtime.storage_lease().await; let storage = lease.as_port();` and pass `storage` instead of `&mut **guard`. `Runtime::schema_state` can use lease too.
- **Postgres sessions** -> decision: session's `active_model` clone is read-only metadata; runtime uses its own model/computed. Pool clones share connections; each session begins/commits its own transaction. Concurrency limited by pool size (default 8).
- **Tests** -> decision: runtime unit test with fake adapter implementing `open_session` returning Some and holding a barrier: two sequential-lock leases? Better construct fake session; use `tokio::time::timeout` to acquire two leases without dropping first; assert both Session. Also test fallback with InMemoryStorage via existing tests; add Postgres session unit/integration maybe check `open_session` returns Some and can do independent transactions? Add runtime test with fake adapter; existing full workspace tests cover InMemory fallback and Postgres CRUD/transactions.
- **Docs/roadmap** -> decision: update `docs/runtime.md` and `docs/data-engine.md` concurrency notes + roadmap D-01 done; maybe docs/runtime startup/pool section.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Per-request runtime model schema change / hot reload | D-01 only sessions | Out of scope; X-02 | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
