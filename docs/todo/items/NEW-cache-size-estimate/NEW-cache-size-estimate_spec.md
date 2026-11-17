# NEW-cache-size-estimate – Spec: size of a cache entry without building JSON

## What and why

The SNV cache has a byte budget (R-CONC-4) and the load response reports
`cache_size_bytes`. Both use `SnvDataset::serialized_footprint()`, which
serializes `raw_data`, `variant_map`, and then both together to JSON bytes and
only keeps the lengths. `Application/load.rs` calls it for the response and
`InMemorySnvCache::publish` calls it again for the budget. Measured on generated
trio data (release build): per call 1.72 s and 285 MB peak at 10,000 index
variants, 9.6 s and 1.33 GB peak at 50,000 (JSON size 261 MB and 1,308 MB). The
size is needed; the JSON text is not.

## Design (to be fixed in the plan)

- Count the serialized size in one pass with a writer that only counts bytes
  (`serde_json::to_writer` into a counter), which gives the same number as today
  without the allocation, or a structural estimate (string lengths plus a fixed
  size per record), which is cheaper but changes the number. The owner decides if
  the meaning of `cache_size_bytes` may change.
- Drop the serialization of `raw_data` and `variant_map` together: it equals the
  sum of both parts plus a few bytes.
- Compute once per load: the value is carried from the load use case to the cache
  publication (or the cache returns it with the entry), so the response and the
  budget use the same number.
- The multiplier from serialized size to resident memory
  (`RESIDENT_MEMORY_MULTIPLIER`, 2) stays unless the measurement shows it is wrong;
  generated data had a resident size close to the JSON size (235 MB resident for
  261 MB JSON at 10,000 index variants).

## Constraints

R-CONC-1 (no long work under a lock: the estimate is computed before the lock),
R-CONC-4, R-ERR-3. After 2026-11-24, R-CONC-5 requires the owner's clarification
before `Application/load*` changes.

## Not in scope

The filtered-result cache (its estimate disappears with `NEW-filter-result-ids`),
the memory shape of the dataset, `GET /getSnvCache`.
