# TASK-041 — Decide the row identity of the unfiltered table of all patients

## State

- Goal/Status: Decision task, prepared, not discussed yet. (2026-11-25)
- Next step: Discuss with the owner whether an analysis shared by several patients occurs in practice, then choose a row identity. (2026-11-25)
- Open:
  - Row = occurrence, or row = (patient, occurrence) pair (2026-11-25)
  - Which patient a row names when an occurrence belongs to several patients (2026-11-25)
  - Default order of the rows (proposal: chromosome, start position, patient, occurrence id) (2026-11-25)
  - Whether only the first occurrence per patient and variant is listed (as the lookups do) or all occurrences (2026-11-25)
  - Wording change of R-CACHE-1 and R-CACHE-5 (2026-11-25)
  - How the unfiltered table gets its id list: own source `source=loaded`, an unfiltered filtered result published at load (owner's idea), or an id list in the SNV entry (recommended); see entry 2026-11-25 — Where the unfiltered id list lives (2026-11-25)
- Decided:
  - Nothing yet (2026-11-25)
- References: STORY-009 (notes, spec)

State confirmed after entry 2026-11-25 — Where the unfiltered id list lives (7ab42c77d810)

## 2026-11-25 — Preparation

### Discussed

- Option A, row = occurrence: the view keeps `Vec<Uuid>` as today, R-CACHE-5 stays; the patient of a row is looked up from the occurrence's analysis. If an analysis belongs to two patients, the row has two patients: either it appears once with a list, or the lookup picks one (hides data).
- Option B, row = (patient, occurrence) pair: one row per patient and occurrence, the `patient_id` column is exact, filter and sort by patient are trivial. The view type changes from `Uuid` to a pair; R-CACHE-1 and R-CACHE-5 name occurrence ids and need a wording change. The filtered source could keep plain ids and the loaded source pairs, or both use pairs.
- Recommendation: option B; it is exact and the cost is a wider id in the view (two uuids), which does not break the "no records in the cache" idea.
- Facts for the discussion: the load selects one analysis per patient; two patients sharing one analysis is possible in the data model but may not occur in practice; this is to be confirmed by the owner.
- Whether only the first occurrence per patient and variant counts: the filter engine and lookups use the first occurrence (multiple callers are `STORY-004`); the table should follow the same rule for now, so loaded and filtered rows are comparable.

### Decided

- Nothing.

### Open

- See the head.

## 2026-11-25 — Where the unfiltered id list lives

### Discussed

- Owner's idea: at load time the filtered result cache is filled from the raw cache with all occurrences, so `GET /getSnvTable` shows an unfiltered data set without a new source parameter.
- For: `/getSnvTable` and the table view stay as they are; no second code path in the handler.
- Against: (1) The filtered result cache expires after 10 idle minutes, the SNV cache after 30, and it has a byte budget and a session limit; the unfiltered table would answer 404 while the data is still loaded. (2) The load would write two caches that are not updated together. (3) A filtered result has settings and a fingerprint; an entry without settings blurs the meaning for `GET /getSnvState` (`filter` has to stay `null`) and for the table view cache key. (4) Once a filter ran, the unfiltered list is gone and has to be rebuilt to go back. (5) The row identity (patient per row) stays open either way.
- Variant of the idea: the ordered id list of all loaded occurrences is built at load time and kept in the SNV cache entry like the other lookup data (R-CACHE-4: built before `publish`, outside any lock, immutable, dropped with the entry). `source=loaded` (or the default when no filter ran) builds the table view from it. This gives what the idea wants (derived from the raw data at load, no extra work per request) without the TTL and consistency problems.
- Recommendation: the id list in the SNV entry; whether it is served by an explicit `source` parameter or as the fallback when no filter ran is a separate point (an explicit parameter keeps `404 filtered_result_not_found` meaningful for existing callers).

### Decided

- Nothing yet.

### Open

- Source of the list (own source, unfiltered filter result, list in the SNV entry) and parameter versus fallback.
