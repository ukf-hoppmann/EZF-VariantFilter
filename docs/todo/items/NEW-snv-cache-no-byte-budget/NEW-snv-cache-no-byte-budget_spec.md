# NEW-snv-cache-no-byte-budget – Spec: no byte budget for the SNV cache

## What and why

`SnvDataset::serialized_footprint()` serializes the dataset to JSON several times
only to count bytes (1.72 s and 285 MB per call at 10,000 index variants). The size
feeds the cache byte budget and `cache_size_bytes` of the load response. The owner
decided (2026-11-18, see `TASK-024`) to drop both: datasets stay at about 10,000
index variants, a limit is not enforced, and a memory crash is the signal to build
a budget later.

## Changes

- Domain: remove `SnvDataset::serialized_footprint`, `SerializedFootprint` (and its
  re-export), `SnvLookups::estimated_bytes`, and the field `cache_size_bytes` of
  `SnvLoadResponse`.
- Application `cache.rs`: remove `estimate_entry_bytes`, `sizing_failed`,
  `entry_too_large`, `RESIDENT_MEMORY_MULTIPLIER`, `ENTRY_OVERHEAD_BYTES`,
  `DEFAULT_MAX_BYTES`, `resident_bytes`, and the byte logic of `evict_until_room`
  and `publish`. The cache keeps TTL, session count, eviction of idle sessions, and
  protection of in-flight loads.
- `CachePolicy` keeps `max_bytes` for the filtered-result cache (it goes with
  `TASK-029`'s successor work). The SNV cache gets its own `SnvCachePolicy`
  (idle TTL, max sessions) with `from_env`.
- Settings: remove the descriptor `snv_cache.max_bytes`; an old settings file
  only produces the existing "unknown key ... ignored" warning.
- Load: `publish_loaded` logs with `log::info!(target: "VariantFilter", ...)` the
  variant count and the number of sessions, and `log::warn!` when the variant count
  exceeds 10,000 (a constant, not a setting). No patient or variant data in the log
  (R-SEC-2). The dataset is published regardless.
- Architecture: R-CONC-4 (bound by TTL and session count; a byte budget is
  deliberately not enforced) and R-CACHE-4 (lookup data no longer counted in a
  byte budget).
- Docs: `snv-load.md`, `error-handling.md` (`CacheCapacity`), `configuration.md`,
  example config, techdocs `architecture.md`, `README.md`.
- Tests: remove the budget tests (`the_lookups_count_against_the_byte_budget`,
  `entry_larger_than_memory_budget_is_rejected`, the footprint assertions in
  `tests/snv_raw_data.rs`); new test: a load above 10,000 variants is published.

## Constraints

R-CONC-1, R-CACHE-4, R-SEC-2, R-ERR-3. Before 2026-11-24 R-CONC-5 does not block
changes to `Application/load*`.

## Not in scope

The filtered-result cache and its estimate, a per-load size limit, the memory
shape of the dataset, `GET /getSnvCache`.
