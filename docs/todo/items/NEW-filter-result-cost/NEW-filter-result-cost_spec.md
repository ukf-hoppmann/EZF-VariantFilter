# NEW-filter-result-cost – Spec: cost of building and delivering the filtered result

## What and why

After the filter pass, the plugin turns the surviving occurrence ids into the
response. A measurement on generated trio data after `NEW-filter-projection`
shows that this part is now larger than the filtering itself (see the notes).
Before anything is changed, this task explains what happens, what a change
would gain, and how it would be done.

## What happens today (to be verified and completed in this task)

From reading the code:

0. `SnvCacheStore::current` returns the cache entry by value
   (`state.current.clone()`), so every filter request (and every
   `GET /getSnvCache`) first deep-copies the whole cached `SnvDataset`.
   Measured on generated trio data: 10,000 index variants 0.25 s and 231 MB;
   50,000 index variants 1.13 s and 963 MB, held for the whole request.

1. `trim::trim_to_occurrences` builds a new `SnvRawData` that holds the
   surviving occurrences and every record they reference: variants, analyses,
   sequences, samples, patients, and all annotations of the survivors. Every
   record is cloned (strings included). It also walks every annotation map of
   the dataset and looks each up in an ordered set of the kept ids.
2. `Api::filter_snv_data` clones that `SnvRawData` once more
   (`raw_data.clone()`) into the filtered-result cache entry.
3. It converts the `SnvRawData` into a `serde_json::Value`
   (`FilterResultResponse::raw_data`), a third copy in another form.
4. `PluginEndpointResponse::json` serializes the response to bytes, a fourth
   representation.

So a filter request holds the whole dataset once more, and the survivors up
to four times, and the response always carries the full records of all
survivors. The filtered-result cache keeps a complete copy of the survivors,
although the cached dataset already holds the same records.

## Questions to answer

- What does each step do, and who needs its output (the response, the cache,
  later pagination)?
- How much time and memory does each step cost at 10,000, 50,000, and larger
  index variant counts, and how does it grow with the number of survivors and
  with the number of annotations per variant?
- What would each way of reducing the cost gain, and what would it change for
  the REST response and the filtered-result cache?

## Ways to evaluate (not decided)

- Idea of the owner, likely the largest gain: the filter only decides which
  occurrences survive. The filtered-result cache keeps the surviving occurrence
  ids (and the generation of the dataset they belong to), and the response (or
  a page of it) is read straight from the cached dataset. This needs the SNV
  cache to hand out the dataset by shared reference (`Arc`) instead of a copy.
  To check: invalidation when the dataset is replaced or evicted (the entry
  already stores the load generation), the user and session checks
  (`R-SEC-3`), and the ordering of the rows for pagination.
- Share instead of copy: keep the trimmed data in a shared reference (`Arc`)
  so the cache and the response use the same copy.
- Serialize straight from a borrowed view of the survivors, without the
  intermediate `SnvRawData` and `Value`.
- Store only the surviving occurrence ids in the filtered-result cache and
  build the response (or a page of it) from the cached dataset on demand.
- Cheaper membership test while trimming (a hash set instead of an ordered
  set), and one pass over the annotation maps.
- A page-wise response (`TASK-010`) so a request does not build all survivors.

## Constraints

- No production code changes in this task; the output is the analysis and the
  proposed implementation items.
- The REST response format stays as it is unless the owner decides otherwise.
- Architecture: `R-SEC-3` (cached results only for the owning session and
  user), `R-CONC-1`, and the cache budget (`CachePolicy`).
