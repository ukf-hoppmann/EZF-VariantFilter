# Tests

All tests live below `tests/`. Functional tests live in `tests/functional/<function>/`. Older test files still sit directly in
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

## Functional tests

Functional tests belong to the owner. They are not part of `cargo test`
(`test = false` in `Cargo.toml`) and are not evidence for implementation work.
Each one prints its input and a readable result.

Run one (the output needs `--nocapture`; set `NO_COLOR=1` for plain text):

```bash
cargo test --test functional_filters -- --nocapture
```

| Function | Scenario | What it checks |
|---|---|---|
| Filters (`tests/functional/filters/`) | `which_variants_does_my_filter_keep`: family trio (index, father, mother), 10 index variants, filter engine directly | Which variants a `FilterSettings` JSON keeps and which it removes |
| Filters | `which_variants_does_my_filter_keep_through_the_endpoints`: the same family, loaded with `POST /loadSnvData` and filtered with `POST /filterSnvData` (fake host database) | The same result through cache, endpoints, and JSON; fails if it differs from the direct run |

Run one scenario by adding a name part: `cargo test --test functional_filters through -- --nocapture`.

Use: edit the JSON in `tests/functional/filters/ui_filter_settings.rs`
(same shape as the UI sends it, for example `impact_set` from `["LOW"]` to
`["MED"]`) and run the command again. The table shows every variant as kept or
removed. The test data is in `tests/functional/filters/family_dataset.rs`.
Optionally enter the positions you expect in `expected_kept_positions()`;
deviations are marked in the table and fail the test.
