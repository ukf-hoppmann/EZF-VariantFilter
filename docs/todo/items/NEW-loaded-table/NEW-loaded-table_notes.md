# NEW-loaded-table — Show all loaded variants of all patients without a filter (`source=loaded`)

## State

- Goal/Status: Prepared from the UI request; code checked, not discussed yet. (2026-11-25)
- Next step: Discuss `NEW-loaded-row-identity`, which decides the shape of everything else. (2026-11-25)
- Open:
  - Row identity and the patient of a row (see `NEW-loaded-row-identity`) (2026-11-25)
  - Parameter name and values (`source=loaded|filtered` is the UI's proposal) (2026-11-25)
  - Whether the per-row patient is also delivered for `source=filtered` (recommended: yes, additive) (2026-11-25)
  - Handling of an unknown `source` value (2026-11-25)
- Decided:
  - Order: open, not part of the UI's story `STORY-026`; concerns `STORY-025` and the later visualisation (2026-11-25)
  - `source=filtered` stays the default and keeps today's behaviour (2026-11-25)
- References: Spec NEW-loaded-table_spec.md; NEW-loaded-row-identity, NEW-loaded-table-source; `TASK-035`

State confirmed after entry 2026-11-25 — Request from the UI and code check (8a4e19a6fd5b)

## 2026-11-25 — Request from the UI and code check

### Discussed

- UI request: after loading, see the variants of all loaded patients before a filter ran, with a column for the patient, table filter, sort, and pages as for `/getSnvTable`.
- Code check: `/getSnvTable` answers 404 `filtered_result_not_found` until `/filterSnvData` ran; the table view is built from the filtered result's ids (`build_table_view`) and cached per session as ordered occurrence ids (R-CACHE-5). A source "all loaded" needs its own id list; no filtered result is involved, so only the owner and generation rules (R-SEC-3, R-CACHE-3) apply.
- Data model: `VariantMap` maps variant → patient → occurrences, and an analysis can belong to several patients through its sequences. An occurrence id therefore does not always name one patient. The lookups hold, per patient, the first occurrence of every variant (`carried_by`); further occurrences of other callers are ignored there (`STORY-004`).
- Cache: there is one table view per session. Two tabs that use different sources alternately rebuild it each time; for about 10,000 variants times up to six patients this is acceptable but worth stating.
- The built-in column name `patient_id` could collide with an annotation of the same name; the column resolution has to decide which wins.

### Decided

- See the head.

### Open

- See the head.
