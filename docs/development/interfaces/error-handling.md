# Interface: Error handling

<!-- One interface of the project, stored below interfaces/ and listed in
interfaces.md. Always English, current state only; update it in the same
change as the code. -->

## Purpose

Every failure of the plugin is named by one entry of the shared enum
`VariantFilterError` (`src/Domain/Error.rs`). The code that detects a failure
chooses the entry and returns it unchanged up to `Api`. `Api` holds the only
translation from an entry to status, code, user message, severity, and
behavior: `Api::error_response` in `src/Api/mod.rs`. This is rule R-ERR-1 of
[architecture.md](../architecture.md); R-ERR-2, R-ERR-4, and R-ERR-5 apply as
well.

Who knows what:

| Layer | Knows | Must not know |
|---|---|---|
| `Domain` | the enum and its entries | HTTP status, error code, `PluginEndpointError` |
| `Application` | returns entries | HTTP status, error code, `PluginEndpointError` |
| `Api` | `error_response` (entry → status, code, message, severity, behavior) | — |

## Use

Return an entry where the failure is detected:

```rust
return Err(VariantFilterError::OwnerMismatch {
    detail: "SNV cache session owner does not match authenticated user".to_owned(),
});
```

In an endpoint handler, turn an entry into the SDK error only through the
translation:

```rust
.map_err(|error| error_response(&error))?
```

Never build a `PluginEndpointError` for an `Application` failure by hand, and
never add a catch-all arm to `error_response`: a new entry without a row must
not compile. A row is one call of `answer(status, code, message, severity,
behavior, detail)`; all of them are required, so a row cannot lack its display
hint. `lib.rs` may not reference `Domain`; it asks `Api::cancelled_response()`.

`detail` is diagnostic text. It contains no patient or variant data, no
tokens, and no `session_id` (R-SEC-2). Types of other modules are not embedded
in an entry (R-LAYER-1); carry them as text in `detail`.

## Behavior

Current entries and their answers. Status and code are part of the API
contract ([interfaces.md of the technical docs](../../techdocs/interfaces.md));
the user message may be reworded. Severity and behavior are sent as
`display_handling` (`{"severity": "warning", "behavior": "transient"}`, values
in snake_case). They are guidance for the UI, which decides colors, icons, and
duration; without the field the UI uses its default.

