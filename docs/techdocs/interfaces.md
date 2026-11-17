# Interfaces

<!-- Public interfaces only: API, CLI, file formats, hooks, events. -->

The error handling, the load, and the filter contract have interface docs in
`docs/development/interfaces/`; the other interfaces are described here in full. Endpoints are declared in the plugin manifest
(`src/Api/mod.rs`) and published by the backend below its base path; the
backend adds authentication. All errors are `PluginEndpointError` values with
a status, a stable `code`, a user message, and an optional diagnostic detail.
Failures are named by the shared error enum `VariantFilterError`, and `Api`
translates each entry once to status, code, and message; see
[error handling](../development/interfaces/error-handling.md).

## Overview

| Interface | Kind | Purpose |
|---|---|---|
| `POST /loadSnvData` | REST endpoint | Load SNV data of patients into the session cache |
| `GET /getSnvCache` | REST endpoint | Return the session's cached SNV dataset |
| `POST /filterSnvData` | REST endpoint | Filter the cached dataset with `FilterSettings` |
| `SnvLoadSource` | Rust port (`Application::load`) | Source of the raw SNV payload; implemented by the Molgen adapter |
| `IPlugin` lifecycle | Plugin contract | `on_load_with_host`, `on_session_closed`, `on_unload` as defined by the SDK |

## POST /loadSnvData

- Purpose: load the SNV data of the given patients into the cache of the
  caller's session. A failed load keeps the previously loaded dataset. Response fields, warnings,
  and the atomic publication are defined in the
  [load interface](../development/interfaces/snv-load.md).
- Input: JSON `{ "patient_ids": [<uuid>, …] }`, not empty, no duplicates.
- Output: `200` with `SnvLoadResponse` (status, variant count, annotation
  names, warnings, duration). Patients without an analysis give status
  "not loaded" instead of an error.
- Errors:

| Status | Code | When |
|---|---|---|
| 400 | `invalid_snv_request` | Body is not valid JSON of the expected shape |
| 400 | `missing_patient_ids` | `patient_ids` is empty |
| 400 | `duplicate_patient_ids` | `patient_ids` contains duplicates |
| 403 | `variant_filter_owner_mismatch` | The session already holds data of another user (or another user is loading in it) |
| 503 | `variant_filter_cache_capacity` | The SNV cache is at capacity |
| 500 | `variant_filter_load_failed` | Database, payload, or other internal load failure |
| 500 | `variant_filter_cache_failed` | The SNV cache failed internally while loading (lock, size estimate) |
| 499 | `plugin_cancelled` | The host cancelled the call before it started |

## GET /getSnvCache

- Purpose: return the dataset cached for the caller's session.
- Input: none besides the authenticated session.
- Output: `200` with the cached dataset.
- Errors: `403 variant_filter_owner_mismatch` when the cached data belongs to
  another user; `404 snv_cache_not_found` when nothing is cached;
  `500 variant_filter_cache_failed` on an internal cache failure.

## POST /filterSnvData

- Purpose: evaluate `FilterSettings` (`src/Domain/SnvFilter.rs`) against
  the cached dataset; active filters are combined with AND. The request
  schema, validation, evaluation order, inheritance (MOI) rules, Stringent
  gate, and derived values (read depth, impact severity) are defined in the
  [filter contract](../development/interfaces/filter-contract.md).
- Input: JSON `FilterSettings`.
- Output: `200` with `kept_variant_count` and `raw_data` (the records of the surviving variants, in the shape of the unfiltered data). The response is written from the cached dataset and the surviving ids.
- Errors: `400 invalid_filter_settings` when the body is not valid
  `FilterSettings` JSON; `400 invalid_filter_request` for invalid or not
  evaluable settings (including filter families whose source data is not
  loaded yet and patients that are not in the cache); `403 variant_filter_owner_mismatch` when the cached
  data belongs to another user; `404 snv_cache_not_found` when nothing is
  cached; `503 variant_filter_cache_capacity` when the result cache is full;
  `500 variant_filter_result_cache_failed` or
  `500 variant_filter_response_serialization_failed` for internal failures.

## SnvLoadSource

- Purpose: port through which the load use case reads the raw SNV payload.
- Call: `fn load(&self, user_id: &str, patient_ids: &[Uuid]) -> Result<String, VariantFilterError>`.
- Output: the JSON payload as text.
- Errors: `VariantFilterError::LoadFailed` for every failure (query cannot be
  prepared, host or database failed, no usable payload); the cause is in the
  detail. It maps to `500 variant_filter_load_failed`.
