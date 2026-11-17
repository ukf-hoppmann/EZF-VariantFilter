# NEW-snv-cache-shared-dataset – Spec: SNV cache hands out the dataset by shared reference

## What and why

`SnvCacheStore::current` returns the cache entry by value (`state.current.clone()`),
so each read deep-copies the whole `SnvDataset` while the cache lock is held. On
generated trio data (29 annotations per occurrence, release build): 10,000 index
variants 0.25 s and 231 MB, 50,000 index variants 1.13 s and 963 MB. The copy is
made for every filter request and every `GET /getSnvCache`. It also holds the lock
across long work (R-CONC-1) and blocks `NEW-filter-result-ids`, which reads the
response from the cached dataset (R-CACHE-2).

## Design

- `SnvCacheEntry` keeps the dataset in an `Arc<SnvDataset>`; `current` clones the
  `Arc` under the lock and releases it. A request works on its own reference, so
  publishing a new load while a request runs does not change the data it reads.
- The dataset is immutable once published (as today); no interior mutability.
- The byte estimate, the generation counter, the ticket pattern (R-CONC-2), and the
  eviction rules do not change. An evicted entry stays alive while a request still
  holds its `Arc`; that is accepted and noted in the docs.
- `publish` takes the dataset by value and wraps it once.

## Unchanged

Responses and behavior of all endpoints; `GET /getSnvCache` is a stopgap that is
removed separately and is not touched here.

## Constraints

R-CACHE-2, R-CONC-1, R-CONC-2, R-ERR-3. After 2026-11-24, R-CONC-5 requires the
owner's clarification before `Api` or `Application/load*` change.

## Not in scope

The filtered-result cache (`NEW-filter-result-ids`), the memory shape of the dataset.
