# TASK-031 – Notes: Remove the leftovers of the former result path

## State

- Goal/Status: Three leftovers removed (`FilterResultResponse`, `FilterMain::filter_count`, `annotations_for_occurrence`); the endpoint `GET /getSnvCache` stays; tests green; waiting for confirmation.
- Next step: Owner confirms; decide about the other dead-code candidates (see the entry of 2026-11-18).
- Open:
  - Whether `resolve_analysis_selections`, `ResolvedSettings::log_lines`, `VariantFilterPlugin`, and `FilteredResultCacheStore::current_for_generation` go (2026-11-18)
- Decided:
  - `GET /getSnvCache` stays; only the code behind it that is dead goes (2026-11-18)
  - The response shape and the plain annotation interpretation move into the test helpers (2026-11-18)
- References: `tests/helpers/response_shape.rs`; `tests/helpers/annotation_oracle.rs`

State confirmed after entry 2026-11-18 — Scope and result (ca14b99dfacb)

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
