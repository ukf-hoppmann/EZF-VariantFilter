# Interfaces

<!-- Public interfaces only: API, CLI, file formats, hooks, events. -->

Every endpoint answers `500 variant_filter_configuration_invalid` while the required
`annotations.patient_specific` entry of the settings file is missing or unusable; it is not listed
again below. The error handling, the load, and the filter contract have interface docs in
`docs/development/interfaces/`; the other interfaces are described here in full. Endpoints are declared in the plugin manifest
(`src/Api/mod.rs`) and published by the backend below its base path; the
backend adds authentication. All errors are `PluginEndpointError` values with
a status, a stable `code`, a user message, and an optional diagnostic detail.
Failures are named by the shared error enum `VariantFilterError`, and `Api`
translates each entry once to status, code, message, and display hint; see
[error handling](../development/interfaces/error-handling.md).

## Error codes

Every error has a status, a stable `code`, a user message, and a diagnostic detail without patient or
variant data. The UI reacts to the `code`; the message may be reworded. The table lists every code
the plugin sends in answer to a call; the endpoint sections below say which ones an endpoint can
return.

Every error also carries `display_handling`, a hint for the UI on how to show it (contract version 12
of the plugin SDK): `{"severity": "warning", "behavior": "transient"}`, values in snake_case.
`severity` is `info`, `warning`, or `error`. `behavior` is exactly one of `transient` (disappears by
itself), `dismissable` (stays until the user clicks it away), or `permanent` (cannot be clicked
away). The UI decides colors, icons, and duration; it shows its default when the field is missing.
The hint depends only on the `code`, so the endpoint tables below do not repeat it.
Errors that the SDK builds itself (for example `plugin_response_serialization_failed` when a success
response cannot be serialized) carry no hint; the UI shows them with its default.

| Status | Code | Meaning | Display hint (severity / behavior) | Suggested UI reaction |
|---|---|---|---|---|
| 400 | `invalid_snv_request` | Load body is not valid JSON of the expected shape | warning / transient | Programming error; show a generic error |
| 400 | `missing_patient_ids` | Load request names no patient | warning / transient | Ask the user to select a patient |
| 400 | `duplicate_patient_ids` | Load request names a patient twice | warning / transient | Remove the duplicate; programming error if the UI built the list |
| 400 | `analysis_not_of_patient` | A chosen analysis does not belong to its patient | warning / dismissable | Reload the analyses of the patient; the choice is out of date |
| 400 | `analysis_without_snv_data` | A chosen analysis has no SNV data | warning / transient | Choose another analysis; the UI should not offer this one |
| 400 | `invalid_filter_settings` | Filter body is not valid `FilterSettings` JSON | warning / transient | Programming error; show a generic error |
| 400 | `invalid_filter_request` | Settings are invalid or cannot be evaluated (data not loaded, patient not loaded); the detail names the cause | warning / transient | Show the message; the user changes the settings |
| 400 | `invalid_table_query` | Table query cannot be used (base64, JSON, column, expression, sort, rows) | warning / transient | Programming error; show a generic error |
| 403 | `variant_filter_owner_mismatch` | The session holds data of another user | error / dismissable | Treat as a lost session; ask the user to sign in again |
| 404 | `snv_cache_not_found` | Nothing is loaded for the session, or the data expired | warning / transient | Show the empty state; ask the user to load |
| 404 | `plugin_endpoint_not_supported` | The endpoint does not exist | error / dismissable | Programming error |
| 499 | `plugin_cancelled` | The host cancelled the call | info / transient | Ignore if the user cancelled; otherwise retry |
| 503 | `variant_filter_cache_capacity` | All sessions are in use or an entry is too large | warning / transient | Retry later |
| 500 | `variant_filter_load_failed` | The load failed (database, payload, inconsistent data); nothing was replaced | error / dismissable | Show the message; the user may retry |
| 500 | `variant_filter_cache_failed` | The SNV cache failed internally | error / dismissable | Retry; report if it persists |
| 500 | `variant_filter_result_cache_failed` | The filtered-result or table-view cache failed internally | error / dismissable | Retry; report if it persists |
| 500 | `variant_filter_response_serialization_failed` | The answer could not be built | error / dismissable | Retry; report if it persists |
| 500 | `variant_filter_configuration_invalid` | The settings file of the plugin is incomplete; every endpoint answers this way | error / permanent | Show that the system is misconfigured; contact the operator |

Closing a session can also fail in the host (`variant_filter_session_id_missing`,
`variant_filter_session_cache_cleanup_failed`); these are not answers to a UI call.

## Overview

