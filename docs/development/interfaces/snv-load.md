# Interface: SNV load

<!-- Current state only. -->

## Purpose

`POST /loadSnvData` loads the SNV data of the chosen analysis of each given patient from MolgenDB in
one atomic step and publishes it as the session's cached dataset. Owner: `Api` (`src/Api/mod.rs`,
endpoints and mapping), `Application` (`src/Application/load.rs`, the load use
case; `src/Application/cache.rs`, the `SnvCacheEntry` and the `SnvCacheStore` port; its
implementation is the `raw` access of the session cache in `src/Application/session_cache/`), `Domain` (`src/Domain/SnvLoad.rs`, request, response, ticket, and
`LoadFacts`, and `LoadedPatient` types). Errors are reported through [error handling](error-handling.md); the
endpoint error table is in the [technical interface docs](../../techdocs/interfaces.md).

## Use

### POST /loadSnvData

Request body: `selections`, one or more pairs of `patient_id` and `analysis_id`
(both required UUIDs, each patient once). The analyses to offer come from
`GET /getPatientAnalyses`. The order of the pairs is the order of the patients.

```json
{ "selections": [
    { "patient_id": "11111111-1111-1111-1111-111111111111", "analysis_id": "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa" },
    { "patient_id": "22222222-2222-2222-2222-222222222222", "analysis_id": "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb" }
] }
```

The body type has `deny_unknown_fields`: a body with `patient_ids` (the former form), without
`selections`, or with a pair that lacks a valid `analysis_id` is `400 invalid_snv_request`. An empty
`selections` is `missing_patient_ids` (the detail speaks of `selections`), a patient twice is
`duplicate_patient_ids`. The selection is checked before anything is loaded (see "Selection
check"). The request stays open until the database read and
the cache publication are finished. There is no load timeout and no limit on
patients or variants. The SNV cache has no byte budget; a dataset above 10,000 variants is
published and logged with a warning ([configuration](../../techdocs/configuration.md)).

Successful response (`SnvLoadResponse`, `200`):

| Field | Meaning |
|---|---|
| `load_id` | UUID of this load attempt |
| `generation` | Session-local number of the published dataset |
| `patients` | `LoadedPatient` per patient: `patient_id`, the chosen `analysis_id`, and the display fields `primary_hospital_id`, `first_name`, `last_name` of the patient record |
| `variant_count`, `annotation_names` | Size and annotation names of the dataset |
| `duration_ms` | Whole use case: database read, validation, building the lookup data, publication |
| `warnings` | `SnvLoadWarning` list, see below |

Warnings have `code`, `patient_id`, `analysis_id`, and `message`. The message
text is German and for display only; callers use `code`. `patient_id` and
`analysis_id` are `null` for a warning that belongs to the whole load:

| Code | Patient | When |
|---|---|---|
| `GENERAL_ANNOTATION_MISMATCH` | no | Patients have different value sets for the same general annotation of a variant. At most one per load; the message names the number of variants and up to three variant ids, never a value |
| `ANNOTATION_VALUE_TYPE_MISMATCH` | no | Annotation values do not fit the type of their column in the column definition (a zygosity other than het, hom, loh, unk; text in a number or boolean column). The table delivers them unchanged as text. At most one per load; the message names the number of values and up to five annotation names, never a value |
| `PATIENT_SPECIFIC_ANNOTATIONS_EMPTY` | no | The configured list `annotations.patient_specific` is empty. One per load |

A warning of the load is part of the `state` facts (`warnings`), so it is shown again after a reload.

## Behavior

### Selection check

Before a ticket is taken, `SnvLoadSource::check` asks one small query
(`sql/snv_selection_check.sql`, the pairs as one JSON text parameter `@p1`) for a verdict per pair
(`SelectionCheck`: `belongs_to_patient`, `has_snv_data`):

- `belongs_to_patient`: `samples(patient_id) -> sequences -> seq_ana_maps(analysis_id)` links the
  two; an unknown analysis does not belong to any patient.
- `has_snv_data`: the analysis has a row in `analysis_specific_variants` whose variant has a
  `simple_variants` record (the rule of `has_snv_data` of `GET /getPatientAnalyses`).

A verdict list that lacks a pair of the request, holds a foreign or a repeated pair is a failed load
(`LoadFailed`). If any analysis does not belong to its patient the answer is
`400 analysis_not_of_patient`, otherwise if any has no SNV data `400 analysis_without_snv_data`;
there is one error per request and `detail` names every affected pair by UUIDs only. Nothing is
loaded and the dataset loaded before stays. The load query (`sql/snv_loaded.sql`, `@p1` the same
pairs) then reads exactly the chosen analyses; it chooses nothing. After reading, `load.rs` compares
the pairs of the payload with the request (patient and analysis, in order); a difference is
`LoadFailed`. The cache publishes exactly one analysis per patient, while the raw data model can
hold several.

The payload holds only the columns the plugin reads: patients (id, first and last name, hospital
id), samples, sequences and `seq_ana_maps` as keys only (they link an analysis to its patient),
analyses (id), `simple_variants` (id, variant id, alleles, type, chromosome, start, end),
occurrences (id, variant id, analysis id), and the annotations in three lists:

- `annotations`: each annotation of the load once, `{index, id, annotation_name,
  annotation_value}`; `index` is a number valid only in this payload;
- `variant_annotations`: `{variant_id, ids: [index, ...]}`, the annotations every loaded
  occurrence of the variant has, once per variant (general annotations, and patient-specific
  values all loaded patients share);
- `occurrence_annotations`: `{occurrence_id, ids: [index, ...]}`, the annotations an occurrence
  has beyond those of its variant.

The annotations of an occurrence are both lists together, exactly the rows of `annotation_maps`
for it; `annotation_maps` is only joined in the query. `normalize_snv_payload` turns the numbers
into annotation ids (an unknown or repeated number is `LoadFailed`), and `SnvRawData` keeps the
two lists (`variant_annotations`, `occurrence_annotations`; `occurrence_annotation_ids` joins
them). The query takes an occurrence only if its analysis belongs to its patient through samples,
sequences and `seq_ana_maps`.
No `created_at`, `changed_at`, `created_by`, allele hashes, tool, QC, or metadata, and no
`variants` table (the variant id is in `simple_variants`; the variant count of a load is the
number of `simple_variants`). A column comes back in the query and in `Domain/RawData.rs` when the
plugin needs it. The whole payload is one database response, and the SDK refuses every ABI
buffer above 64 MiB (`MAX_ABI_BUFFER_BYTES`); a larger response ends as `LoadFailed`. Measured
on a local SQL Server with the seed script (3 patients, 5,000 random variants each, 30 annotations
per occurrence): 12.9 MiB, before 80.6 MiB.

### Cancellation

The host's cancellation (`CancellationProbe` port, `Application/cancellation.rs`, adapted from
`PluginCancellation` in `Api`) is checked before the selection check, before the ticket, after the data
was read, and in `publish_loaded` after the dataset and its lookup data were built, directly before
the cache is written (R-CONC-5). After the ticket was taken a cancellation aborts it (`abort_load`) and
answers `499 plugin_cancelled`; nothing is published and the generation stays.

