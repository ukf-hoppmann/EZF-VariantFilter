# NEW-loaded-table — Spec

Open points are in the notes and in `NEW-loaded-row-identity`; they are not decided here.

## What and why

After a load the user can see all loaded variants of all loaded patients, without a filter, in the same table (filter, sort, pages) as the filtered result. A column names the patient of each row. The simple filter run without inheritance mode is a separate story (`NEW-filter-no-moi`).

## Contract requested by the UI

- `GET /getSnvTable` with a parameter that selects the source, for example `source=loaded` (all occurrences of all loaded patients, no filter) or `source=filtered` (default, today's behaviour).
- The same table query (`filter=<base64>`) and the same answer; additionally the patient of each row, for example as built-in column `patient_id` usable for table filter and sort.

The backend decides the solution (name, shape).

## Current code (facts)

- `Api/mod.rs::get_snv_table`: decodes the query, reads the SNV entry (`owned_snv_entry`), requires a filtered result of the same generation (else 404 `filtered_result_not_found`), builds or reuses the table view, writes a page by lookup.
- `Api/table_request.rs`: reads only the `filter` parameter of the raw query.
- `Application/table_view/`: `build_table_view(dataset, lookups, ids, query, tuning)`, `Column` (built-in columns `chromosome`, `start_position`, `end_position`, `reference_allele`, `alt_allele`, or an annotation), `TablePageResponse`.
- `Application/table_view_cache.rs`: one view per session, valid for generation, filtered fingerprint, and query fingerprint; holds ordered ids only.
- `Domain/Dataset.rs` and `Lookups.rs`: `VariantMap`, `carried_by(patient)`, `occurrences_of_patient`.

## Constraints

R-CACHE-1 and R-CACHE-5 (ids only; the exact id type is part of the row-identity decision), R-CACHE-3 (generation), R-SEC-3, R-ERR-4 (an unknown `source` value is a bad request; reuse `InvalidTableQuery` unless a different message is justified), R-API-1 (query parameter declared in the manifest), R-CONC-1.

## Affected files (expected)

`Api/mod.rs`, `Api/table_request.rs`, `Application/table_view/*`, `Application/table_view_cache.rs`, `Domain/SnvFilter.rs`, `docs/development/interfaces/table-view.md`, `docs/techdocs/interfaces.md`, tests.

## Acceptance

The completion criteria of `NEW-loaded-table` and its tasks.
