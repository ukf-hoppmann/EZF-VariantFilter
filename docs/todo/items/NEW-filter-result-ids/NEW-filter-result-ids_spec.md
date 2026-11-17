# NEW-filter-result-ids – Spec: filtered result as occurrence ids, response from the cached dataset

## What and why

Today a filter run builds a trimmed copy of the dataset (`trim_to_occurrences`),
the Api clones it into the filtered-result cache, converts it to a
`serde_json::Value`, and serializes that. On generated trio data (29 annotations
per occurrence, release build) trimming was about 2.4 s of 4.2 s at 50,000 index
variants and the result copy about 100 MB at 10,000 (see the notes). The cached
dataset already holds the same records.

The filter only has to decide which occurrences survive. The filtered-result
cache keeps these ids and acts as a lookup into the SNV cache's dataset; the
response (later a page, `TASK-010`) is read from the dataset by id. Architecture
rules: R-CACHE-1, R-CACHE-2, R-CACHE-3 (`docs/development/architecture.md`).

## Design

- **Filter result:** `run_filter` returns `FilterResult { occurrence_ids: Vec<Uuid>,
  kept_variant_count }`. The ids are in a defined order for pagination: by
  chromosome, start position, then occurrence id (`Chromosome` gets an ordering in
  declaration order). `trim.rs` is removed.
- **Filtered-result cache entry:** session key, user id, the load generation of the
  dataset, the settings fingerprint, the ordered ids, the count, the creation time.
  No `SnvRawData`. The cache's byte estimate counts the ids.
- **Validity (R-CACHE-3):** a result is used only if its generation equals the
  generation of the SNV cache's current entry of the session; otherwise it counts as
  not found. Owner checks (R-SEC-3) apply to both caches.
- **Response:** a borrowed view of the dataset and the ids (`SurvivorsView`)
  implements `Serialize` and writes the same JSON shape as the serialized
  `SnvRawData` today (same tables, same keys), without an intermediate
  `SnvRawData` or `Value`. `FilterResultResponse` keeps its fields and its schema for
  Swagger. For one occurrence the view looks up: the occurrence, its variant and
  simple variant, its analysis with the sequences, samples, and patients behind it
  (the analyses-to-patients records are few), and its annotations through the
  annotation map. Shared records are written once.
- **Lookup cost:** the lookups by id are hash lookups, about 40 per surviving
  variant, so they are cheap compared with copying. The one part that grows with the
  whole dataset is finding the annotations of an occurrence: the annotation map is
  keyed by annotation first. Until the occurrence-to-annotation index of
  `NEW-filter-setup-cache` exists, the view needs one pass over the annotation map
  (without copies); with the index it is proportional to the survivors (or to the
  page).
- **SNV cache access:** needs the dataset by shared reference
  (`NEW-snv-cache-shared-dataset`); the response is written while the request holds
  that reference, so a concurrent reload cannot change it under the request.

## Unchanged

The REST response shape, the filter semantics, the settings, and the endpoint
errors. `GET /getSnvCache` is a stopgap for tests and will be removed separately; it
is not touched here.

## Constraints

R-CACHE-1..3, R-SEC-3, R-CONC-1, R-ERR-3. After 2026-11-24, R-CONC-5 requires the
owner's clarification before `Application/filter_engine` or `Api` change.

## Not in scope

Pagination itself (`TASK-010`), the occurrence-to-annotation index
(`NEW-filter-setup-cache`), the memory shape of the SNV cache.
