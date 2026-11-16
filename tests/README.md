# Tests

All tests live below `tests/`. Older test files still sit directly in
`tests/` and in `tests/filter/`; inline `#[cfg(test)]` modules in `src/` are
moved here by TASK-012. New tests go into `tests/implementation/unit/` or
`tests/implementation/integration/` and are registered as `[[test]]` in
`Cargo.toml`.

## Commands

All implementation tests:

```bash
cargo test
```

Architecture rules only (`docs/development/architecture.md`):

```bash
cargo test --test architecture_rules
```

Endpoint tests that need a cache entry of a user call the plugin through
`handle_endpoint` with a fake host database
(`tests/helpers/fake_host.rs`, payload `tests/fixtures/snv_payload_one_patient.json`);
only the database function of the host is replaced.

There are no functional tests yet.