| Entry | Status | Code | Severity | Behavior | Applies when |
|---|---|---|---|---|---|
| `OwnerMismatch` | 403 | `variant_filter_owner_mismatch` | error | dismissable | Cached data or a load belongs to another user than the authenticated one |
| `CacheCapacity` | 503 | `variant_filter_cache_capacity` | warning | transient | A cache is full (all sessions are in use) or an entry exceeds the memory budget of the filtered-result or the table view cache |
| `SnvCacheFailed` | 500 | `variant_filter_cache_failed` | error | dismissable | The SNV cache failed internally (lock, sizing, serialization) |
| `FilteredCacheFailed` | 500 | `variant_filter_result_cache_failed` | error | dismissable | The filtered-result cache or the table view cache failed internally (lock) |
| `LoadFailed` | 500 | `variant_filter_load_failed` | error | dismissable | A load attempt failed internally: unknown or replaced load ticket, database or query failure, unreadable payload, inconsistent data model (`SnvModelError` as text in `detail`), including an analysis that belongs to more than one patient (`SnvModelError::AnalysisSharedByPatients`: no new entry of `VariantFilterError`, because the caller gets the same answer; `detail` names the analysis and its patient ids), or an occurrence with two different values of a patient-specific annotation (`SnvModelError::AmbiguousAnnotation`, likewise no new entry; `detail` names the occurrence and the annotation name, no values) |
| `SnvCacheNotFound` | 404 | `snv_cache_not_found` | warning | transient | The session has no cached SNV data |
| `InvalidLoadRequest` | 400 | `invalid_snv_request` | warning | transient | The load request body is not valid JSON of the expected shape: no `selections`, an unknown field (for example the former `patient_ids`), or a pair without a valid `patient_id` or `analysis_id` |
| `MissingPatientIds` | 400 | `missing_patient_ids` | warning | transient | The load request has an empty `selections` list (`detail` speaks of `selections`) |
| `DuplicatePatientIds` | 400 | `duplicate_patient_ids` | warning | transient | The load request names a patient more than once in `selections` |
| `AnalysisNotOfPatient` | 400 | `analysis_not_of_patient` | warning | dismissable | A pair of the load request chooses an analysis that does not belong to its patient (no link through `samples`, `sequences`, `seq_ana_maps`) or that does not exist. The UI needs its own message because its choice is out of date. Wins over `AnalysisWithoutSnvData` if a request has both faults; `detail` names all affected pairs as database UUIDs. Nothing is loaded or replaced |
| `AnalysisWithoutSnvData` | 400 | `analysis_without_snv_data` | warning | transient | A pair chooses an analysis without SNV data (no occurrence with a `simple_variants` record, the rule of `has_snv_data`). The UI should not offer such an analysis; the backend guards the case. `detail` names all affected pairs as database UUIDs. Nothing is loaded or replaced |
| `InvalidFilterRequest` | 400 | `invalid_filter_request` | warning | transient | The filter request cannot be evaluated: invalid settings (`FilterSettingsError` as text in `detail`), a filter needs data that is not loaded (gnomAD, CNV), or the index or a parent patient is not in the cache |
| `InvalidFilterBody` | 400 | `invalid_filter_settings` | warning | transient | The filter request body is not valid JSON of the expected shape |
| `InvalidTableQuery` | 400 | `invalid_table_query` | warning | transient | The table query of a table page request cannot be used: not valid base64 or JSON of the expected shape, an unknown column, an expression or value that does not fit the column, a sort order that is not asc/desc, or rows that are not a range. `InvalidFilterRequest` and `InvalidFilterBody` speak of `FilterSettings` |
| `ConfigurationInvalid` | 500 | `variant_filter_configuration_invalid` | error | permanent | The required entry `annotations.patient_specific` of `VariantFilter.config.json` is missing or cannot be used. Every endpoint answers this way (checked after the cancellation check, before the endpoint's own work) until the file is fixed and the backend restarted. A 5xx because the cause is the operator's file, not the request; `LoadFailed` does not fit because the caller must tell it apart from a failed load and it hits endpoints that load nothing. `detail` names the entry, never a value |
| `InvalidPatientId` | 400 | `invalid_patient_id` | warning | transient | `GET /getPatientAnalyses` has no usable `patient_id`: missing, empty, or not a UUID. `InvalidLoadRequest` and `MissingPatientIds` speak of the load request |
| `AnalysisListFailed` | 500 | `variant_filter_analysis_list_failed` | error | dismissable | The analyses of a patient could not be read: query failure, missing SQL asset, unreadable result. `detail` names the cause. `LoadFailed` does not fit because its message speaks of loading SNV data |
| `ResponseSerializationFailed` | 500 | `variant_filter_response_serialization_failed` | error | dismissable | The filtered result could not be built from the cached dataset or serialized into the response |
| `Cancelled` | 499 | `plugin_cancelled` | info | transient | The host cancelled the call; checked first, before the endpoint's own work. `detail` names the point where it was noticed |
| `EndpointNotSupported` | 404 | `plugin_endpoint_not_supported` | error | dismissable | The request names an endpoint id the plugin does not offer (the routing of `Api`; the arm stays, it builds this entry). `detail` names the endpoint id |

All error enums live in `src/Domain/Error.rs`: `VariantFilterError` and its
detail enums `FilterSettingsError` and `SnvModelError`. A detail enum carries
the cause as text into `detail` (`From<FilterSettingsError>` yields
`InvalidFilterRequest`); it contains no types of `SnvFilter` or `SnvLoad`
(R-LAYER-3), so operators and data types are held as text. The failures of the
host contract (`Cancelled`, `EndpointNotSupported`) are entries; only lifecycle
errors (`PluginLifecycleError`, for example in `on_session_closed`) are not,
because they are no endpoint answers.

Errors that the SDK builds itself are outside this plugin's scope and carry
no display hint; the UI shows them with its default. The known case is
`plugin_response_serialization_failed` from `PluginEndpointResponse::json`
when a success response cannot be serialized. The plugin does not wrap or
rebuild SDK errors (R-EXT-2).

Adding an entry (R-ERR-4):

1. Reuse an existing entry if the caller gets the same status and message;
   put the difference into `detail`.
2. Add a new entry only if the caller needs a different status or message.
   Name the entry in the implementation plan with the reason why no existing
   entry fits.
3. Give the entry a doc comment that states when it applies, and add its row
   to `error_response` and to the table above.
   Choose severity and behavior (R-ERR-5) for the entry on its own merits.
   Rule of thumb: `info` or `warning` is `transient` (it disappears by
   itself); a not very serious `error` is `dismissable` (it stays until
   clicked away). Deviate where another combination makes more sense for the
   user. `permanent` (cannot be clicked away) only in an extreme exception,
   with the reason in the spec of the task. `behavior` takes exactly one
   value; the values cannot be combined.
4. Entry names must not contain `SnvFilter` or `SnvLoad`; the architecture test
   for R-LAYER-3 treats such lines in `Domain` model files as contract-type use.

## Related

- [architecture.md](../architecture.md), rules R-ERR-1, R-ERR-2, R-ERR-4, R-ERR-5, R-SEC-2
- Endpoint error tables: [docs/techdocs/interfaces.md](../../techdocs/interfaces.md)
- Tests: `tests/implementation/integration/error_translation.rs`, `tests/implementation/integration/table_endpoint.rs` (table page errors),
  `tests/implementation/integration/owner_mismatch_endpoints.rs`,
  `tests/implementation/integration/filter_endpoint_errors.rs`,
  `tests/implementation/unit/architecture_rules.rs` (one place for error
  enums, no catch-all arm)
