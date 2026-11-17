# NEW-filter-result-ids — Keep the filtered result as surviving occurrence ids and read the response from the cached dataset

## State

- Goal/Status: Implemented and verified; waiting for the owner's confirmation. The filter result is the ordered list of occurrence ids, the filtered-result cache holds only ids, and the response is written from the cached dataset. (2026-11-17)
- Next step: Owner confirms; then `NEW-filter-setup-cache`. The validation scan over all annotations is now a large part of a request (see the last entry). (2026-11-17)
- Open:
  - Whether to remove the scan for known columns in the validation (own small task or part of `NEW-filter-setup-cache`) (2026-11-17)
  - Which derived facts the UI wants per survivor (2026-11-17)
- Decided:
  - Filtered-result cache holds ids, count, generation, fingerprint, owner; no records; checked by an architecture test (R-CACHE-1) (2026-11-17)
  - The response is written from the SNV cache's dataset by lookup of the ids (`FilterResponseView`); `trim` was removed and moved into the test helpers as an oracle (2026-11-17)
  - A result of another generation counts as not found (`current_for_generation`, R-CACHE-3) (2026-11-17)
  - Order of the ids: chromosome (1 to 22, X, Y), start position, occurrence id (2026-11-17)
  - `GET /getSnvCache` is a stopgap and will be removed separately (2026-11-17)
- References: Spec NEW-filter-result-ids_spec.md; NEW-snv-cache-shared-dataset; NEW-filter-setup-cache; TASK-010; docs/development/architecture.md (R-CACHE-1..4)

State confirmed after entry 2026-11-17 — Implementation, measurement, and a correction (28ce18d50028)

## 2026-11-17 — Origin and first findings

### Discussed

- Measurement after `NEW-filter-projection` (generated trio data, 29 annotations per occurrence, release build, one machine): at 50,000 index variants the request took 4.23 s: preparation 1.55 s, filter passes 0.08 s, trimming the result about 2.4 s.
- Memory at 10,000 index variants (resident size relative to before the request): the cached dataset itself about 235 MB; the preparation of a request about 12 MB; the filter passes about 0 MB; the trimmed result about 100 MB (4,250 surviving variants, 127,500 annotation records). The 110 MB seen earlier were therefore almost entirely the result copy, not the preparation.
- The request holds the survivors several times: the trimmed `SnvRawData`, a clone for the filtered-result cache, a `serde_json::Value`, and the serialized bytes (from reading `Api::filter_snv_data`; to be verified by measurement in this task).
- The owner asked for a task about what the step does, what the benefit of a change is, and how to implement it.

### Decided

- Analysis task first; no production change here.

### Open

- Which option to implement.

## 2026-11-17 — Dataset copy and the owner's idea

### Discussed

- The owner asked whether the filter should only produce the set of surviving variants and the response should be read from the cached dataset, and what the trimmed result in the cache is for.
- What the code does: the filter engine returns a trimmed copy of the dataset (`SnvRawData`), and the Api stores a further copy of it in the filtered-result cache. The backlog says the cache holds exactly one successful filter result and is meant for the later pagination (`TASK-010`: "pagination over the existing filtered-result cache"; the contract says pagination must reuse one complete evaluation through a separate, user-scoped cache). No backlog entry decides between storing records and storing ids; the owner's idea (store ids, read from the cached dataset) is not in conflict with it.
- New finding: `SnvCacheStore::current` clones the whole cache entry, dataset included, on every filter request. Measured on generated trio data (29 annotations per occurrence, release build): 10,000 index variants 0.25 s and 231 MB; 50,000 index variants 1.13 s and 963 MB. This was not part of the earlier measurement, which called the filter engine on a dataset reference directly; the cost of a real request is therefore higher than reported on 2026-11-17 for the projection.
- The owner's idea only works if the SNV cache hands the dataset out by shared reference instead of a copy.

### Decided

- The owner's idea is the first option of the analysis; criterion 1 now includes the dataset copy.

### Open

- Which option to implement, after the analysis.

## 2026-11-17 — Decision: ids in the cache, response from the dataset

### Discussed

- The owner: `GET /getSnvCache` is only a stopgap for testing the cache and will be removed. Filtered data should exist only as ids, and the cache serves as a lookup. Is that cheap, can the trimming be saved, or is the lookup in the main cache too expensive? The owner remembered agreeing on this earlier; it is not recorded in the backlog or in the docs (the backlog only says the cache holds one filter result for later pagination), so it never reached the places where it matters. It is now in the architecture rules and in the specs.
- Cost of the lookup: the records are in hash maps by id; a surviving variant needs about 40 lookups (occurrence, variant, simple variant, analysis, sequences, samples, patients, annotations). At 21,000 survivors that is roughly one million hash lookups, far less than copying all records. The one part that scales with the whole dataset is finding the annotations of an occurrence (the map is keyed by annotation first); this needs an occurrence-to-annotation index, which `NEW-filter-setup-cache` builds. Until then one pass over the map without copies.
- Cost of the ids: 16 bytes per surviving occurrence (about 68 KB for 4,250 survivors instead of about 100 MB of copied records), and no time for trimming or for the copy into the cache.
- The trimming can be saved: the response is written by a borrowed view straight from the dataset.
- It requires the SNV cache to hand out the dataset by shared reference; today `current()` deep-copies it under the lock (which also conflicts with R-CONC-1). That is the separate task `NEW-snv-cache-shared-dataset`.
- Validity: the entry stores the load generation already; a result for another generation counts as not found.

### Decided

- Implement as described; the analysis task became this implementation task and was renamed from `NEW-filter-result-cost`. Architecture rules R-CACHE-1..3 added. New prerequisite task `NEW-snv-cache-shared-dataset`.

### Open

- Writer form and row order, in the plan.

