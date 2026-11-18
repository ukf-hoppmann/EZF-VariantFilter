# TASK-023 — Run the per-variant filter pass on several threads

## State

- Goal/Status: Implemented and verified; waiting for the owner's confirmation. The per-variant pass runs on `filter.threads` scoped threads (default 1); result and order equal the single-thread run. (2026-11-18)
- Next step: Owner confirms; the preparation of the dataset (`PreparedDataset`, about 90% of a request) is the remaining cost, see `TASK-027`. (2026-11-18)
- Open:
  - Cancellation check between blocks waits for `TASK-016` (2026-11-18)
- Decided:
  - Scoped threads, no pool, no new dependency; the calling thread works too (2026-11-18)
  - No upper limit on the thread count other than the number of blocks (owner, 2026-11-18)
  - Setting lives in `FilterTuning` and in the settings file as `filter.threads` (2026-11-18)
  - No merge step for partial results: COMP_HET runs on the joined set (2026-11-18)
- References: Spec TASK-023_spec.md; TASK-025, TASK-026, TASK-016, TASK-027; docs/techdocs/configuration.md; docs/development/interfaces/filter-contract.md

State confirmed after entry 2026-11-18 — Implementation and measurement (2a22fee6268e)

## 2026-11-18 — Implementation and measurement

### Discussed

- Design: with more than one thread the candidates of a bundle are collected, cut into blocks, and taken in turn through an atomic counter; the survivors of each block are joined in block order, so the output order equals the single-thread run. Alternative considered: a pool owned by the plugin instance; rejected because starting a few scoped threads per request costs far less than the filter work and no shared state is needed (R-CONC-3).
- The collected candidates cost a few dozen bytes per index variant only when `threads > 1`; with `1` the lazy pass is unchanged.
- Tests first: the thread-count setting (environment, file, fallback), order equality for block sizes 1 to 4096 and thread counts 1 to 64, exactly-once evaluation, short-circuit within a bundle, a set filter between two bundles, thread-id checks (1 thread stays on the caller; several threads share the blocks; never more than the setting), and the same result on generated trio data in DOM, REC, and COMP_HET (COMP_HET keeps 0 there, so the set stage is covered by the unit tests, not by this data).
- `cargo test` passes without warnings; `moi_matrix` reports no change.
- Benchmark (release, 4 cores, 100,000 index variants, 40 annotations): the per-variant pass took 0.17 s with one thread and 0.07 s with four (measured with temporary timing that was removed). The whole request went from 1.69 s to 1.53 s, because the preparation of the data takes about 1.5 s and runs on one thread.

### Decided

- Status set to `Awaiting confirmation`; the owner confirms.
- Parallel preparation is not part of this task (spec: "Not in scope"); it fits `TASK-027`.

### Open

- Cancellation between blocks, after `TASK-016`.
