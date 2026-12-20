## Why

R-03: workflow audit history can be read page-by-page as JSON, but operators need an
exportable format for audits/reporting. Add CSV export on the existing history endpoint.

## What Changes

- Add `format=csv` to `GET /api/entities/{entity}/{id}/history` returning
  `text/csv; charset=utf-8` attachment with header
  `id,entity,record_id,from,to,actor_id,actor_role,occurred_at` and RFC-4180 escaping.
- Preserve JSON pagination default, read-permission/record policy checks, and unknown
  format error (`400 INVALID_QUERY`/invalid format) semantics; add runtime test/docs.

## Capabilities

- `dadl-workflow-audit` (added): CSV audit history export.

## Assumptions

- CSV respects current limit/offset pagination params (default limit 50/offset 0) and
  returns rows oldest-first in same order as JSON items.
- `format` accepts `json` (default) or `csv`; other values return 400 invalid format.
- Retention policy and browser history UI remain separate follow-ups.