## 2026-11-17 — Time and memory trade-off (measurement)

### Discussed

- The owner asked for the trade-off between time and memory, not only memory.
- Measurement on generated trio data (29 annotations per occurrence, filters keep 42 percent of the index variants, release build, one machine, single run per size; JSON size 61 MB at 10,000 and 307 MB at 50,000 index variants). Seconds at 10,000 / 50,000 index variants: copy of the dataset out of the cache 0.25 / 1.13; filter engine 0.25 / 1.49; trimming 0.40 / 2.65; conversion of the trimmed copy to a JSON tree 0.76 / 4.49; tree to bytes 0.25 / 1.65; serialization of the trimmed copy straight to bytes 0.20 / 1.00.
- Delivery by lookup from ids (annotation part only, the other tables were not measured): one pass over the whole annotation map 0.05 / 0.33 s; with an occurrence-to-annotation index: all survivors 0.017 / 0.10 s, one page of 100 rows 0.0003 / 0.0004 s. The index cost 11 MB (10,000) and 56 MB (50,000), about 5 percent of the dataset (235 MB and 970 MB), and 0.04 / 0.29 s to build.
- Memory of the trimmed copy: about 100 MB at 10,000 index variants (4,250 survivors), about 24 KB per survivor, extrapolated to about 500 MB at 50,000; ids: 16 bytes per survivor.
- Reading: the path from a copy takes about 11 s at 50,000 index variants (dataset copy, engine, trimming, tree, bytes; the clone of the trimmed copy into the cache was not measured); the path from ids would take about 3 s (engine, lookup, direct serialization), the last part assumed equal to the measured serialization of the copy. Without the index every page needs the 0.33 s scan, which grows with the dataset; with the index a page is independent of the dataset size.
- The conversion to a JSON tree (`serde_json::to_value`) is the largest single step in the current path and can be avoided independently of the ids.
- Caveat: the generated data keep 42 percent of the variants; with a selective filter the copy and the trimming are small and the dataset copy and the tree conversion dominate. The default budget of the filtered-result cache is 128 MiB, which the copy of the 10,000-variant result (about 100 MB) nearly fills.

### Decided

- No change of the decision; the measurement is recorded.

### Open

- None new.

## 2026-11-17 — Findings while planning the implementation

### Discussed

- The filtered-result cache is written on every filter request but never read: `Api` calls `FilteredResultCacheStore::publish` only (already noted in the notes of `TASK-017`); `current` is used by tests only. Today every request pays a copy of the result and a JSON serialization of it (`estimate_entry_bytes` serializes the result to count its bytes) for a cache nobody reads yet.
- The Api builds the response through `serde_json::to_value` (a JSON tree) and then serializes it again; `PluginEndpointResponse::json` accepts any `Serialize` value, so a borrowed view can be written directly.
- `FilterResultResponse` (Domain) is not referenced by the manifest, only by the response assembly in `Api`.
- Tests that read `run_filter(...).raw_data`: five assertions in `tests/filter/` and two places in the owner-run functional test `functional_filters`; the moi_matrix check only uses the count.
- The size estimate of the SNV cache has its own task `NEW-cache-size-estimate`.

### Decided

- As in the spec; the cache estimate for ids is the number of ids times the size of an id plus the fixed parts, without serialization.

### Open

- None new.

## 2026-11-17 — Implementation, measurement, and a correction

### Discussed

- Sections in order, with the first two swapped (the ordered ids before the writer, so the writer could be compared with the existing trimmed copy): ordered ids (`Chromosome` ordering, `FilterResult.occurrence_ids`); `SurvivorsView` / `FilterResponseView` tested against the trimmed copy as oracle; the filtered-result cache entry as ids with `current_for_generation`; the Api handler writes the response from the view, `trim` removed, five assertions in `tests/filter/` and two places in the owner-run functional test now read ids; rules R-CACHE-1 and R-CACHE-3 name their tests; documentation.
- Verification: `cargo test` passes (273 tests, including the architecture rules); the response through the endpoint equals the oracle on the family data; both owner-run functional tests pass; the `moi_matrix` report is identical to the one before.
- Measurement of a whole request (generated trio data, 29 annotations per occurrence, release build, one machine, best of 2; filter engine, publication in the filtered-result cache, response bytes; before = the state with the shared dataset reference and the trimmed copy): 10,000 index variants 1.81 s and 795 MB peak extra to 0.82 s and 107 MB; 50,000 index variants 12.96 s and 3,893 MB to 5.54 s and 392 MB. The response is the same size (61 MB and 307 MB). The estimate of about 3 s at 50,000 was too optimistic; it assumed only the lookup and the serialization.
- Where the 5.5 s go at 50,000 index variants (measured in pieces): `run_filter` 3.0 s, building the view 1.15 s, writing the bytes 1.3 s. Inside `run_filter`: the scan for known columns in the validation 1.25 s, preparation 1.8 s, the filter pass 0.07 s.
- Correction of an earlier statement: the 2.4 to 2.65 s that were attributed to trimming (notes of 2026-11-17 and the projection task) were the difference between `run_filter` and the engine parts, and therefore contained the validation scan (`known_custom_filter_columns` copies the name of every annotation, 2.75 million, into a set although only 30 names exist, and the set is used only when custom filters are given). Trimming was about 1 s, the scan about 1.25 s. The result of the decision is unaffected, but the order of the remaining costs is: preparation 1.8 s, validation scan 1.25 s, view 1.15 s, writing 1.3 s.

### Decided

- Status set to `Awaiting confirmation`. The validation scan is not changed here.

### Open

- Remove the scan: build the known columns only when custom filters exist and check them by lookup (or cache the distinct annotation names with the dataset, R-CACHE-4); own task or part of `NEW-filter-setup-cache`.