| Interface | Kind | Purpose |
|---|---|---|
| `POST /loadSnvData` | REST endpoint | Load the chosen analysis of each given patient into the session cache |
| `POST /filterSnvData` | REST endpoint | Filter the cached dataset with `FilterSettings` |
| `GET /getSnvState` | REST endpoint | Report what the session holds: the loaded patients, the applied filter, and whether a load is running |
| `GET /getPatientAnalyses` | REST endpoint | List the analyses of one patient (newest first) with pipeline, reference genome, samples, and whether SNV data exist |
| `GET /getSnvColumns` | REST endpoint | Return the columns of the UI table of the loaded data (path, group, label, type) with the load generation |
| `GET /getSnvTable` | REST endpoint | Return one page of the UI table (one row per variant): all loaded variants, or the filtered ones, after the table's own filter and sort |
| `PatientAnalysesSource` | Rust port (`Application::analyses`) | Source of the analyses of a patient; implemented by the Molgen and the demo adapter |
| `SnvLoadSource` | Rust port (`Application::load`) | Check of the chosen (patient, analysis) pairs and source of the raw SNV payload; implemented by the Molgen and the demo adapter |
| `CancellationProbe` | Rust port (`Application::cancellation`) | Asks whether the host cancelled the running call; `Api` adapts the host's token |
| `IPlugin` lifecycle | Plugin contract | `on_load_with_host`, `on_session_closed`, `on_unload` as defined by the SDK |

## POST /loadSnvData

- Purpose: load the SNV data of the chosen analysis of each given patient into the cache of the
  caller's session. A failed load keeps the previously loaded dataset. Response fields, warnings,
  and the atomic publication are defined in the
  [load interface](../development/interfaces/snv-load.md).
- Input: JSON `{ "selections": [{ "patient_id": <uuid>, "analysis_id": <uuid> }, …] }`, not empty,
  each patient once, both ids of a pair required; offer the analyses with `GET /getPatientAnalyses`.
  Other fields (for example the former `patient_ids`) are rejected.
- Output: `200` with `SnvLoadResponse` (load id, generation, patients with the chosen analysis,
  variant count, annotation names, warnings, duration); there is no `status` field. Before
  anything is loaded each pair is checked (the analysis belongs to the patient and has SNV data); a
  faulty pair is a `400`.
- Errors:

| Status | Code | When |
|---|---|---|
| 400 | `invalid_snv_request` | Body is not valid JSON of the expected shape: no `selections`, an unknown field, or a pair without a valid `patient_id` or `analysis_id` |
| 400 | `missing_patient_ids` | `selections` is empty |
| 400 | `duplicate_patient_ids` | `selections` names a patient more than once |
| 400 | `analysis_not_of_patient` | A chosen analysis does not belong to its patient or does not exist (warning / dismissable; wins if several pairs are faulty in different ways); the detail names the pairs by UUIDs |
| 400 | `analysis_without_snv_data` | A chosen analysis has no SNV data (warning / transient); the detail names the pairs by UUIDs |
| 403 | `variant_filter_owner_mismatch` | The session already holds data of another user (or another user is loading in it) |
| 503 | `variant_filter_cache_capacity` | The SNV cache is at capacity |
| 500 | `variant_filter_load_failed` | Database, payload, or other internal load failure, an analysis in the loaded data that belongs to more than one patient (the diagnostic detail names the analysis and its patients), or two different values of a patient-specific annotation at one occurrence (the detail names the occurrence and the annotation); nothing is loaded |
| 500 | `variant_filter_configuration_invalid` | The required entry `annotations.patient_specific` of the settings file is missing or unusable ([configuration](configuration.md)); every endpoint of the plugin answers this way until the file is fixed and the backend restarted |
| 500 | `variant_filter_cache_failed` | The SNV cache failed internally while loading (lock, size estimate) |
| 499 | `plugin_cancelled` | The host cancelled the call before it started or while it was loading; nothing is published |

## POST /filterSnvData

- Purpose: evaluate `FilterSettings` (`src/Domain/SnvFilter.rs`) against
  the cached dataset; active filters are combined with AND. The request
  schema, validation, evaluation order, inheritance (MOI) rules, Stringent
  gate, and derived values (read depth, impact severity) are defined in the
  [filter contract](../development/interfaces/filter-contract.md).
- Input: JSON `FilterSettings`, or `null` as the reset: the applied filter and the filtered
  result of the session are dropped and the table shows all loaded variants again (source `loaded`).
- Output: `200` with `source` (`filtered`; `loaded` after the reset), `kept_variant_count` and `generation` (the load generation of the dataset the result refers to). The response carries no data records; the rows of the result are read with `GET /getSnvTable`.
- Errors: `400 invalid_filter_settings` when the body is not valid
  `FilterSettings` JSON; `400 invalid_filter_request` for invalid or not
  evaluable settings (including filter families whose source data is not
  loaded yet and patients that are not in the cache); `403 variant_filter_owner_mismatch` when the cached
  data belongs to another user; `404 snv_cache_not_found` when nothing is
  cached; `503 variant_filter_cache_capacity` when the result cache is full;
  `500 variant_filter_cache_failed`, `500 variant_filter_result_cache_failed` or
  `500 variant_filter_response_serialization_failed` for internal failures.

