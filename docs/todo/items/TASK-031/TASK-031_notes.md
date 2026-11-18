# TASK-031 – Notes: Remove the leftovers of the former result path

## State

- Goal/Status: Five leftovers removed (`FilterResultResponse`, `FilterMain::filter_count`, `annotations_for_occurrence`, `log_lines`, `VariantFilterPlugin`); the endpoint `GET /getSnvCache` stays; tests green; waiting for confirmation.
- Next step: Owner confirms.
- Open: None.
- Decided:
  - `log_lines` and `VariantFilterPlugin` go too; the settings test now reads `value_lines` (2026-11-18)
  - `resolve_analysis_selections` stays until `TASK-007`, `current_for_generation` stays for `TASK-010` (2026-11-18)
  - `GET /getSnvCache` stays; only the code behind it that is dead goes (2026-11-18)
  - The response shape and the plain annotation interpretation move into the test helpers (2026-11-18)
- References: `tests/helpers/response_shape.rs`; `tests/helpers/annotation_oracle.rs`

State confirmed after entry 2026-11-18 — Two more leftovers (4750a28bb576)

## 2026-11-18 — Scope and result

### Discussed
The task asked to remove `GET /getSnvCache` as a stopgap. The owner wants to
keep the endpoint and remove only the dead code. A scan of the production code
(items without a reference outside tests) found `FilterResultResponse`,
`FilterMain::filter_count`, `annotations_for_occurrence` and, as a consequence,
`SnvModelError::OccurrenceNotFound`, plus four more candidates (see Open).

### Decided
Criterion 1 (remove the endpoint) is dropped; the goal and the criteria are
adjusted. `FilterResultResponse` and the plain annotation interpretation now
live in `tests/helpers/`; `filter_count` and `OccurrenceNotFound` are deleted.
`cargo test` is green, the build has no warnings.

### Open
Four candidates are not removed yet: `resolve_analysis_selections`
(`snvloader.rs`, `#[allow(dead_code)]`, tests only; belongs to `TASK-007`),
`ResolvedSettings::log_lines`, the alias `VariantFilterPlugin`, and
`FilteredResultCacheStore::current_for_generation` (implements R-CACHE-3, needed
by `TASK-010`).

## 2026-11-18 — Two more leftovers

### Discussed
Open from 2026-11-18 (four candidates) resolved: `ResolvedSettings::log_lines`
duplicated what `lib.rs` logs through `value_lines` and the warnings; the alias
`VariantFilterPlugin` was used nowhere.

### Decided
Both are removed (owner decision). The test of the log lines keeps its
coverage and reads `value_lines`. `resolve_analysis_selections` stays until
`TASK-007` and `FilteredResultCacheStore::current_for_generation` stays for
`TASK-010` (R-CACHE-3). Criteria extended by item 4. `cargo test` is green.

### Open
None.
