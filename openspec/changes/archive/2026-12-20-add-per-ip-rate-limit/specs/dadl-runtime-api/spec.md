## ADDED Requirements

### Requirement: Per-client IP rate limiting mode

The runtime SHALL support `SecurityOptions.rate_limit_per_ip` (`--rate-limit-per-ip`)
using `--rate-limit-rps` as each client bucket rate. When enabled it MUST key buckets by
first `X-Forwarded-For` hop, else `X-Real-IP`, else peer `ConnectInfo` address, else
`global`, maintain bounded/pruned buckets, and reject only clients over their own limit;
when disabled it MUST keep the existing single global bucket.

#### Scenario: Per-IP buckets isolate clients

- **WHEN** per-IP mode is enabled with rate 1 and requests alternate between two client IP headers
- **THEN** each client gets an independent bucket (second request from same IP is 429 while another IP still gets 200) and rate-limited metrics count rejects

#### Scenario: Global mode remains compatible

- **WHEN** per-IP mode is disabled/unset
- **THEN** existing global token-bucket behavior and structured 429 responses remain unchanged
