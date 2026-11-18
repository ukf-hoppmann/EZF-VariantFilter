# TASK-010 — Paginierte Filter-API bereitstellen

## State

- Goal/Status: Not started; spec written (`TASK-010_spec.md`), implementation later. The filtered-result cache holds ordered occurrence ids, so a page is a slice of the ids read from the main cache; the UI table (AG Grid, infinite row model) reads pages by offset and sorts and filters through the table. (2026-11-18)
- Next step: Owner reviews the spec; then plan the implementation, starting with the measurement at 50,000 index variants (`TASK-029` and `TASK-022` are completed). (2026-11-18)
- Open:
  - Whether to parallelise the table filter pass over blocks of ids: only after a measurement at the size of the generated trio data (2026-11-18)
  - How the table columns (annotation names) map to `type`, `table`, and `pivot` of the existing filter column entry, and whether the set filter (not in the existing format) is needed (2026-11-18)
- Decided:
  - Pagination is not a prerequisite of the first filter release; it later reads a user-isolated, short-lived result snapshot identified by load id and filter description, never mixed into the raw-data cache (2026-07-27)
  - The snapshot is a list of ordered occurrence ids; a page is built from it by lookup in the main cache (2026-11-17)
  - Offset pagination (`startRow`/`endRow` of the AG Grid infinite row model); cursor pagination is not used (2026-11-18)
  - The page response carries the total count; no separate row-count endpoint like `getViewByProcessIdRowCount` (2026-11-18)
  - Layers: raw cache, then our filter, then the filtered-result cache (ids), then the table filter and sort, then UI display only; resetting the table returns to the filtered-result cache, the original filter stays in force (2026-11-18)
  - Sorting runs only through the table; without a sort from the table the order is chromosome, start, occurrence id (2026-11-18)
  - The table view (third cache) holds only occurrence ids in table order; it is derived from the filtered-result cache plus the table's filter and sort, can be dropped and rebuilt, and the sort keys are read from the main cache while building it, not stored (2026-11-18)
  - There is exactly one table view per user, the latest; every new table filter or sort replaces it, they never stack (2026-11-18)
  - Several column filters of one request are evaluated in a single pass over the ids (AND with early exit, cheapest condition first), not in sequential passes; if parallelised, then over blocks of ids as in `TASK-023`, not per column (2026-11-18)
  - The table filter and sort request keeps the form that `EZF-Backend` and `ezf-ui` already use (`tablefilterquery` with `sorting`, `filtering`, `startrow`, `endrow`, sent as base64 JSON), because the AG Grid table is a reusable component and the filter has to follow it; the page response carries the total count (2026-11-18)
  - The behaviour of COMP_HET pairs under table filter and sort is decided later, with the UI, in `NEW-comp-het-table-view` under the epic `NEW-after-ui` (2026-11-18)
- References: Spec TASK-010_spec.md; STORY-002 notes (2026-11-17); TASK-029; TASK-022; `NEW-comp-het-table-view`; `NEW-after-ui`; `ezf-ui` `BaseTable.tsx` and `AgGridFilterAdapter.ts`; `EZF-Backend` `getViewByProcessId` and `getViewByProcessIdRowCount`

State confirmed after entry 2026-11-18 — Completion criteria adjusted to the spec (dbc380b1baaa)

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

## 2026-11-18 — Sort through the table only; COMP_HET moved to the UI epic

### Discussed

- Owner: sorting runs only through the table, with the chromosome order as the default when the table names none. This resolves the open point of the entry above.
- Table filter: the owner asked what is still to be clarified. Only the request form and the offered columns and filter types; the evaluation itself (read the values by lookup from the main cache, keep the surviving ids) follows from the layer model.
- Owner's picture of three caches: raw cache, cache after our filter (ids), cache after the table filter (for the UI table), the last one made of ids plus the annotations relevant for sorting. Recommendation: the third one holds only ids in table order. The sort keys are read from the main cache through the lookup of `TASK-022` while the view is built and are not kept, so there is no second place for annotation values that could differ from the main cache. The view is derived from the filtered-result cache plus the table's filter and sort, so it can be dropped and rebuilt at any time; it is only kept so that the 100-row blocks of one grid do not repeat the work.
- COMP_HET under table filter and sort is to be looked at later.

### Decided

- Sorting only through the table; default chromosome, start, occurrence id.
- COMP_HET behaviour under table filter and sort goes into the new task `NEW-comp-het-table-view` under the new epic `NEW-after-ui`, together with the other work that waits for the UI (`TASK-007`, `TASK-033`).

### Open

- Open from 2026-11-18 (only the table sort) resolved: decided.
- Open from 2026-11-18 (behaviour of COMP_HET pairs) moved to `NEW-comp-het-table-view`.
- The third cache holds ids only (recommendation, to be confirmed).
- Form of the table filter request and offered columns and filter types.

## 2026-11-18 — Table view: one per user, one pass for several column filters

### Discussed

