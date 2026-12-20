## ADDED Requirements

### Requirement: Optional shared rate-limit bucket operation

`StoragePort` SHALL expose `take_rate_limit(bucket, capacity, refill_per_second) ->
Result<Option<bool>>` defaulting to `Ok(None)` (unsupported). Pooled/shared adapters
implementing it MUST atomically refill/consume a token bucket, return `Some(true)` when
a token was available, `Some(false)` when denied, and MUST NOT subtract tokens on
denied requests.

#### Scenario: Shared bucket refills and denies without penalty

- **WHEN** callers consume capacity tokens then request again before refill, then wait for refill
- **THEN** immediate extra requests return false without draining the bucket and a later request succeeds after refill
