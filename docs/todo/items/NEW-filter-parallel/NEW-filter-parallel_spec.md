# NEW-filter-parallel – Spec: parallel per-variant pass

## What and why

The per-variant filters decide each candidate on its own, so chunks of
candidates can be processed in parallel. `NEW-ifilter-refactor` prepares this
(thread-safe traits, chunked pass, result independent of chunk size) but runs
on one thread.

## Design

- Thread count from the environment setting `VARIANT_FILTER_FILTER_THREADS`
  (default 1 = today's behavior), part of `FilterTuning` from
  `NEW-ifilter-refactor`; read once when the plugin instance is created and
  documented in `docs/techdocs/configuration.md`.
- Scoped threads (no new dependency) or a pool owned by the plugin instance;
  no process-wide pool (R-CONC-3).
- Each chunk is filtered independently; the results are concatenated in
  candidate order so the output is deterministic.
- Set filters (COMP_HET) still run on the merged set. Partial per-chunk
  structures (for example gene groups) are merged before the set stage.
- Cancellation is checked between chunks once `TASK-016` defines the check.

## Not in scope

Parallel load, parallel trimming.
