# TASK-010 — Paginierte Filter-API bereitstellen

## State

- Goal/Status: Implemented and verified (all tests pass, measurement documented); `GET /getSnvTable` serves pages of the filtered result after the table's own filter and sort from a per-session table view of ids. Awaiting the owner's confirmation. (2026-11-18)
- Next step: Owner confirms or asks for changes; then merge the branch to `main`, write the daily report, and decide the release (minor, `0.11.0`). (2026-11-18)
- Open:
  - A page of 100 rows is about 1.4 MiB of JSON with 29 annotations per occurrence; which fields a row carries is `TASK-033` (2026-11-18)
  - Annotations without a known type that hold numbers sort as text; typed column metadata comes with the UI columns (`TASK-033`) (2026-11-18)
  - Whether a time limit becomes a criterion: not set; the build takes about 130 ms on one thread at 50,000 index variants (2026-11-18)
  - After 2026-11-24 `R-CONC-5` requires the owner's clarification before further changes to `Api` or `Application/filter_engine` (2026-11-18)
- Decided:
  - Pagination reads the filtered result of the current load and never changes it; layers: SNV cache, our filter, filtered-result cache (ids), table filter and sort, table view (ids) (2026-11-18)
  - Offset pagination by the UI's `startrow`/`endrow`; the response carries `total` and `offset`; no row-count endpoint (2026-11-18)
  - Sorting runs only through the table; without it the order is chromosome, start position, occurrence id (2026-11-18)
  - The table view holds ids only, one per session (the latest, replaced by every new table query), derived and rebuilt in the request when missing or outdated; rule R-CACHE-5 (2026-11-18)
  - Several column filters run in one pass over the ids, then one sort reads each key once; ids are the last tie-breaker (2026-11-18)
  - The request form of `EZF-Backend` and `ezf-ui` is taken over: `GET /getSnvTable` with the base64 `filter` parameter, so `BaseTable.tsx` stays unchanged (2026-11-18)
  - `pivot` names the column (built-ins or annotation names); text comparison ignores ASCII case; missing values come last (2026-11-18)
  - `MT` is a chromosome (genome order 1 to 22, X, Y, MT) (2026-11-18)
  - The behaviour of COMP_HET pairs under table filter and sort is decided later with the UI in `TASK-035` under `EPIC-004`; the UI input debounce is `TASK-036` (2026-11-18)
- References: Spec TASK-010_spec.md; docs `table-view.md` (development interfaces); `TASK-029`; `TASK-022`; `TASK-033`; `TASK-035`; `TASK-036`; `EPIC-004`; `ezf-ui` `BaseTable.tsx`; `EZF-Backend` `getViewByProcessId`

State confirmed after entry 2026-11-18 — Implementation and measurement (8bbbfb1b697f)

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
- COMP_HET behaviour under table filter and sort goes into the new task `TASK-035` under the new epic `EPIC-004`, together with the other work that waits for the UI (`TASK-007`, `TASK-033`).

### Open

- Open from 2026-11-18 (only the table sort) resolved: decided.
- Open from 2026-11-18 (behaviour of COMP_HET pairs) moved to `TASK-035`.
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
- Debounce of the table input: a UI matter; it goes into the epic `EPIC-004` as the optional task `TASK-036`.

### Decided

- The request form is the existing one (see above); the AG Grid adapter and the base64 JSON builder of `ezf-ui` stay usable as they are.
- The debounce of the UI input is tracked in `EPIC-004`.

### Open

- Open from 2026-11-18 (form of the table filter request) resolved: existing form.
- How the table columns (annotation names) map to `type`, `table`, and `pivot`, and whether a set filter is needed.
- Measurement with 50,000 index variants as the first step of the implementation; time limit as a criterion is for the owner.

## 2026-11-18 — Spec written

### Discussed

