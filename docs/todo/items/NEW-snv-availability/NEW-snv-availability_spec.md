# NEW-snv-availability — Spec

## What and why

The UI marks every search hit and chip with "SNV data available" so that nobody selects patients that make `/loadSnvData` abort for the whole selection. The call only reads and changes no cache.

## Contract requested by the UI

`POST /checkSnvAvailability` (name open):

```json
{ "patient_ids": ["…", "…"] }
```

Answer `200`:

```json
{ "patients": [
  { "patient_id": "…", "has_snv_data": true, "analysis_count": 1 },
  { "patient_id": "…", "has_snv_data": false, "analysis_count": 0 }
] }
```

- Reads only; fast enough for about 20 patients per call.
- Unknown patient ids give `has_snv_data: false`.
- Validation as in `/loadSnvData` (empty list, duplicates).
- The answer keeps the order of the request.

## Current code (facts)

- `Api/mod.rs::load_snv_data` decodes `LoadRequest { patient_ids }`; `Application/load.rs::validate_request` checks empty and duplicates.
- `Application/load.rs` defines the port `SnvLoadSource`; `Adapters/Reading/Molgen.rs::MolgenSnvSource` runs `sql/snv_loaded.sql` through `execute_database_query` with the ids as one JSON text parameter.
- The analysis of a patient is found through `samples → sequences → seq_ana_maps → analyses`.

## Constraints

R-LAYER-1 (port in `Application`, implementation in `Adapters`), R-API-4 (SQL only from `sql/`, bound parameters), R-ERR-1 and R-ERR-4 (shared error enum; reuse `InvalidLoadRequest`, `MissingPatientIds`, `DuplicatePatientIds` for validation), R-SEC-2 (no patient ids in logs or diagnostics beyond database UUIDs where useful), R-CONC-5 (check the cancellation token before the database call).

## Affected files (expected)

`Api/mod.rs`, a new port in `Application/`, `Adapters/Reading/Molgen.rs`, a new asset in `sql/`, `Domain/SnvLoad.rs` (request and response types), `docs/development/interfaces/snv-load.md`, `docs/techdocs/interfaces.md`, tests (fake host as in the load tests).

## Acceptance

The completion criteria of `NEW-snv-availability`.
