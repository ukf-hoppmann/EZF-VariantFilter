# TASK-010 — Paginierte Filter-API bereitstellen

## State

- Goal/Status: Not started. The filtered-result cache will hold ordered occurrence ids, so a page is a slice of the ids read from the main cache; the UI table (AG Grid, infinite row model) reads pages by offset. (2026-11-18)
- Next step: Wait for `TASK-029` and `TASK-022`; then decide the table sort and table filter design (see Open). (2026-11-18)
- Open:
  - Table sorting: owner leans towards offering only the table sort, with chromosome, start, occurrence id as the default when the table specifies none; recommendation is to sort a view of the id list (keys extracted once, ids as tie-breaker), not to keep a second copy of records (2026-11-18)
  - Table filter: evaluation of the AG Grid filter model on records looked up from the main cache, and the form of the request (reuse the AG Grid filter model or the existing base64 filter JSON of `ezf-ui`) (2026-11-18)
  - Effect of a table filter or sort on COMP_HET pairs (pair stays together or not) (2026-11-18)
- Decided:
  - Pagination is not a prerequisite of the first filter release; it later reads a user-isolated, short-lived result snapshot identified by load id and filter description, never mixed into the raw-data cache (2026-07-27)
  - The snapshot is a list of ordered occurrence ids; a page is built from it by lookup in the main cache (2026-11-17)
  - Offset pagination (`startRow`/`endRow` of the AG Grid infinite row model); cursor pagination is not used (2026-11-18)
  - The page response carries the total count; no separate row-count endpoint like `getViewByProcessIdRowCount` (2026-11-18)
  - Layers: raw cache, then our filter, then the filtered-result cache (ids), then the table filter and sort, then UI display only; resetting the table returns to the filtered-result cache, the original filter stays in force (2026-11-18)
- References: STORY-002 notes (2026-11-17); TASK-029; TASK-022; `ezf-ui` `BaseTable.tsx` and `AgGridFilterAdapter.ts`; `EZF-Backend` `getViewByProcessId` and `getViewByProcessIdRowCount`

State confirmed after entry 2026-11-18 — Pagination as in EZF-Backend and the table layer (44925d36d2e8)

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

## 2026-11-18 — Pagination as in EZF-Backend and the table layer

### Discussed

- How pagination works in the existing EZF-Backend and `ezf-ui`: `BaseTable.tsx` uses the AG Grid community version with the infinite row model (`cacheBlockSize` 100, `pagination`). For every block `getRows` first calls a row-count endpoint (filter without sort and range) and, if the count is not 0, the row endpoint (filter, sort of the first column, `startrow`/`endrow`) and passes both to `successCallback(rows, lastRow)`. The filter travels as base64 JSON in the query string; the backend hands it to the ProcessTracker plugin, which evaluates it in the database layer (not inspected).
- Offset versus cursor: the grid asks for arbitrary blocks, which fits offset; a slice of the id list costs O(1), and the total is `ids.len()`.
- Two separate filter levels. Our filter (own UI, for example DOM, TRIO, gene SHROOM) builds the filtered-result cache. The table filter and sort (for example OMIM = disease) act only on that reduced set and are only a display layer. Resetting the table must return to the filtered-result cache.
- Table sort: only the table sort with chromosome as default, instead of a fixed order plus a table order. Sorting the id list is possible and cheaper than a second copy of records: the id is only 16 bytes, but the sort key is a record value, so the keys are read once per id (decorate, sort, undecorate), not by a lookup per comparison. The filtered-result cache itself stays unchanged (reset); the sorted or filtered list is a separate view of ids. It can be cached per user, snapshot, table filter, and sort, so the blocks of one grid hit the same view. The tie-breaker is always the occurrence id, so offset pages are stable.
- Needs for table sort and filter: a key per column (annotation name and type; missing values last), natural chromosome order (1 to 22, X, Y, MT) instead of text order, the occurrence-to-annotation index of `TASK-022`, and evaluation of the AG Grid filter model (text, number, set) in the backend. The existing UI sorts only by the first sort column.
- Meaning of "same filter structure": only that the table filter request has to be defined; it is separate from our filter and therefore needs no relation to it. Reusing the AG Grid filter model as it is, or the existing base64 JSON, saves an adapter in the UI.

### Decided

- Offset pagination; total count in the page response; no separate count endpoint.
- Layer model: raw cache, our filter, filtered-result cache (ids), table filter and sort, UI display only. The table filter and sort never change the filtered-result cache.

### Open

- Open from 2026-07-27 (offset or cursor) resolved: offset.
- Only the table sort with chromosome default (owner's inclination, not yet decided), and sorting a view of the id list.
- Form and evaluation of the table filter.
- Behaviour of COMP_HET pairs under table filter and sort.