- The owner asked for everything to be written into the notes and then for the spec; the implementation follows later. The spec describes the layers, the table view (ids only, one per user, derived and droppable), the build in one pass, the sort keys, the page and its bounds, the request form taken over from `EZF-Backend` and `ezf-ui`, failures, memory, the tests, and the docs to change.
- Difference to the completion criteria of this task: they speak of a response with fewer variants, total, and pagination, of an accepted COMP_HET pair containing both variants, and of not sending large results as one JSON document. The spec covers the page and the total; the COMP_HET pair under table filter and sort moves to `TASK-035`; the criteria themselves are not changed here because changing their meaning is the owner's decision.

### Decided

- The spec is the input for the later plan; it holds no step-by-step plan.

### Open

- Whether the completion criteria of this task are adjusted to the spec (table view, request form, COMP_HET moved).
- Points left to the plan: transport of the table query, endpoint name, matching rules of the expression format, mapping of the columns, and whether the table view reuses the filtered-result machinery (see the spec).

## 2026-11-18 — Completion criteria adjusted to the spec

### Discussed

- The owner approved adjusting the completion criteria to the spec.

### Decided

- The criteria now name the page with ordered ids and total (no separate count endpoint), the cache and error checks, table filter and sort that do not change the filtered result, one table view of ids per user, the existing request format, paging instead of one JSON document, the measurement and the tests. The COMP_HET pair under table filter and sort is removed from this task (`TASK-035`). Goal unchanged.

### Open

- Open from 2026-11-18 (whether the criteria are adjusted) resolved: adjusted.
- Points left to the plan: transport of the table query, endpoint name, matching rules of the expression format, mapping of the columns, and whether the table view reuses the filtered-result machinery.

## 2026-11-18 — Implementation and measurement

### Discussed

- The owner approved the plan (transport, column mapping, matching rules, `R-CACHE-5`, the two new error entries, the cache limits) and asked for the implementation in one go; `MT` stays in the chromosome order.
- Measurement first, on generated trio data (50,000 index variants, 29 annotations, release, 4 cores): keys read once per id and sorted as pairs took 46 to 125 ms (numbers) and 77 ms (text); a read at every comparison took 430 to 1,270 ms and 720 ms; the filter pass over all ids took 51 to 83 ms on one thread and 13 to 25 ms on four; the projection of the filter engine took about 280 ms. Method chosen: keys once with a direct scan of the occurrence's annotations, no projection, threads through `filter.threads` (default 1). Production code at 50,000: three column filters and a sort about 130 ms on one thread, 37 ms on four; a page of 100 rows about 5 ms and 1.4 MiB.
- Differences from the plan while building: the cache has no environment keys of its own, it takes the limits of the filtered-result cache (budget of its own); a sort by chromosome orders ties by start position first so the column shows positions in order (the test of the plan only broke ties by id); an empty range is a bad request; a missing end row means one page of 100 rows and a page has at most 1000 rows; `Chromosome` got the variant `MT` (the data model had only 1 to 22, X, Y, so a database value `MT` could not be read before).
- Built: wire types in `Domain/SnvFilter.rs`; `Application/table_view/` (query, columns, build, page); `Application/table_view_cache.rs`; `Api/table_request.rs`; `GET /getSnvTable`; the error entries `InvalidTableQuery` and `FilteredResultNotFound`; text comparisons (contains, starts with, ends with) in `comparators.rs`; rule `R-CACHE-5` and its test; docs (`table-view.md`, filter contract, error handling, technical docs, README); benchmark `table_view_benchmark`.
- Tests: 36 unit tests of the table view, 10 of the cache, 5 of the request decoding, 13 endpoint tests through the plugin (pages cover the result exactly once, the page of the whole result equals the complete filter response, the view is replaced by another table query, a new filter run and a reload make the view outdated, owner and session isolation, invalid queries), plus the extended comparator, domain, error translation, and architecture tests; the whole suite passes. Not run: the owner's functional tests; no check with the real database or the UI.

### Decided

- Implementation as described; the criteria of this task are met and the item is set to `Awaiting confirmation`.

### Open

- Open from 2026-11-18 (form of the table query, columns, filter types, measurement) resolved.
- Page size and typed columns with `TASK-033`; whether a time limit becomes a criterion is the owner's decision.
