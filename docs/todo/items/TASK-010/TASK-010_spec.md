# TASK-010 – Spec: paged table view of the filtered result

## What and why

The UI shows the filtered SNVs in an AG Grid table (community version, infinite row
model, blocks of 100 rows). The grid asks for blocks by start and end row and sends its
filter and sort with every request. A filter run already leaves the ordered ids of the
surviving occurrences in the filtered-result cache (`TASK-029`); the records are read
from the SNV cache's dataset by id, and the lookups are built once per dataset
(`TASK-022`). This task adds the endpoint that serves one block of rows of that result,
after an optional table filter and sort, without building a copy of any record.

## Layers

```
SNV cache (raw data + lookups)
  -> our filter (FilterSettings)         -> filtered-result cache: ordered occurrence ids
  -> table filter and sort (table query) -> table view: ordered occurrence ids
  -> page: a slice of the table view, written from the SNV cache's dataset
```

- Our filter and the table filter are separate. The table filter and sort only reduce
  and order what our filter left; they never change the filtered-result cache. A table
  without filter or sort shows the filtered result in its own order (chromosome, start
  position, occurrence id). Resetting the table returns to that result; the filter
  settings stay in force.
- Sorting happens only through the table. Without a sort from the table the order is
  the default one above.
- Records are never copied into either id list (R-CACHE-1). Values the table needs for
  sorting and filtering are read from the SNV cache's dataset through the lookups
  (R-CACHE-4).

## Design

- **Table view (third cache):** a list of occurrence ids in table order, in the same
  shape and under the same rules as the filtered-result entry: session key, user id, the
  load generation of the dataset, the fingerprint of the filtered result it derives
  from, a fingerprint of the table query without the row range (filter and sort), the
  ordered ids, the count, the creation time. It holds no sort keys and no records.
- **One per user, never stacked:** the entry of a session is replaced whenever a request
  brings another table query. It is keyed like the filtered-result cache (session key,
  owner check R-SEC-3); the SNV cache is one dataset per session of a user, so this is
  one per user in practice (a user with several sessions holds one view per session).
- **Derived and droppable:** the table view is a function of the filtered-result entry
  and the table query. A request carries the complete table query, so a missing,
  evicted, or outdated view is rebuilt from the filtered-result entry in the same
  request. A view whose generation or filtered-result fingerprint differs from the
  current ones counts as not found (R-CACHE-3). Other requests with the same table query
  (the next blocks of the same grid) read the existing view.
- **Build:** one pass over the ids of the filtered result. For every id all column
  conditions are checked (early exit, the cheapest and most selective condition first);
  several column filters are therefore one pass, not sequential passes. The survivors
  are then sorted: the sort key of every id is read once, the pairs (key, id) are
  sorted, and the keys are dropped; the id is the final tie-breaker so that offset pages
  are stable. Without a table sort the order of the filtered result is kept and no sort
  runs. Text keys are references to the cached values, not copies. Whether the pass
  uses threads (over blocks of ids, as in `TASK-023`, never per column) is decided by the
  measurement below.
- **Sort keys:** numeric columns compare as numbers, text columns as text, the
  chromosome by the chromosome ordering (1 to 22, X, Y, MT), the position as a number;
  an occurrence without a value for the column comes last, in both directions; an integer
  annotation that does not read as a number counts as missing. Text is compared in plain
  byte order. A sort by chromosome orders equal chromosomes by start position first, so the
  column shows its positions in order. One sort column only (the format of the UI carries
  the first sort column).
- **Page:** the slice `[start, end)` of the table view, taken with zero-based, half-open
  bounds. The request carries the UI's bounds: `startrow` is 0 or start + 1 and `endrow`
  is the end row, so the start is `minimum - 1` for a minimum above 0, and the end is the
  maximum, both clamped to the length. A missing end row means one default page of 100 rows
  from the start; a page has at most 1000 rows; an empty or negative range is a bad request.
  The response is written from the dataset by the
  ids of the slice (the borrowed view of `TASK-029`, applied to the slice) while the
  request holds the dataset reference (R-CACHE-2, R-CONC-1). It has the shape of the
  unfiltered data for those occurrences, the ordered ids of the page so that the UI can
  order the rows, `total`, the length of the table view, and `offset`, the index of the
  first row of the page. There is no separate row-count
  endpoint. The fields shown per row are decided in `TASK-033`; they are one lookup each.
- **Request form:** the table query of `EZF-Backend` and `ezf-ui` is taken over, because
  the AG Grid table is reusable and the filter has to follow it:
  `{ tablefilterquery: { type, properties: { sorting, filtering, startrow, endrow },
  required } }`, sent base64-encoded as the `filter` parameter of `GET /getSnvTable`, so the
  UI table component stays unchanged. The request has no load id; a stale load is found
  through the load generation. `sorting` has `column` and `order`. `filtering` has
  `conjunctions` between the columns (default AND) and `columns`, each named by `pivot`
  (`type` and `table` are ignored) with an `expression`. An expression is `op`, `op+value`, or `op+value+AND|OR+op+value`
  (a range is two conditions joined by AND). Operators: text `contains`, `notContains`,
  `equals`, `notEqual`, `startsWith`, `endsWith`; number `equals`, `notEqual`,
  `lessThan`, `lessThanOrEqual`, `greaterThan`, `greaterThanOrEqual`; boolean `equals` and
  `notEqual`; `blank` and `notBlank` for all. There are no date columns and no set filter.
