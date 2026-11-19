# TASK-023 – Spec: parallel per-variant pass

## What and why

The per-variant filters decide each candidate on its own, so chunks of
candidates can be processed in parallel. `TASK-025` prepares this
(thread-safe traits, chunked pass, result independent of chunk size) but runs
on one thread.

## Design

- Thread count `filter.threads` / `VARIANT_FILTER_FILTER_THREADS` (default 1 =
  the former behavior; missing, empty, invalid, or `0` falls back like the other
  settings), part of `FilterTuning` and of the settings file (`TASK-026`);
  read once when the plugin instance is created and documented in
  `docs/techdocs/configuration.md`. No upper limit other than the number of
  blocks (owner decision 2026-11-18).
- Scoped threads (`std::thread::scope`, no new dependency, no pool); no
  process-wide state (R-CONC-3). The calling thread works too and `threads - 1`
  helpers are started; a helper that cannot start is skipped.
- With more than one thread the candidates of a bundle are collected, cut into
  blocks, and the threads take the next free block. Each block is filtered
  independently; the results are joined in block order so the output, including
  its order, equals the single-thread run.
- Set filters (COMP_HET) run on the joined set after the pass, so no partial
  per-chunk structures exist and none have to be merged.
- Cancellation is checked between chunks once `TASK-016` defines the check
  (not part of this task).

## Not in scope

Parallel load, parallel trimming.
