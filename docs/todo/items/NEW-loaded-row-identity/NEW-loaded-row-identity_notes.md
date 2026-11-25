# NEW-loaded-row-identity — Decide the row identity of the unfiltered table of all patients

## State

- Goal/Status: Decision task, prepared, not discussed yet. (2026-11-25)
- Next step: Discuss with the owner whether an analysis shared by several patients occurs in practice, then choose a row identity. (2026-11-25)
- Open:
  - Row = occurrence, or row = (patient, occurrence) pair (2026-11-25)
  - Which patient a row names when an occurrence belongs to several patients (2026-11-25)
  - Default order of the rows (proposal: chromosome, start position, patient, occurrence id) (2026-11-25)
  - Whether only the first occurrence per patient and variant is listed (as the lookups do) or all occurrences (2026-11-25)
  - Wording change of R-CACHE-1 and R-CACHE-5 (2026-11-25)
- Decided:
  - Nothing yet (2026-11-25)
- References: NEW-loaded-table (notes, spec)

State confirmed after entry 2026-11-25 — Preparation (31da898f6925)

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
