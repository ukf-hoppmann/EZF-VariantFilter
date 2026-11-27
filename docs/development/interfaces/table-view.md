# Interface: Table view and table page (`GET /getSnvTable`)

<!-- Current state only. -->

## Purpose

The UI table (AG Grid, community version, infinite row model, blocks of 100 rows) shows the
filtered SNVs. It asks for blocks of rows and sends its own filter and sort with every request.
`GET /getSnvTable` answers one block: a page of the filtered result after the table's own filter
and sort, with the total row count. Owner: `Application/table_view/` (query, columns, build, page),
`Application/table_view_cache.rs` (entry and port) with the `table_view` access in `Application/session_cache/`, `Api` (`src/Api/mod.rs` handler and manifest,
`src/Api/table_request.rs` decoding), and `Domain/SnvFilter.rs` (the wire types of the table
query).

Layers:

```text
SnvCache (raw data + lookups)
  -> our filter (FilterSettings)         -> FilteredResultCache: ordered occurrence ids
  -> table filter and sort (table query) -> TableViewCache: ordered occurrence ids
  -> page: a slice of the table view, written from the SnvCache dataset
```

The table filter and sort are separate from our filter: they reduce and order the result of
our filter and never change it. Without a table query the order is the filtered result's own
(chromosome, start position, occurrence id).

## Use

Request: `GET /getSnvTable?table=...&filter=<base64>`. `filter` is the JSON of `ezf-ui`
(`window.btoa(JSON.stringify(query))`); other parameters are ignored. The decoder
(`Api::table_request::decode_table_query`) also accepts percent-encoding, a `+` read as space,
the URL-safe alphabet, missing padding, and Latin-1 text from `btoa`. No or an empty `filter`
means the first page without filter and sort.

```json
{ "tablefilterquery": { "properties": {
  "sorting":   { "column": "n_alt_count", "order": "desc" },
  "filtering": { "conjunctions": ["AND"], "columns": [
      { "pivot": "n_alt_count", "expression": "greaterThanOrEqual+10+AND+lessThanOrEqual+30" },
      { "pivot": "sequence_ontology", "expression": "contains+missense" } ] },
  "startrow":  { "minimum": 101 },
  "endrow":    { "maximum": 200 } } } }
```

- **Columns** are named by `pivot` (`type` and `table` are ignored): the built-ins `chromosome`,
  `start_position`, `end_position`, `reference_allele`, `alt_allele`, or any annotation name of
  the loaded dataset. Another name is `InvalidTableQuery`.
- **Expressions** are `operator`, `operator+value`, or several joined by `+AND+` / `+OR+`,
  evaluated from left to right. A `+` inside a value is kept: a value ends only at `AND` or `OR`
  followed by an operator. Operators: `contains`, `notContains`, `startsWith`, `endsWith`,
  `equals`, `notEqual`, `lessThan`, `lessThanOrEqual`, `greaterThan`, `greaterThanOrEqual`,
  `blank`, `notBlank`.
- **Typing by column:** positions and integer annotations are numbers (number operators; text
  operators are refused); boolean annotations take `equals`/`notEqual` with true, false, 1, 0;
  the chromosome (`1` to `22`, `X`, `Y`, `MT`), alleles, and the zygosity are text; any other
  annotation is text that may hold numbers, so number operators parse the stored text and a
  value that is not a number matches nothing. Text comparison ignores ASCII case and trims
  white space. `blank` means missing or only white space. There are no date columns and no set
  filter.
- **Conjunctions** between the column filters: `AND` unless the list says `OR`. With only `AND`
  the cheapest column is evaluated first; with `OR` the order is as sent.
- **Sorting:** one column. Numbers sort as numbers, text as text (plain byte order), the
  chromosome in genome order (1 to 22, X, Y, MT), the position as a number. A missing value
  comes last in both directions. Ties are ordered by the occurrence id; a sort by chromosome
  orders ties by start position first.
- **Rows:** `startrow.minimum` is 0 or the 1-based first row, `endrow.maximum` the end row; they
  become the zero-based half-open range `[minimum - 1, maximum)` (start 0 for minimum 0 or 1).
  A missing end row means one default page (100 rows) from the start; a page is at most 1000
  rows; an empty or negative range is `InvalidTableQuery`.

Response: `{ "total", "offset", "occurrence_ids", "raw_data" }`. `total` is the number of rows
of the table view, `offset` the index of its first row on this page, `occurrence_ids` the page's
ids in table order, and `raw_data` the records of these occurrences in the shape of the unfiltered
data (tables keyed by id, so the order is in `occurrence_ids`). A start past the end gives an
empty page with the total.

## Behavior

- **One view per session.** The `table_view` sub-cache of the session cache keeps the latest table
  view of a session (ids only, no sort keys, no records; R-CACHE-5). A request with another table
  query, a new filter run, or a new load makes the stored view not match (a new load clears it);
  the view is then built again from the filtered result in the same request and replaces the old
  one. Views never stack. Its idle timer (`table_view.ttl_minutes`, default: the session timer)
  and its memory budget (`table_view.max_bytes`) are its own settings.
- **Build.** All column filters are evaluated in one pass over the ids (early exit), the survivors
  keep the filtered result's order, then one sort reads the key of every survivor once, sorts the
  (key, id) pairs, and drops the keys. The pass may use `filter.threads` threads over blocks of
  ids; the result does not depend on the thread count. On generated trio data with 50,000 index
  variants (29 annotations each) a build with three column filters and a sort takes about 130 ms
  on one thread and about 40 ms on four; writing a page of 100 rows takes about 5 ms and about
  1.4 MiB of JSON (notes of `TASK-010`; benchmark in `tests/README.md`).
- **Errors:** `InvalidTableQuery` (400), `FilteredResultNotFound` (404), `SnvCacheNotFound`
  (404), `OwnerMismatch` (403), `CacheCapacity` (503); see [error-handling.md](error-handling.md).
  A filtered result of another load generation counts as not found (R-CACHE-3).
- **Not handled here:** how a compound-heterozygous pair behaves under a table filter or sort
  (`TASK-035`), the debounce of the UI input (`TASK-036`), the fields shown per row (`TASK-033`).

## Reusable building blocks

| Block | Use |
|---|---|
| `Application::table_view::parse_table_query` | Table query JSON to a typed `TableQuery`, with all checks |
| `Application::table_view::Reader` | Value, filter test (`matches`), and sort key (`key`) of a column for an occurrence, read through the lookups |
| `Application::table_view::build_table_view` | Ids of a filtered result after the table filter and sort |
| `Application::table_view::TablePageResponse` | A page: slice, total, offset, and the records written by `SurvivorsView` |
| `Application::table_view_cache::TableViewCacheStore` | The per-session table view cache |
| `Application::filter_engine::comparators` | Number, text (equals, contains, starts/ends with), and boolean comparisons shared with the filters |

## Related

- [filter-contract.md](filter-contract.md): the filter whose result the table view reads and the cache layers
- [error-handling.md](error-handling.md), [architecture.md](../architecture.md) rules R-CACHE-1 to R-CACHE-5, R-SEC-3
- Tests: `tests/implementation/unit/table_view/` (query, columns, build, page), `tests/implementation/unit/table_view_cache.rs`, `tests/implementation/unit/table_request.rs`, `tests/implementation/integration/table_endpoint.rs`; benchmark `tests/implementation/integration/table_view_benchmark.rs`
