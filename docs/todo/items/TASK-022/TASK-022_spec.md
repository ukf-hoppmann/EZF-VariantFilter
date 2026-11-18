# TASK-022 – Spec: lookup data once per dataset

## What and why

The lookup data that a filter request needs does not depend on the filter
values the user changes (thresholds, gene lists). Building it once per cached
dataset avoids repeating the same work on every request.

## Design

- Built when the dataset is loaded: in `publish_loaded` (`Application/load.rs`),
  after `SnvDataset::try_from_raw_data` and before `SnvCacheStore::publish`, outside
  any lock (R-CONC-1). The entry is immutable once published, so a request never
  builds or changes lookup data and concurrent requests need no synchronisation
  (owner decision, 2026-11-18; reverses the earlier "first filter request" design).
  The price is a longer load and some memory for datasets that are never filtered;
  the owner accepts this.
- Kept with the dataset's cache entry and counted in the `CachePolicy` byte budget
  (`estimate_entry_bytes`, see `TASK-024`); removed with the entry (session close,
  unload, eviction). A load whose ticket turns stale is discarded together with its
  lookups (ticket pattern, R-CONC-2).
- The build passes over the variant map and the annotation map are combined where
  possible. `publish_loaded` already computes the distinct annotation names for the
  load response and then drops them; they are kept in the entry instead.
- Open for the plan: whether the lookups live in the dataset type or in their own
  type next to the dataset in the entry (check the layer rules in the architecture).
- Which data is cached follows `TASK-029` and the list in "Structures a request
  rebuilds today" (for example the candidate list, the parent lookup, and the
  occurrence-to-annotation index), not annotation columns that depend on the
  active filters unless the plan shows they are shared.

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

Acceptance: no filter request builds any of these structures (a test counts the
builds), and a request without custom filters does no scan of the annotations.

Once the criteria are verified, R-CACHE-4 loses its "provisional" marker
(completion criterion 7).

## Lookup role of the filtered-result cache

The ids of a filter result are enough to rebuild the complete, fully annotated
set of the surviving variants: the dataset in the SNV cache holds every record,
and the response is read from it by id (`TASK-029`). `TASK-029` already tests
this with the trimmed copy as oracle (the written JSON equals the serialization
of the trimmed copy). No separate test is needed in this task; the lookups
this task adds (occurrence-to-annotation index) are covered by that test, which
must keep passing.

## Extensibility for the UI

Which per-occurrence fields the UI shows is not decided and belongs to a later
task, created when the UI is built. This task keeps the cached lookups general
(by occurrence id), so that adding a field to the response means adding one
lookup to the view and not a new pass over the dataset. What is returned does
not matter now, as long as it is the reduced set.

## Not in scope

Changing filter results, the filtered-result cache, parallelism, choosing the
fields the UI shows.
