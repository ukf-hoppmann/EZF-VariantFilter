# TASK-022 – Spec: lookup data once per dataset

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
- Which data is cached follows `TASK-027` (for example the
  index candidate list and the parent lookup), not annotation columns that
  depend on the active filters unless the plan shows they are shared.

- An index from an occurrence to its annotation ids is part of the cached data. It
  serves the annotation projection of a filter run (which today needs one pass over
  the whole annotation map) and the response of `TASK-029` (which reads
  the annotations of the surviving occurrences by lookup).

- The distinct annotation names of the dataset are part of the cached data too. The
  validation of custom filters and the load response need them; today the validation
  copies the name of every annotation (2.75 million at 50,000 index variants, 1.25 s)
  into a set to find about 30 names.

## Structures a request rebuilds today

Checked against the code on 2026-11-18. Each one is built on every filter request
and belongs to the dataset's cache entry once this task is done (R-CACHE-4):

- The map from a variant to its simple variant. It is built twice per request: in
  the preparation and in the response writer.
- Three passes over the variant map per request: the occurrence presence, the
  candidate list, and the parent mapping.
- One pass over the whole annotation map for the projection of the filter run, and
  another one for the response. The occurrence-to-annotation index replaces both.
- The validation scan of custom filter columns (`TASK-030`, folded in here): every
  annotation name is copied into a set of about 2.75 million entries at 50,000
  index variants to find about 30 distinct names. The distinct names are cached.

Acceptance: a second filter request on the same dataset builds none of these
structures (a test counts the builds), and a request without custom filters does
no scan of the annotations.

## Not in scope

Changing filter results, the filtered-result cache, parallelism.
