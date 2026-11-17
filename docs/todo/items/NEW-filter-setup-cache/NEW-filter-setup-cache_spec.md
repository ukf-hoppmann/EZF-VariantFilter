# NEW-filter-setup-cache – Spec: lookup data once per dataset

## What and why

The lookup data that a filter request needs does not depend on the filter
values the user changes (thresholds, gene lists). Building it once per cached
dataset avoids repeating the same work on every request.

## Design

- Built on the first filter request of a dataset (not at publication, so the
  load stays fast and unfiltered datasets cost nothing) and kept with the
  dataset's cache entry.
- Counted in the `CachePolicy` byte budget; removed with the entry (session
  close, unload, eviction).
- Built outside any lock (R-CONC-1); concurrent first requests follow the
  ticket pattern or accept a duplicate build without wrong results
  (R-CONC-2).
- Which data is cached follows `NEW-filter-projection` (for example the
  index candidate list and the parent lookup), not annotation columns that
  depend on the active filters unless the plan shows they are shared.

## Not in scope

Changing filter results, the filtered-result cache, parallelism.
