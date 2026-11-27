# Interface: Error handling

<!-- One interface of the project, stored below interfaces/ and listed in
interfaces.md. Always English, current state only; update it in the same
change as the code. -->

## Purpose

Every failure of the plugin is named by one entry of the shared enum
`VariantFilterError` (`src/Domain/Error.rs`). The code that detects a failure
chooses the entry and returns it unchanged up to `Api`. `Api` holds the only
translation from an entry to status, code, and user message:
`Api::error_response` in `src/Api/mod.rs`. This is rule R-ERR-1 of
[architecture.md](../architecture.md); R-ERR-2 and R-ERR-4 apply as well.

Who knows what:

| Layer | Knows | Must not know |
|---|---|---|
| `Domain` | the enum and its entries | HTTP status, error code, `PluginEndpointError` |
| `Application` | returns entries | HTTP status, error code, `PluginEndpointError` |
| `Api` | `error_response` (entry → status, code, message) | — |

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
not compile.

`detail` is diagnostic text. It contains no patient or variant data, no
tokens, and no `session_id` (R-SEC-2). Types of other modules are not embedded
in an entry (R-LAYER-1); carry them as text in `detail`.

## Behavior

Current entries and their answers. Status and code are part of the API
contract ([interfaces.md of the technical docs](../../techdocs/interfaces.md));
the user message may be reworded.

| Entry | Status | Code | Applies when |
|---|---|---|---|
| `OwnerMismatch` | 403 | `variant_filter_owner_mismatch` | Cached data or a load belongs to another user than the authenticated one |
| `CacheCapacity` | 503 | `variant_filter_cache_capacity` | A cache is full (all sessions are in use) or an entry exceeds the memory budget of the filtered-result or the table view cache |
| `SnvCacheFailed` | 500 | `variant_filter_cache_failed` | The SNV cache failed internally (lock, sizing, serialization) |
| `FilteredCacheFailed` | 500 | `variant_filter_result_cache_failed` | The filtered-result cache or the table view cache failed internally (lock) |
| `LoadFailed` | 500 | `variant_filter_load_failed` | A load attempt failed internally: unknown or replaced load ticket, database or query failure, unreadable payload, inconsistent data model (`SnvModelError` as text in `detail`), including an analysis that belongs to more than one patient (`SnvModelError::AnalysisSharedByPatients`: no new entry of `VariantFilterError`, because the caller gets the same answer; `detail` names the analysis and its patient ids), or an occurrence with two different values of a patient-specific annotation (`SnvModelError::AmbiguousAnnotation`, likewise no new entry; `detail` names the occurrence and the annotation name, no values) |
| `SnvCacheNotFound` | 404 | `snv_cache_not_found` | The session has no cached SNV data |
| `FilteredResultNotFound` | 404 | `filtered_result_not_found` | Not returned by `GET /getSnvTable` any more (without an applied filter the table shows the loaded variants, an expired filtered result is built again); the variant and its translation stay. `SnvCacheNotFound` is the answer when nothing is loaded |
| `InvalidLoadRequest` | 400 | `invalid_snv_request` | The load request body is not valid JSON of the expected shape |
| `MissingPatientIds` | 400 | `missing_patient_ids` | The load request names no patient |
| `DuplicatePatientIds` | 400 | `duplicate_patient_ids` | The load request names a patient more than once |
| `InvalidFilterRequest` | 400 | `invalid_filter_request` | The filter request cannot be evaluated: invalid settings (`FilterSettingsError` as text in `detail`), a filter needs data that is not loaded (gnomAD, CNV), or the index or a parent patient is not in the cache |
| `InvalidFilterBody` | 400 | `invalid_filter_settings` | The filter request body is not valid JSON of the expected shape |
| `InvalidTableQuery` | 400 | `invalid_table_query` | The table query of a table page request cannot be used: not valid base64 or JSON of the expected shape, an unknown column, an expression or value that does not fit the column, a sort order that is not asc/desc, or rows that are not a range. `InvalidFilterRequest` and `InvalidFilterBody` speak of `FilterSettings` |
| `ConfigurationInvalid` | 500 | `variant_filter_configuration_invalid` | The required entry `annotations.patient_specific` of `VariantFilter.config.json` is missing or cannot be used. Every endpoint answers this way (checked after the cancellation check, before the endpoint's own work) until the file is fixed and the backend restarted. A 5xx because the cause is the operator's file, not the request; `LoadFailed` does not fit because the caller must tell it apart from a failed load and it hits endpoints that load nothing. `detail` names the entry, never a value |
| `ResponseSerializationFailed` | 500 | `variant_filter_response_serialization_failed` | The filtered result could not be built from the cached dataset or serialized into the response |

All error enums live in `src/Domain/Error.rs`: `VariantFilterError` and its
detail enums `FilterSettingsError` and `SnvModelError`. A detail enum carries
the cause as text into `detail` (`From<FilterSettingsError>` yields
`InvalidFilterRequest`); it contains no types of `SnvFilter` or `SnvLoad`
(R-LAYER-3), so operators and data types are held as text. Failures of the
host contract (`plugin_cancelled` in `lib.rs`, `not_supported` of the SDK,
lifecycle errors) are not entries.

Adding an entry (R-ERR-4):

1. Reuse an existing entry if the caller gets the same status and message;
   put the difference into `detail`.
2. Add a new entry only if the caller needs a different status or message.
   Name the entry in the implementation plan with the reason why no existing
   entry fits.
3. Give the entry a doc comment that states when it applies, and add its row
   to `error_response` and to the table above.
4. Entry names must not contain `SnvFilter` or `SnvLoad`; the architecture test
   for R-LAYER-3 treats such lines in `Domain` model files as contract-type use.

## Related

- [architecture.md](../architecture.md), rules R-ERR-1, R-ERR-2, R-ERR-4, R-SEC-2
- Endpoint error tables: [docs/techdocs/interfaces.md](../../techdocs/interfaces.md)
- Tests: `tests/implementation/integration/error_translation.rs`, `tests/implementation/integration/table_endpoint.rs` (table page errors),
  `tests/implementation/integration/owner_mismatch_endpoints.rs`,
  `tests/implementation/integration/filter_endpoint_errors.rs`,
  `tests/implementation/unit/architecture_rules.rs` (one place for error
  enums, no catch-all arm)