### One patient per analysis

An analysis belongs to exactly one patient. `SnvDataset::try_from_raw_data`
checks the loaded data (the set that would enter the cache, not the database):
if an analysis resolves to more than one patient through
`seq_ana_maps -> sequences -> samples`, the load fails with
`SnvModelError::AnalysisSharedByPatients`. The load answers
`500 variant_filter_load_failed`, `detail` names the analysis and its patient
ids (smallest analysis id first if several), and nothing is published. The SQL
loads only the chosen analyses, so a shared analysis is found only when its
patients are in the same request.

### General and patient-specific annotations

`SnvLookups::build` (`src/Domain/Lookups.rs`) splits the annotations of the loaded dataset with
the configured `PatientSpecificNames` (`src/Domain/Annotation.rs`): the written-out names and the
`*` patterns of `annotations.patient_specific`. It builds, once per load and from ids only
(R-CACHE-4), `general_of: variant_id -> [annotation_id]` (the union of the general annotations of
the first occurrences of all loaded patients) and `specific_of: (patient_id, variant_id) ->
[annotation_id]` (the specific ones of the patient's first occurrence). The raw data is unchanged.
`annotation_ids(occurrence)` gives the specific ids of the occurrence's patient followed by the
general ids of its variant; the filter engine and the table read annotations only through it.
Two different values of a patient-specific name at one occurrence fail the build
(`SnvModelError::AmbiguousAnnotation`, answered as `500 variant_filter_load_failed`, nothing is
published); a general name may have several values at an occurrence. If the set of values of a
general name differs between the patients that have it, the variant counts for the collective
warning `GENERAL_ANNOTATION_MISMATCH`.
`SnvLookups::build` also counts, over the annotation records and with `Domain::Cell::of_annotation`,
the values that do not fit the type of their column (`SnvLookups::type_mismatches`: the count and a
few annotation names). `Application::load::load_wide_warnings` turns a count above zero into the
collective warning `ANNOTATION_VALUE_TYPE_MISMATCH`; the count is made at load time, so a table
page never has to look (R-CACHE-4).

### Atomicity, generations, and reset

- A load is published only after the complete dataset and its variant map are
  validated; `raw_data` and `variant_map` always come from the same load.
- A generation is the session-local, increasing number of successful
  publications: the first is `1`, every newer one replaces the previous
  dataset atomically and increments it.
- Failed, refused, cancelled, aborted, and stale attempts do not change the
  generation or the published dataset.
- A session owns at most one published dataset. It stays valid until a newer
  successful load replaces it, the idle TTL expires, the session is closed, or
  the plugin is unloaded. Clearing a session removes the dataset and its
  counter, so the next successful load starts again at generation `1`.
- `SnvCacheStore::publish` takes the `LoadFacts` of the load (the patients with their analysis
  ids and the warnings; `src/Domain/SnvLoad.rs`) and writes them to the `state` sub-cache in the
  same step and under the same lock as the dataset. The load response is built from the same
  data. A new load replaces `state`, so the applied filter is none afterwards; `state` is cleared
  with `raw` (R-CACHE-6, `Application/state_cache.rs`).
- `load_id` is a separate UUID per load attempt; load tickets with the
  generation counter protect against stale concurrent loads (R-CONC-2).
- The cache key is the opaque `session_id` of `PluginPrincipal`; data is
  returned only if `user_id` also matches (R-SEC-3).

### Reading the state: GET /getSnvState

The facts kept at load time are read through `StateCacheStore::snapshot(session, user)`
(`Application/state_cache.rs`): one lock, one owner check (R-SEC-3), and a `SessionSnapshot` with
`loading` (a live load ticket; a ticket older than the session timer is dead) and, when `raw` and
`state` both exist, the dataset entry and its `StateEntry`. `Application::session_state::
build_state_response` turns it into `SnvStateResponse` (`Domain/SnvLoad.rs`): `status: "none"` with
`loading` only, or `status: "loaded"` with `load_id`, `generation`, `patients`, `variant_count`,
`annotation_names`, `loaded_at`, `warnings`, and `filter` (`null` or settings, `kept_variant_count`,
`applied_at`). `patients` are `LoadedPatient`s (`Domain/SnvLoad.rs`): the ids of the `state` facts plus the display
fields, looked up by `Application::load::loaded_patients` in the `raw` dataset when the response is
built (R-CACHE-1). The `state` facts keep `AnalysisSelection` (ids only), which is also the input of
the load; a selected patient missing in the dataset is `LoadFailed`. The load response is built the
same way. The endpoint always answers 200 except `403 variant_filter_owner_mismatch`. The
user-facing description is in [techdocs/interfaces.md](../../techdocs/interfaces.md).

### Listing analyses: GET /getPatientAnalyses

`GET /getPatientAnalyses?patient_id=<uuid>` (`TASK-049`) lists the analyses of one patient so that
the UI can choose one; it changes nothing of the load. `Api::get_patient_analyses` reads the query
parameter (missing, empty, or no UUID: `InvalidPatientId`), picks the source by `data_source.mode`
and calls `Application::analyses::list_patient_analyses` with the port `PatientAnalysesSource`
(`analyses_of(user_id, patient_id) -> Vec<PatientAnalysis>`; failures are `AnalysisListFailed`
with the cause in `detail`). The use case sorts newest first by `created_at` (no date last, ties by
`analysis_id`) and logs a failure at error level with the patient UUID and the cause, never the
`session_id` (R-SEC-2). Types: `PatientAnalysesResponse`, `PatientAnalysis`, `AnalysisPipeline`,
`AnalysisReferenceGenome`, `AnalysisSample` in `Domain/SnvLoad.rs`; dates are text, missing values
`null`.

- Molgen adapter: `MolgenPatientAnalysesSource` runs `sql/patient_analyses.sql`; one column
  `payload` holds the analyses as JSON array (`'[]'` if none), the patient id is the text
  parameter `@p1`. Analyses of the patient come through `samples.patient_id → sequences →
  seq_ana_maps`; pipeline and reference genome are LEFT JOINs; samples are distinct, ordered by
  `samples.sample_id`; `has_snv_data` is an `EXISTS` over `analysis_specific_variants` and
  `simple_variants`, as in `snv_loaded.sql`. The SQL is not run against a database in the tests.
- Demo adapter: `DemoPatientAnalysesSource` returns one analysis whose id is
  `demo_analysis_id(patient_id)` (patient id XOR a constant), `has_snv_data: true`.
- Like the load, the list does not check which patients the user may see (`user_id` is unused).
- No cache is touched; cancellation is checked by `lib.rs::handle_endpoint` before the handler.

### Scope

Only SNVs and their dynamic annotations are loaded. CNVs, fusions, other
variant classes, and several analyses per patient are outside the current contract.

## Related

- [architecture.md](../architecture.md), rules R-CONC-1, R-CONC-2, R-CONC-4, R-SEC-3
- [error-handling.md](error-handling.md), [filter-contract.md](filter-contract.md) (consumes the cached dataset)
- Tests: `tests/implementation/integration/selection_check_endpoint.rs`, `tests/implementation/integration/load_endpoint_errors.rs`, `tests/implementation/integration/load_database_request.rs`, `tests/implementation/unit/patient_analyses.rs`, `tests/implementation/integration/patient_analyses_endpoint.rs`, `tests/implementation/unit/load.rs`, `tests/implementation/unit/snv_loader.rs`, `tests/implementation/unit/snv_cache.rs`
