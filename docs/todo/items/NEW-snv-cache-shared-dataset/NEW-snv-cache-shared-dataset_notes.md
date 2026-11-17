# NEW-snv-cache-shared-dataset — The SNV cache hands out the dataset by shared reference

## State

- Goal/Status: Implemented and verified; waiting for the owner's confirmation. `SnvCacheEntry.dataset` is an `Arc<SnvDataset>`; reading an entry copies a reference. (2026-11-17)
- Next step: Owner confirms; then `NEW-filter-result-ids`. A separate finding about the size estimate at publication is open. (2026-11-17)
- Open:
  - Whether to replace the serialization-based size estimate (computed twice per load, three serializations each) by a cheaper one (2026-11-17)
- Decided:
  - The dataset sits in an `Arc` inside the cache entry; `publish` keeps its signature and wraps the dataset once (2026-11-17)
  - Rule R-CACHE-2 is no longer provisional and names its test (2026-11-17)
- References: Spec NEW-snv-cache-shared-dataset_spec.md; STORY-002 notes (2026-11-17); NEW-filter-result-ids; tests/implementation/unit/snv_cache_sharing.rs

State confirmed after entry 2026-11-17 — Implementation and measurement (0c6b57f6f2af)

## 2026-11-17 — Implementation and measurement

### Discussed

- Sections 1-5 in order. Tests first (`snv_cache_sharing`): two reads share one allocation; the published entry and a later read share it; a reader keeps its data when a newer load is published or the session is cleared; a reader that holds a dataset does not block `current` or `publish` of another thread.
- Verification: `cargo test` passes (254 tests, including the architecture rules); the existing cache and endpoint tests are unchanged.
- Measurement (generated trio data, 29 annotations per occurrence, release build, one machine): reading an entry took 0.25 s and 231 MB at 10,000 index variants and 1.13 s and 963 MB at 50,000 before (a deep copy under the cache lock); after, a read takes under a microsecond and 20 simultaneous readers add 0 MB.
- Finding while reading the cache code: publication estimates the size of an entry with `serialized_footprint()`, which serializes `raw_data`, `variant_map`, and then both together (three JSON serializations of the whole dataset), and the load use case calls it a second time for `cache_size_bytes` of the load response. Measured per call: 1.72 s and 285 MB peak at 10,000 index variants, 9.6 s and 1.33 GB peak at 50,000 (JSON size 261 MB and 1,308 MB). A load therefore spends about twice that on sizing. The estimate is used for the byte budget of the cache (R-CONC-4) and for the load response; a size measure is needed, the serialization is not.

### Decided

- Status set to `Awaiting confirmation`. The size estimate is not changed here.

### Open

- Replace the size estimate: count the size without building JSON (one pass with a counting writer or a structural estimate), compute it once per load, and drop the third serialization.