## GET /getSnvState

- Purpose: tell the UI what its session holds, so that a reloaded page and every browser tab
  show the same state (the UI keeps no copy). Reading renews the timers of the session and of
  `state` and `raw`; the UI asks only while the data tab is active.
- Input: none. Session and user come from the principal.
- Output: `200` in every case except the owner mismatch. `loading` is always sent.

```json
{ "status": "none", "loading": false }
```

```json
{
  "status": "loaded",
  "loading": false,
  "load_id": "…",
  "generation": 3,
  "patients": [{ "patient_id": "…", "analysis_id": "…", "primary_hospital_id": "15312505", "first_name": "Andrea", "last_name": "Mustermensch" }],
  "variant_count": 12345,
  "annotation_names": ["hugo_symbol", "…"],
  "loaded_at": "2026-11-25T10:15:00Z",
  "warnings": [{ "code": "GENERAL_ANNOTATION_MISMATCH", "patient_id": null, "analysis_id": null, "message": "…" }],
  "filter": { "settings": { "…": "FilterSettings as sent to /filterSnvData" }, "kept_variant_count": 321, "applied_at": "2026-11-25T10:20:00Z" }
}
```

  - `patients` carry the display fields (`primary_hospital_id`, `first_name`, `last_name`) next to
    the ids. The same list is part of the `POST /loadSnvData` response. The fields are read from the
    loaded dataset when the answer is built, so they are the same after a reload of the page and in
    every tab of the session.
  - `status: "none"` means nothing is loaded or the data expired; the other fields are absent.
    A first load that is still running is `status: "none"` with `loading: true`.
  - `loading: true` means a load of this session is in progress. A load ticket older than the
    session timer is dead and is not reported. While a reload runs, the previous dataset is still
    reported as `loaded` with `loading: true`.
  - `filter` is `null` until a filter ran successfully since the last load. A new load resets it;
    a failed filter run does not change it. Patients and warnings are those of the load, so the
    warning about the temporary analysis selection can be shown after a reload.
  - `loaded_at` and `applied_at` are UTC time stamps.
- Errors:

| Status | Code | When |
|---|---|---|
| 403 | `variant_filter_owner_mismatch` | The session holds data or a load of another user; the details name no patient or variant |
| 500 | `variant_filter_cache_failed` | Internal failure |

## GET /getPatientAnalyses

- Purpose: after the UI chose a patient, list the patient's analyses so that one can be chosen for
  loading. Read only: no cache is read or written, nothing has to be loaded, and `session_id` is
  not used.
- Input: query parameter `patient_id=<uuid>`, exactly one patient per call.
- Output: `200` with `patient_id` and `analyses`, newest first by `created_at` (analyses without
  a date last, ties by `analysis_id`). Dates are text as the database delivers them; missing
  values are `null`. A patient without analyses (or an unknown UUID) gives an empty list.

```json
{
  "patient_id": "…",
  "analyses": [{
    "analysis_id": "…",
    "created_at": "2026-11-03T10:12:00",
    "start_of_analysis": "2026-11-01T08:00:00",
    "date_of_report": "2026-11-05T00:00:00",
    "pipeline": { "name": "…", "version": "…" },
    "reference_genome": { "name": "GRCh38" },
    "samples": [{ "sample_id": "…", "sample_type": "…", "tissue_type": "…", "tumor_cell_content": 60 }],
    "has_snv_data": true
  }]
}
```

  - `pipeline` and `reference_genome` are `null` if the analysis has none.
  - `has_snv_data` is true if the analysis has at least one SNV occurrence (same delimitation as
    the load: copy-number variants and fusions do not count).
  - With `data_source.mode = "demo"` the list has one made-up analysis per patient.
  - The plugin does not check which patients the user may see (same as the load).
- Errors:

| Status | Code | When |
|---|---|---|
| 400 | `invalid_patient_id` | `patient_id` is missing, empty, or not a UUID |
| 500 | `variant_filter_analysis_list_failed` | The analyses could not be read (query failure, unreadable result, no database) |
| 499 | `plugin_cancelled` | The host cancelled the call |

## GET /getSnvColumns

- Purpose: give the UI the columns of the table before it asks for the first page (AG Grid needs
  them first). The columns change only with a new load, so the UI asks once per load generation.
  The definition is built when the data is loaded and kept with it; a request only reads it.
- Input: none. Session and user come from the principal.
- Output: `200`.

