# Interface: SNV load and cache read

<!-- Current state only. -->

## Purpose

`POST /loadSnvData` loads the SNV data of the given patients from MolgenDB in
one atomic step and publishes it as the session's cached dataset;
`GET /getSnvCache` returns that dataset. Owner: `Api` (`src/Api/mod.rs`,
endpoints and mapping), `Application` (`src/Application/load.rs`, the load use
case; `src/Application/cache.rs`, the `SnvCacheStore` port and its in-memory
store), `Domain` (`src/Domain/SnvLoad.rs`, request, response, and ticket
types). Errors are reported through [error handling](error-handling.md); the
endpoint error table is in the [technical interface docs](../../techdocs/interfaces.md).

## Use

### POST /loadSnvData

Request body: one or more unique patient IDs.

```json
{ "patient_ids": ["11111111-1111-1111-1111-111111111111", "22222222-2222-2222-2222-222222222222"] }
```

An empty list or a duplicate ID is rejected (`missing_patient_ids`,
`duplicate_patient_ids`). The request stays open until the database read and
the cache publication are finished. There is no load timeout and no limit on
patients or variants; the only limit is the cache budget
([configuration](../../techdocs/configuration.md)).

Successful response (`SnvLoadResponse`, `200`):

| Field | Meaning |
|---|---|
| `status` | `loaded` or `not_loaded` |
| `load_id` | UUID of this load attempt (`null` if not loaded) |
| `generation` | Session-local number of the published dataset (`null` if not loaded) |
| `patients` | Selected `{patient_id, analysis_id}` per patient (empty if not loaded) |
| `variant_count`, `annotation_names` | Size and annotation names of the dataset |
| `cache_size_bytes` | Serialized size of `raw_data` plus `variant_map`; not allocator or process memory (`null` if not loaded) |
| `duration_ms` | Whole use case: database read, validation, building the lookup data, publication |
| `warnings` | `SnvLoadWarning` list, see below |

Warnings have `code`, `patient_id`, `analysis_id`, and `message`. The message
text is German and for display only; callers use `code`.

### GET /getSnvCache

Returns the session's published dataset without touching the database or
filtering it: `status`, `load_id`, `generation`, `patient_ids`, `created_at`,
`raw_data`, and the derived `variant_map` of the same generation. Without a
published dataset the answer is `404 snv_cache_not_found`. The cache hands out its dataset by shared reference (`SnvCacheEntry.dataset` is an `Arc`), so reading copies no data (R-CACHE-2). This endpoint is
temporary: it serves integration testing and is to be removed once the cache
is verified independently of the filter endpoint.

## Behavior

### Analysis selection (temporary)

The UI sends patients but not analyses. For each patient the reader resolves
all linked analyses and takes the first one by the technical order
`ORDER BY analyses.id` (`sql/snv_loaded.sql`). The order is deterministic but
has no clinical meaning. Every successful load therefore carries one warning
`TEMPORARY_ANALYSIS_AUTO_SELECTION` per patient. This workaround stays until
`TASK-007` replaces it by an explicit patient/analysis selection; the
selection and the warning are removed then. The cache publishes exactly one
analysis per patient, while the raw data model can hold several.

### Missing analysis: a non-load result

If at least one patient has no linked analysis, the whole attempt is aborted:
no partial dataset is published and an existing cache stays unchanged. This is
a domain outcome, not a failure, so the answer is `200` with
`status: "not_loaded"`, no `load_id`, no `generation`, and one warning
`NO_ANALYSIS_FOUND` for each patient without analysis (patients with an
analysis are not listed).

### Atomicity, generations, and reset

- A load is published only after the complete dataset and its variant map are
  validated; `raw_data` and `variant_map` always come from the same load.
- A generation is the session-local, increasing number of successful
  publications: the first is `1`, every newer one replaces the previous
  dataset atomically and increments it.
- Failed, aborted, stale, and `not_loaded` attempts do not change the
  generation or the published dataset.
- A session owns at most one published dataset. It stays valid until a newer
  successful load replaces it, the idle TTL expires, the session is closed, or
  the plugin is unloaded. Clearing a session removes the dataset and its
  counter, so the next successful load starts again at generation `1`.
- `load_id` is a separate UUID per load attempt; load tickets with the
  generation counter protect against stale concurrent loads (R-CONC-2).
- The cache key is the opaque `session_id` of `PluginPrincipal`; data is
  returned only if `user_id` also matches (R-SEC-3).

### Scope

Only SNVs and their dynamic annotations are loaded. CNVs, fusions, other
variant classes, an explicit analysis selection, and several analyses per
patient are outside the current contract.

## Related

- [architecture.md](../architecture.md), rules R-CONC-1, R-CONC-2, R-CONC-4, R-SEC-3
- [error-handling.md](error-handling.md), [filter-contract.md](filter-contract.md) (consumes the cached dataset)
- Tests: `tests/plugin_load.rs`, `tests/snv_load.rs`, `tests/snv_cache.rs`
- Open work: explicit analysis selection `TASK-007`
