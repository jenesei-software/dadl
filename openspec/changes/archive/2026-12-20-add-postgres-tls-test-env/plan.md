# Plan

## Approach

1. Add `.gitignore` cert dir, `compose.tls.yaml`, `scripts/postgres-tls.sh`.
2. Add env-gated TLS verify-full integration test in postgres_pool_tls.rs.
3. Run script locally and execute test with env vars to verify real TLS.
4. Update docs/data-engine.md, docs/roadmap.md.

## Affected files

- `.gitignore`
- `compose.tls.yaml` (new)
- `scripts/postgres-tls.sh` (new)
- `crates/dadl-data-postgres/tests/postgres_pool_tls.rs`
- `docs/data-engine.md`, `docs/roadmap.md`

## Documentation impact

- `docs/data-engine.md`: TLS test environment usage/cert generation/env vars.
- `docs/roadmap.md`: D-04 done (local/CI reproducible TLS environment and test).

## Decisions and alternatives

- Named Docker volume for certs solves Postgres key ownership/permission checks on
  bind-mount platforms; script copies/chowns into volume.
- Self-signed CA + localhost server cert matches verify-full hostname verification;
  trusted CA passed explicitly; untrusted test proves no fallback.
- Env-gated test avoids requiring Docker for default `cargo test --workspace`.

## Compatibility, risks, rollback

- Additive files/test ignoring env; default tests skip TLS test cleanly.
- Risk: Docker/openssl availability; script clear errors, docs note prerequisites.
- Rollback: remove compose/script/test/docs changes.

## Verification

- Start TLS service via script and run postgres TLS test with env vars
- `cargo fmt/clippy/test --workspace` with PostgreSQL; website tests/build
- OpenSpec/SDD checks after verify.md
