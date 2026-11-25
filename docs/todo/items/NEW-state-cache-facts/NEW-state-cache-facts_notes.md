# NEW-state-cache-facts — Keep the load facts and the applied filter settings in the session caches

## State

- Goal/Status: Prepared, not discussed yet. (2026-11-25)
- Next step: Decide where the applied settings are kept and approve the wording change of R-CACHE-1. (2026-11-25)
- Open:
  - Settings in the filtered result entry (recommended) and R-CACHE-1 wording (2026-11-25)
  - Whether the SNV entry stores the load response facts as one typed block or as separate fields (2026-11-25)
  - Whether a failure after the filter result was published but before the response was built should leave the applied filter unchanged (2026-11-25)
- Decided:
  - Nothing yet (2026-11-25)
- References: NEW-session-state (notes, spec)

State confirmed after entry 2026-11-25 — Preparation (c561412cace2)

## 2026-11-25 — Preparation

### Discussed

- The options for the settings and their reasons are in the notes of `NEW-session-state` (settings in the filtered result entry recommended; SNV entry rejected because of R-CACHE-4; parsing the fingerprint rejected).
- R-CACHE-1 says the filtered result cache holds "the identity of a filter result only" and lists ids, count, generation, fingerprint, owner. Settings are no data records, but the list is binding, so its wording changes with the owner's approval. Facts about the load (patients, analysis ids, warnings) are small and belong to the dataset's entry; R-CACHE-4 allows lookup data there, and these facts are built before `publish`, outside any lock.
- The 10-minute TTL of the filtered cache against the 30 minutes of the SNV cache is the cost of option (a).
- Today `filter_snv_data` publishes the result before building the response (`FilterResponseView::new`); a failure afterwards leaves the new filter applied.

### Decided

- Nothing.

### Open

- See the head.