```json
{ "generation": 3, "columns": [
  { "path": ["variant", "chromosome"], "group": "variant", "label": "chromosome", "type": "text" },
  { "path": ["general", "hugo_symbol"], "group": "general", "label": "hugo_symbol", "type": "text" },
  { "path": ["specific", "<patient uuid>", "zygosity"], "group": "specific", "label": "zygosity",
    "type": "enum", "values": ["het", "hom", "loh", "unk"] } ] }
```

  `path` is unique and is also the name of the column in the table query; `group` is `variant`,
  `general`, or `specific` (the second path member is the patient id); `label` is the annotation
  name; `type` is `number`, `text`, `boolean`, or `enum` (`values` only for `enum`). The order is:
  variant fields, general annotations alphabetically, then each patient's patient-specific
  annotations alphabetically. Details: [table view interface](../development/interfaces/table-view.md).

| Status | Code | When |
|---|---|---|
| 404 | `snv_cache_not_found` | nothing is loaded for the session |
| 403 | `variant_filter_owner_mismatch` | the cached data belongs to another user |
| 499 | `plugin_cancelled` | the host cancelled the call |

## GET /getSnvTable

- Purpose: return one page of the UI table (AG Grid, infinite row model). A row is a variant
  with its general annotations and the patient-specific annotations of every loaded patient. The
  source follows the session: without an applied filter the table shows every loaded variant
  (`loaded`), after `POST /filterSnvData` the variants of the filtered result (`filtered`). The
  table has its own filter and sort on top of that; they only reduce and order the rows and
  never change the source. Details, the table query format, and the columns are in the
  [table view interface](../development/interfaces/table-view.md).
- Input: the query parameter `filter`, the table query as JSON
  `{"tablefilterquery": {"properties": {"sorting", "filtering", "startrow", "endrow"}}}`
  encoded with base64, exactly as `ezf-ui` builds it. A column (`sorting.column`,
  `filtering.columns[].pivot`) is named by its `path` from `GET /getSnvColumns` as a JSON list:
  `["variant", <field>]`, `["general", <annotation>]`, or `["specific", <patient uuid>,
  <annotation>]`; the former keys with `:` are not accepted. Other
  parameters (`table=...`) are ignored. Without a sort the order is chromosome, start position,
  alternate allele, reference allele, variant id.
- Output: `200` with `source` (`loaded` or `filtered`), `total` (rows after the table filter),
  `offset` (index of the first row of the page), `generation` (the load generation of the rows;
  the UI fetches the columns again when it differs from the one of `GET /getSnvColumns`), and
  `rows` (the rows of the page in table order). A row is
  `{ "variant_id", "variant": {chromosome, start_position, end_position, reference_allele,
  alt_allele, variant_type}, "general": {name: [values]}, "specific": {patient_id: {name: value}} }`:
  general annotations once per row as lists (the union if the patients differ), patient-specific
  ones per patient that carries the variant. Values are typed like the column (`number`,
  `boolean`, `enum`, `text`); a value that does not fit its type is written as text and the load
  warns once (`ANNOTATION_VALUE_TYPE_MISMATCH`). A missing annotation is a missing key, not `null`.
  A page past the end has no rows and still reports `total`. There is no separate row-count
  endpoint.
- Errors:

| Status | Code | When |
|---|---|---|
| 400 | `invalid_filter_request` | The filtered result had expired and is built again from the applied settings, and these settings cannot be evaluated any more (for example a patient is no longer loaded) |
| 400 | `invalid_table_query` | `filter` is not valid base64 or JSON of the table query, a column does not exist, an expression or its value does not fit the column, the sort order is not asc/desc, or the rows are not a range |
| 403 | `variant_filter_owner_mismatch` | The cached data belongs to another user |
| 404 | `snv_cache_not_found` | Nothing is cached for the session |
| 503 | `variant_filter_cache_capacity` | The table view cache is full |
| 500 | `variant_filter_cache_failed`, `variant_filter_result_cache_failed` or `variant_filter_response_serialization_failed` | Internal failure |

## SnvLoadSource

- Purpose: port through which the load use case reads the raw SNV payload.
- Calls: `fn check(&self, user_id: &str, selections: &[AnalysisSelection]) -> Result<Vec<SelectionCheck>, VariantFilterError>`
  (one verdict per pair: the analysis belongs to the patient, it has SNV data) and
  `fn load(&self, user_id: &str, selections: &[AnalysisSelection]) -> Result<String, VariantFilterError>`.
- Output: the verdicts, or the JSON payload as text of exactly the chosen analyses.
- Errors: `VariantFilterError::LoadFailed` for every failure (query cannot be
  prepared, host or database failed, no usable payload); the cause is in the
  detail. It maps to `500 variant_filter_load_failed`.
