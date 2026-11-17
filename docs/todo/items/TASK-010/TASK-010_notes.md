# TASK-010 – Notes: Paginierte Filter-API bereitstellen

## State

- Goal/Status: Not started. The filtered-result cache will hold ordered occurrence ids, so a page is a slice of the ids read from the main cache. (2026-11-17)
- Next step: Wait for `NEW-filter-result-ids` and `NEW-filter-setup-cache`. (2026-11-17)
- Open:
  - Offset or cursor pagination (2026-07-27)
- Decided:
  - Pagination is not a prerequisite of the first filter release; it later reads a user-isolated, short-lived result snapshot identified by load id and filter description, never mixed into the raw-data cache (2026-07-27)
  - The snapshot is a list of ordered occurrence ids; a page is built from it by lookup in the main cache (2026-11-17)
- References: STORY-002 notes (2026-11-17); NEW-filter-result-ids; NEW-filter-setup-cache

State confirmed after entry 2026-11-17 — Reference to the cache decision (4df6c8c66244)

## 2026-07-27 — Abgrenzung zur ersten Ausbaustufe

### Discussed
Ob Pagination Voraussetzung für die erste SNV-Filterausbaustufe ist.

### Decided
Pagination ist keine Voraussetzung für die erste Filterausbaustufe. Sie soll
später eine Filterauswertung einmal ausführen und deren vollständiges
Ergebnis getrennt und benutzerisoliert cachen. Dieser kurzlebige
Ergebnis-Snapshot wird durch Load-ID und Filterbeschreibung identifiziert; er
darf den unveränderlichen Rohdaten-Cache nicht mit einem „letzten Filter“
vermischen. Offset- oder Cursor-Pagination greift anschließend nur auf
diesen Snapshot zu.

### Open
Konkrete Pagination-Strategie (Offset vs. Cursor) noch nicht entschieden.

## 2026-11-17 — Reference to the cache decision

### Discussed

- The decision of `STORY-002` (2026-11-17) refines the entry of 2026-07-27: the result snapshot that the pagination reads is only a list of ordered occurrence ids, not a copy of the records. "Complete result" in the earlier entry therefore means the complete list of surviving occurrences, and the records are read from the main cache. A page costs a slice of the ids plus the lookup.

### Decided

- No change of this task's goal or criteria; it builds on the ids and the index.

### Open

- Offset or cursor pagination (from 2026-07-27, still open).