- **Failures:** a missing filtered result (no filter run in the session), a stale load or
  generation, a foreign owner, an unknown column, an unparsable expression, or a value of
  the wrong type are reported through the shared error enum with the matching status
  (R-ERR-1, R-ERR-2): causes on the caller's side are bad requests, a missing or stale
  cache is not found, none of them panic (R-ERR-3).
- **Memory:** an id costs 16 bytes. The entry is counted like the filtered-result entry
  and bounded by the same kind of policy (idle TTL, session count, budget, R-CONC-4).

## Decided in the implementation

- **Transport:** `GET /getSnvTable` with the base64 JSON of the UI in the `filter` query
  parameter (other parameters are ignored), because `BaseTable.tsx` passes a finished URL
  string to a lazy query trigger and then needs no change. The decoder accepts
  percent-encoding, a `+` read as space, the URL-safe alphabet, missing padding, and Latin-1
  text from `btoa`. No or an empty `filter` means the first page without filter and sort.
- **Columns:** `pivot` is the column name: `chromosome`, `start_position`, `end_position`,
  `reference_allele`, `alt_allele`, or an annotation name of the loaded dataset; another name is
  a bad request. Positions and integer annotations are numbers, boolean annotations take
  `equals`/`notEqual` with true, false, 1, 0, the chromosome, alleles, and zygosity are text, and
  any other annotation is text that number operators read as a number (a value that is not a
  number matches nothing). Number operators on text-only columns, and text operators on numbers
  and booleans, are bad requests.
- **Matching:** text comparison ignores ASCII case and trims white space; `blank` is a missing
  value or only white space; a missing value passes only `blank`; `conjunctions` combine from
  left to right with early exit; a `+` inside a value is kept (a value ends only at `AND` or `OR`
  followed by an operator).
- **Cache:** a sibling store `table_view_cache.rs` next to `filtered_cache.rs`, with the limits
  of the filtered-result cache and a budget of its own; the ids are shared by `Arc`, so a read
  copies no list. R-CACHE-5 states the rule.
- **Errors:** two new entries, `InvalidTableQuery` (400) and `FilteredResultNotFound` (404);
  the other failures reuse existing entries.
- **Threads:** the pass uses `filter.threads` threads over contiguous parts of the ids (default
  1); the result does not depend on the thread count.

## Measurement

On generated trio data (50,000 index variants, 29 annotations each, release build, 4 cores):
reading the key once per id and sorting the pairs took 46 to 125 ms for a numeric column and
77 ms for a text column; reading the key again at every comparison took 430 to 1,270 ms for
numbers and 720 ms for text (5 to 10 times slower); the filter pass over all ids took 51 to 83 ms
on one thread (1, 3, or 5 conditions) and 13 to 25 ms on four; the filter engine's projection took
about 280 ms and was not used. The production build with three column filters and a sort took
about 130 ms on one thread and 37 ms on four; a page of 100 rows took about 5 ms to write and
about 1.4 MiB of JSON. Benchmark: `tests/README.md`.

## What changes in the existing code and tests

- A new table-view cache entry and store next to `filtered_cache.rs`; a new endpoint in
  `Api`; a parser for the table query and a column accessor over the lookups in
  `Application`.
- The borrowed response view of `TASK-029` gets a form that writes only a given id slice;
  its shape for the written occurrences does not change.
- `GET /getSnvCache` and `POST /filterSnvData` keep their behaviour. The complete
  response of `POST /filterSnvData` stays until the owner decides otherwise.
- Tests: unit tests for the query parser (every operator, ranges, bad input), for the
  sort keys (numbers, text, chromosome order, missing values last, tie-breaker), for the
  row bounds (0, start + 1, beyond the end, empty result); implementation tests for pages
  that cover the table view exactly once without overlap, for a table query that matches
  nothing (total 0), for replacement of the view by a new query, and for rebuilding after
  eviction; API tests for validation, pagination, missing and stale cache, and user
  isolation. A test checks that a page equals the matching slice of the complete filter
  response.
- Docs: `docs/development/interfaces/filter-contract.md` (cache layers, the table view,
  the open-work line) and the technical interface docs.

## Constraints

R-CACHE-1..4, R-CONC-1, R-CONC-4, R-SEC-3, R-ERR-1..3. After 2026-11-24, R-CONC-5
requires the owner's clarification before `Application/filter_engine` or `Api` change.

## Not in scope

- Behaviour of COMP_HET pairs under table filter and sort (`TASK-035`).
- Debounce of the table input in the UI (`TASK-036`).
- Which fields the table shows per row (`TASK-033`); explicit analysis selection
  (`TASK-007`).
- A set filter, more than one sort column, cursor pagination.
- The UI itself.