- Cost of a sort: one lookup per id through the occurrence-to-annotation index of `TASK-022`, then a sort of (key, id) pairs; estimated at milliseconds for 21,000 ids and tens of milliseconds for 100,000 (an estimate, not measured). The cost is paid once per table filter or sort; the 100-row blocks of one grid then read slices of the view. Text keys should be references to the cached values, not copies (as in `TASK-027`).
- Several column filters at once: the owner asked whether they run one after another and whether parallel would be better. They are one request and one pass over the ids; for each id all conditions are checked with early exit. Parallelising over blocks of ids (as in `TASK-023`) is better than over columns: per column each thread would read all ids, the result sets would have to be intersected, and the early exit is lost. At 21,000 to 50,000 ids a pass takes milliseconds, so threads probably only pay off for much larger sets; to be measured.
- AG Grid sends the complete filter model on every change, so typing three filters in a row gives three requests; the UI should debounce the input, and the backend only keeps the latest view.

### Decided

- The table view holds only ids (owner's confirmation of the recommendation).
- One table view per user, the latest; it is always overwritten and never stacked.
- Several column filters in one pass; parallelisation over blocks of ids only if a measurement shows a gain.

### Open

- Open from 2026-11-18 (the third cache holds ids only) resolved: decided.

## 2026-11-18 — Form of the table filter request, measurement, debounce

### Discussed

- Form of the table filter request: the owner wants to take it over from `EZF-Backend` and `ezf-ui`, because the AG Grid table is a reusable component. What exists: `{ tablefilterquery: { type, properties: { sorting, filtering, startrow, endrow }, required } }`, base64-encoded in the query string next to `table=…` and context parameters. `sorting` is only the first sort column (`type`, `column`, `order`). `filtering` has `conjunctions` (between columns, default AND) and `columns` with `type` (`name` or `id`), `table`, `pivot`, and `expression`. An expression is a string such as `contains+abc` or `greaterThanOrEqual+5+AND+lessThanOrEqual+9`; one column carries at most the conditions of the AG Grid filter (one or two, joined by AND or OR). Filter types: text (contains, notContains, equals, notEqual, startsWith, endsWith), number (equals, notEqual, less/greater with or equal, inRange), date, boolean, and blank/notBlank. There is no set filter. `startrow` is 0 or start+1 (1-based), `endrow` is the end row. The backend of the process view hands this JSON to the ProcessTracker plugin; here it is evaluated on the id list instead.
- Measurement: to be made with the generated trio data of `TASK-021` (50,000 index variants) as the first step of the implementation, after the plan is approved and before the method is fixed. What it decides: how the sort keys are read (once per id, then sort the pairs, against a lookup per comparison); whether the pass over the ids is worth threads at this size (blocks of ids as in `TASK-023`); whether text keys as references are fast enough; and how long a rebuild of the table view takes, i.e. whether one view per user is enough without further tuning. The result goes into these notes. Whether a time limit becomes a completion criterion is for the owner.
- Debounce of the table input: a UI matter; it goes into the epic `NEW-after-ui` as the optional task `NEW-table-input-debounce`.

### Decided

- The request form is the existing one (see above); the AG Grid adapter and the base64 JSON builder of `ezf-ui` stay usable as they are.
- The debounce of the UI input is tracked in `NEW-after-ui`.

### Open

- Open from 2026-11-18 (form of the table filter request) resolved: existing form.
- How the table columns (annotation names) map to `type`, `table`, and `pivot`, and whether a set filter is needed.
- Measurement with 50,000 index variants as the first step of the implementation; time limit as a criterion is for the owner.

## 2026-11-18 — Spec written

### Discussed

- The owner asked for everything to be written into the notes and then for the spec; the implementation follows later. The spec describes the layers, the table view (ids only, one per user, derived and droppable), the build in one pass, the sort keys, the page and its bounds, the request form taken over from `EZF-Backend` and `ezf-ui`, failures, memory, the tests, and the docs to change.
- Difference to the completion criteria of this task: they speak of a response with fewer variants, total, and pagination, of an accepted COMP_HET pair containing both variants, and of not sending large results as one JSON document. The spec covers the page and the total; the COMP_HET pair under table filter and sort moves to `NEW-comp-het-table-view`; the criteria themselves are not changed here because changing their meaning is the owner's decision.

### Decided

- The spec is the input for the later plan; it holds no step-by-step plan.

### Open

- Whether the completion criteria of this task are adjusted to the spec (table view, request form, COMP_HET moved).
- Points left to the plan: transport of the table query, endpoint name, matching rules of the expression format, mapping of the columns, and whether the table view reuses the filtered-result machinery (see the spec).

## 2026-11-18 — Completion criteria adjusted to the spec

### Discussed

- The owner approved adjusting the completion criteria to the spec.

### Decided

- The criteria now name the page with ordered ids and total (no separate count endpoint), the cache and error checks, table filter and sort that do not change the filtered result, one table view of ids per user, the existing request format, paging instead of one JSON document, the measurement and the tests. The COMP_HET pair under table filter and sort is removed from this task (`NEW-comp-het-table-view`). Goal unchanged.

### Open

- Open from 2026-11-18 (whether the criteria are adjusted) resolved: adjusted.
- Points left to the plan: transport of the table query, endpoint name, matching rules of the expression format, mapping of the columns, and whether the table view reuses the filtered-result machinery.
