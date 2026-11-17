# NEW-validation-column-scan – Spec: custom filter columns without scanning every annotation

## What it does today

A `FilterSettings` request can contain custom filters: a comparison on any annotation
column, for example "`score` greater than 10". So that a typo in the column name does not
silently give an empty result, `run_filter_with` checks before filtering that every
custom filter column exists in the loaded dataset; an unknown column is an error
(`UnknownColumn`, `400 invalid_filter_request`). The filter contract also says that the UI
only offers columns the backend names and that the backend still checks them.

For this check `known_custom_filter_columns(&dataset.raw_data)`
(`src/Application/filter_engine/mod.rs`) copies the name of every annotation record of the
dataset into a `BTreeSet<String>`, and `validate_filter_settings` then looks the columns up
in it. The set is only used for custom filters, but it is built on every request.

## Cost (measured)

Generated trio data (29 annotations per occurrence, release build, one machine): at 50,000
index variants there are 2.75 million annotation records but 30 distinct names; the scan takes
1.25 s of a request of about 5.5 s (`run_filter` 3.0 s: scan 1.25 s, preparation 1.8 s,
filter pass 0.07 s). It grows with the dataset and not with the request. The load use case
makes a similar pass for `annotation_names` of the load response.

## Ways to fix it (in the order of effort)

1. Build the set only when the request has custom filters. A request without them pays
   nothing. One condition in `run_filter_with`.
2. Check each custom column by lookup: `raw.annotations.values().any(|annotation|
   annotation.annotation_name == column)`. It stops at the first annotation with that name,
   so a known column is found early; only an unknown column costs a full pass, and that
   request fails anyway. No allocation. `validate_filter_settings` then takes a check
   function (or the already looked up result) instead of a set.
3. Keep the distinct annotation names with the dataset in the cache entry (R-CACHE-4), built
   once per dataset. The validation and the `annotation_names` of the load response use the
   same list. This is part of `NEW-filter-setup-cache`; if that task comes first, this task
   shrinks to using its result.

Recommendation: 1 and 2 now (small, no new state), 3 later with the setup cache.

## Constraints

R-ERR-1 (the error stays `UnknownColumn`), R-ERR-3, R-LAYER-1. After 2026-11-24, R-CONC-5
requires the owner's clarification before `Application/filter_engine` changes.

## Not in scope

The preparation of a request (`NEW-filter-setup-cache`), the size estimate of the cache
(`NEW-cache-size-estimate`), the load response.
