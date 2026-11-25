# NEW-session-state — Spec

Current state of the requirement. Open points are in the notes; they are not decided here.

## What and why

The UI keeps no business state. After a reload and whenever a tab returns to the front it asks the backend for the session's state and shows exactly that. All tabs of a session show the same state. The filter mask is filled from the filter settings applied last, so filter and filtered data never diverge.

## Contract requested by the UI

`GET /getSnvState` (name open), no parameters, session and user as for the other endpoints. Answer `200` in every case:

```json
{
  "status": "loaded",
  "loading": false,
  "load_id": "…",
  "generation": 3,
  "patients": [{ "patient_id": "…", "analysis_id": "…" }],
  "variant_count": 12345,
  "annotation_names": ["hugo_symbol", "…"],
  "loaded_at": "2026-11-25T10:15:00Z",
  "warnings": [{ "code": "TEMPORARY_ANALYSIS_AUTO_SELECTION", "patient_id": "…", "analysis_id": "…", "message": "…" }],
  "filter": {
    "settings": { "…": "FilterSettings as in /filterSnvData" },
    "kept_variant_count": 321,
    "applied_at": "2026-11-25T10:20:00Z"
  }
}
```

Rules:

- Nothing loaded: `{ "status": "none" }`; the other fields are missing or `null`.
- `filter` is `null` until a filter ran successfully since the last load. A new load sets it to `null` (the old settings can name patients that are no longer loaded). A failed filter run does not change it.
- `warnings` as in the load response, so a temporary-analysis warning can be shown after a reload.
- An expired cache (TTL) counts as "nothing loaded".
- Errors: `403 variant_filter_owner_mismatch` if the session holds data of another user; internal errors as for the other endpoints.
- While a load is running: additionally `"loading": true`, if possible without large effort. Whether `loading` is also sent as `false` otherwise is open.

## Current code (facts)

- `Application/cache.rs`: `SnvCacheEntry { session_key, user_id, load_id, generation, patient_ids, dataset, lookups, created_at }`; `SessionState.active_ticket` exists but is not readable from outside; `current()` prunes expired sessions.
- `Application/load.rs::publish_loaded` builds the load response (patients, warnings, annotation names) and does not store patients or warnings.
- `Application/filtered_cache.rs`: `FilteredResultEntry` holds the fingerprint, not the settings; its TTL is 10 minutes, the SNV cache's 30 minutes. `current_for_generation` returns `None` for another generation.
- `Api/mod.rs::owned_snv_entry` turns a missing entry into `SnvCacheNotFound`; the state endpoint needs a variant that accepts "nothing loaded".

## Constraints

R-SEC-3 (session and user must match for both caches), R-SEC-2 (no patient data in diagnostics), R-CONC-1 (no lock across work), R-CACHE-1 and R-CACHE-4 (what the caches may hold; entries are immutable), R-ERR-1 and R-ERR-4 (no new error entry needed), R-API-1 (declare in the manifest only), R-LAYER-3 (response types live in `Domain/SnvLoad.rs` or `SnvFilter.rs`).

## Affected files (expected)

`Api/mod.rs`, `Application/cache.rs`, `Application/load.rs`, `Application/filtered_cache.rs`, `Domain/SnvLoad.rs`, `docs/development/interfaces/snv-load.md`, `docs/techdocs/interfaces.md`, tests under `tests/implementation/`.

## Acceptance

The completion criteria of `NEW-session-state` and its tasks.
