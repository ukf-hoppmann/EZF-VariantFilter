# TASK-010 — Paginierte Filter-API bereitstellen

## State

- Goal/Status: Not started. The filtered-result cache will hold ordered occurrence ids, so a page is a slice of the ids read from the main cache. (2026-11-17)
- Next step: Wait for `NEW-filter-result-ids` and `NEW-filter-setup-cache`. (2026-11-17)
- Open:
  - Offset or cursor pagination (2026-11-17)
- Decided:
  - A page is built from the ordered ids of the filtered-result cache by lookup in the main cache; the row order is defined by `NEW-filter-result-ids` (2026-11-17)
- References: STORY-002 notes (2026-11-17); NEW-filter-result-ids; NEW-filter-setup-cache

State confirmed after entry 2026-11-17 — Reference to the cache decision (2b5cb52bc341)

## 2026-11-17 — Reference to the cache decision

### Discussed

- The decision of `STORY-002` (2026-11-17) that a filter result is only a list of occurrence ids affects this task: it needs no copy of the records, and a page costs a slice of the ids plus the lookup.

### Decided

- No change of this task's goal or criteria; it builds on the ids and the index.

### Open

- Offset or cursor pagination.
