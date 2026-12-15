# Interface: Table view, table columns, and table page (`GET /getSnvTable`, `GET /getSnvColumns`)

<!-- Current state only. -->

## Purpose

The UI table (AG Grid, community version, infinite row model, blocks of 100 rows) shows the SNVs
of a session. It asks for blocks of rows and sends its own filter and sort with every request.
`GET /getSnvTable` answers one block: a page of the table's source after the table's own filter
and sort, with the total row count. A row is a variant (one per SNV class: chromosome, position,
reference, and alternate allele); the variant carries its general annotations once and the
patient-specific annotations of every patient, in the nested form of the column definition. Owner: `Application/table_view/` (query, columns,
build, page), `Application/table_view_cache.rs` (entry and port) with the `table_view` access in
`Application/session_cache/`, `Api` (`src/Api/mod.rs` handler and manifest,
`src/Api/table_request.rs` decoding), and `Domain/SnvFilter.rs` (the wire types of the table
query).

## Columns: GET /getSnvColumns

The UI asks for the columns once per load generation, before the first page. The definition
depends on the dataset alone: `Domain::SnvColumns::build` (`src/Domain/Columns.rs`) builds it in
`SnvLookups::build`, so it is part of the `raw` entry, built in the load before `publish` and
outside any lock (R-CACHE-4, R-CONC-1). The handler only reads it (`SnvLookups::columns`) and
writes it with the generation (`Domain::SnvLoad::SnvColumnsResponse`, borrowed from the entry).

```json
{ "generation": 3, "columns": [
  { "path": ["variant", "chromosome"], "group": "variant", "label": "chromosome", "type": "text" },
  { "path": ["specific", "<patient uuid>", "zygosity"], "group": "specific", "label": "zygosity",
    "type": "enum", "values": ["het", "hom", "loh", "unk"] } ] }
```

- `generation`: the load generation of the dataset; `getSnvTable` is to report the same one, and
  a difference means the UI fetches the columns again.
- `path`: unique; the place of the value in a row and the name of the column in a table query
  (`["variant", field]`, `["general", name]`, `["specific", patient_id, name]`).
- `group`: `variant`, `general`, or `specific`. `label`: the annotation name, or the field name.
- `type`: `number`, `text`, `boolean`, or `enum`, from `annotation_kind`; every name it does not
  know is `text`. Positions are `number`, the other variant fields `text`. `values` only for
  `enum` (zygosity: `het`, `hom`, `loh`, `unk`).
- Content and order: the variant fields (`chromosome`, `start_position`, `end_position`,
  `reference_allele`, `alt_allele`, `variant_type`), the general annotation names alphabetically,
  then for each patient of `SnvLookups::patients()` (patients that carry a variant, by id) every
  patient-specific name alphabetically.
- Errors: `SnvCacheNotFound` (404, nothing loaded), `OwnerMismatch` (403); no new error entry.
  A request never builds anything, so it changes no timer other than the reading of the entry.
- `variant_type` is a text column like the other variant fields; the table query accepts it for
  filter and sort and a row carries it (`TASK-053`).

## Source

The source of the rows follows the session state; there is no request parameter for it. The page
reports it in `source`.

| Source | When | Rows |
|---|---|---|
| `loaded` | the session holds no filter settings (after a load, or after the reset) | every variant a loaded patient carries |
| `filtered` | the session holds filter settings (`state`) | the variants of the surviving occurrences of the filtered result |

If the filtered result has expired while the settings are still held, it is built again from the
settings in the same request. `POST /filterSnvData` with the body `null` is the reset: it drops
the applied filter and the filtered result, so the table shows `loaded` again. The answer of
`POST /filterSnvData` (a filter run or the reset) is `{ "source", "kept_variant_count", "generation" }`
and carries no rows: `source` is `filtered` (`loaded` after the reset), `kept_variant_count` the
count of surviving occurrences (after the reset the count of all loaded occurrences), and
`generation` the load generation of the dataset the outcome refers to, so the UI can tell whether
its columns still fit. The rows come only from `GET /getSnvTable`. A filter settings object without effective entries is not special: its source is
`filtered`.

Layers:

```text
SnvCache (raw data + lookups)
  -> loaded:   all rows (one variant per SNV class)
  -> filtered: our filter (FilterSettings) -> FilteredResultCache: ordered occurrence ids
                                           -> rows of these occurrences, each once
  -> table filter and sort (table query)   -> TableViewCache: ordered row ids (variant ids)
  -> page: a slice of the table view, written from the SnvCache dataset
```

The table filter and sort are separate from our filter: they reduce and order the rows of the
source and never change it. Without a sort the order is the default order: chromosome, start
position, alternate allele, reference allele, then the variant id (which also keeps the pages
stable).

## Use

Request: `GET /getSnvTable?table=...&filter=<base64>`. `filter` is the JSON of `ezf-ui`
(`window.btoa(JSON.stringify(query))`); other parameters are ignored. The decoder
(`Api::table_request::decode_table_query`) also accepts percent-encoding, a `+` read as space,
the URL-safe alphabet, missing padding, and Latin-1 text from `btoa`. No or an empty `filter`
means the first page without filter and sort.

```json
{ "tablefilterquery": { "properties": {
  "sorting":   { "column": ["specific", "<patient uuid>", "n_alt_count"], "order": "desc" },
  "filtering": { "conjunctions": ["AND"], "columns": [
      { "pivot": ["specific", "<patient uuid>", "n_alt_count"], "expression": "greaterThanOrEqual+10+AND+lessThanOrEqual+30" },
      { "pivot": ["general", "sequence_ontology"], "expression": "contains+missense" } ] },
  "startrow":  { "minimum": 101 },
  "endrow":    { "maximum": 200 } } } }
```

- **Columns** are named by their `path` in the row, the one of `GET /getSnvColumns`, as a JSON
  list: in `sorting.column` and in `filtering.columns[].pivot` (`type` and `table` are ignored).
  `["variant", <field>]` for `chromosome`, `start_position`, `end_position`, `reference_allele`,
  `alt_allele`, `variant_type`; `["general", <annotation name>]` for an annotation that is the
  same for every patient (the variant holds it once); `["specific", <patient uuid>,
  <annotation name>]` for a patient-specific annotation (the names configured in
  `annotations.patient_specific`) of that patient. The name is the `annotation_name` of the
  database; the display name is the UI's concern. So the zygosity of the index, the mother, and
  the father are different columns, and a variant field never collides with an annotation of the
  same name. No part of the plugin splits a text, so a name with `:` or `.` is one member of the
  path. The former keys (`variant:<name>`, `general:<name>`, `specific:<patient>:<name>`) are not
  accepted any more: a text instead of a list is not the shape of the query. An unusable path is
  `InvalidTableQuery`: an empty one, one with another number of members than its group has, an
  unknown group or name, a name of the other group, a patient that is not a UUID or not loaded.
  The detail names the shape of the failure, never a member. A patient that does not carry a
  variant has no value in its specific columns.
- **Expressions** are `operator`, `operator+value`, or several joined by `+AND+` / `+OR+`,
  evaluated from left to right. A `+` inside a value is kept: a value ends only at `AND` or `OR`
  followed by an operator. Operators: `contains`, `notContains`, `startsWith`, `endsWith`,
  `equals`, `notEqual`, `lessThan`, `lessThanOrEqual`, `greaterThan`, `greaterThanOrEqual`,
  `blank`, `notBlank`.
- **Typing by column:** positions and integer annotations are numbers (number operators; text
  operators are refused); boolean annotations take `equals`/`notEqual` with true, false, 1, 0;
  the chromosome (`1` to `22`, `X`, `Y`, `MT`), alleles, the variant type (`somatic`, `germline`,
  `tumor only`, `loh`), and the zygosity are text; any other
  annotation is text that may hold numbers, so number operators parse the stored text and a
  value that is not a number matches nothing. Text comparison ignores ASCII case and trims
  white space. `blank` means missing or only white space. There are no date columns and no set
  filter.
- **Conjunctions** between the column filters: `AND` unless the list says `OR`. With only `AND`
  the cheapest column is evaluated first; with `OR` the order is as sent.
- **Sorting:** one column. Numbers sort as numbers, text as text (plain byte order), the
  chromosome in genome order (1 to 22, X, Y, MT), the position as a number. A missing value
  comes last in both directions. Ties are ordered by the variant id; a sort by chromosome
  orders ties by start position first.
- **Several values in one cell:** a general annotation can hold several values of one name (the
  consequence terms in `sequence_ontology`); the same text twice counts once. A column filter
  passes a row when one of the values passes the condition (so `notEqual` and `notContains` pass
  when one value does not match); the sort key is the values in alphabetical order read as one
  text, joined with `, `.
- **Rows:** `startrow.minimum` is 0 or the 1-based first row, `endrow.maximum` the end row; they
  become the zero-based half-open range `[minimum - 1, maximum)` (start 0 for minimum 0 or 1).
  A missing end row means one default page (100 rows) from the start; a page is at most 1000
  rows; an empty or negative range is `InvalidTableQuery`.

Response (`TablePageResponse`, `src/Application/table_view/page.rs`):

```json
{ "source": "filtered", "total": 2, "offset": 0, "generation": 3,
  "rows": [
    { "variant_id": "a3779415-…",
      "variant":  { "chromosome": "1", "start_position": 100001, "end_position": 100001,
                    "reference_allele": "A", "alt_allele": "G", "variant_type": "germline" },
      "general":  { "hugo_symbol": ["TESTGENE1"], "CChange": ["c.101A>G"], "is_hotspot": [false] },
      "specific": { "300bf466-…": { "zygosity": "hom", "t_alt_count": 52, "t_ref_count": 0 } } } ] }
```

- `source` is `loaded` or `filtered`, `total` the number of rows of the table view, `offset` the
  index of its first row on this page, `generation` the load generation of the dataset the rows
  were read from (the UI compares it with the one of `GET /getSnvColumns` and fetches the columns
  again when it differs), `rows` the rows of the page in table order. A start past the end gives an
  empty `rows` with the total. There is no `variant_ids` and no `raw_data`.
- `variant_id` is the row identity (see "Row identity"). `variant`, `general`, and
  `specific.<patient_id>` follow the paths of the column definition: the value of a column sits
  at its `path`, and a general value is a list.
- `general`: per annotation name a list of values. If the patients' values differ, the list is the
  union (the same text once, ordered by text), as filter and sort see it; the load reports it as
  `GENERAL_ANNOTATION_MISMATCH`. An annotation the variant lacks has no key (no `null`).
- `specific`: per patient that carries the variant, per patient-specific name exactly one value
  (`AmbiguousAnnotation` stops a load with more). A patient that does not carry the variant has no
  entry; a carrier without a value for a name has no key for it.
- Types follow the `type` of the column definition (the one mapping `Domain::Cell::of_annotation`,
  built on `interpret_annotation_ref`): `number` is a JSON integer, `boolean` a JSON boolean,
  `enum` the canonical text of the value (`het`, `hom`, `loh`, `unk`, even if the data says
  ` HOM `), `text` the raw text byte for byte. A value that does not fit its type (a zygosity
  outside the four, text in a number or boolean column) is written unchanged as text; the load
  reports it once as `ANNOTATION_VALUE_TYPE_MISMATCH` ([snv-load.md](snv-load.md)). The positions
  are numbers; the other variant fields are text.
- Not in a row: hashes, `created_*`/`changed_*`, samples, sequences, analyses, occurrences. Derived
  fields (MOI outcome, read depth) come with `TASK-033`.
- A row is read by lookup from the dataset of the `raw` sub-cache, for its page only: texts are
  borrowed, nothing is built over the whole dataset, and the `table_view` sub-cache still holds
  row ids only (R-CACHE-1, R-CACHE-4, R-CACHE-5).

## Behavior

- **One view per session.** The `table_view` sub-cache of the session cache keeps the latest table
  view of a session (row ids only, no sort keys, no records; R-CACHE-5). A request with another
  table query, another source, a new filter run, the reset, or a new load makes the stored view
  not match (a new load clears it); the view is then built again from the source in the same
  request and replaces the old one, so switching between the sources builds the view anew.
  Views never stack. Its idle timer (`table_view.ttl_minutes`, default: the session timer)
  and its memory budget (`table_view.max_bytes`) are its own settings.
- **Build.** All column filters are evaluated in one pass over the rows (early exit), the survivors
  keep the order of the source, then one sort (the default order if the query names none) reads the key of every survivor once, sorts the
  (key, id) pairs, and drops the keys. The pass may use `filter.threads` threads over blocks of
  ids; the result does not depend on the thread count. On generated trio data with 50,000 index
  variants (29 annotations each) a build with three column filters and a sort takes about 130 ms
  on one thread and about 40 ms on four; writing a page of 100 rows takes about 5 ms and about
  1.4 MiB of JSON (notes of `TASK-010`; benchmark in `tests/README.md`).
- **Errors:** `InvalidTableQuery` (400), `SnvCacheNotFound` (404), `OwnerMismatch` (403),
  `CacheCapacity` (503); see [error-handling.md](error-handling.md). A filtered result or a view
  of another load generation counts as not found and is built again (R-CACHE-3). Without an
  applied filter the source is `loaded`, so the endpoint never asks for a filter run. When an
  expired filtered result is built again from the applied settings, the filter errors
  (`InvalidFilterRequest`, 400) can occur here as well.
- **Row identity.** The row of an SNV class is its variant with the smallest `variant_id` among
  the variants some loaded patient carries (`SnvLookups::row_of`); a variant id of the same class
  maps to it. The general annotations come from that variant, the specific ones of a patient from
  that patient's first occurrence of the SNV (`SnvLookups::row_specific_ids`).
- **Not handled here:** how a compound-heterozygous pair behaves under a table filter or sort
  (`TASK-035`), the debounce of the UI input (`TASK-036`), the fields shown per row (`TASK-033`).

## Reusable building blocks

| Block | Use |
|---|---|
| `Application::table_view::parse_table_query` | Table query JSON to a typed `TableQuery`, with all checks |
| `Application::table_view::Reader` | Values, filter test (`matches`), and sort key (`key`) of a column for a row, read through the lookups |
| `Application::table_view::loaded_rows`, `filtered_rows` | The rows of the source `loaded`, and of the surviving occurrences of a filtered result |
| `Application::table_view::build_table_view` | Rows of a source after the table filter and sort (default order without a sort) |
| `Application::table_view::TablePageResponse`, `TableRow`, `VariantPart` | A page: source, slice, total, offset, generation, and its rows read by lookup from the dataset |
| `Domain::Cell` | One typed value of a row (number, boolean, text); `Cell::of_annotation(name, raw)` gives it and whether the raw text fits the type |
| `Domain::SnvLookups::columns`, `Domain::SnvColumns` | The column definition of the loaded dataset, built once with the lookups |
| `Domain::SnvLookups::{rows, row_of, patients, row_occurrence, row_specific_ids}` | The rows of the table and their annotations per patient |
| `Application::table_view_cache::TableViewCacheStore` | The per-session table view cache |
| `Application::filter_engine::comparators` | Number, text (equals, contains, starts/ends with), and boolean comparisons shared with the filters |

## Related

- [filter-contract.md](filter-contract.md): the filter whose result the table view reads and the cache layers
- [error-handling.md](error-handling.md), [architecture.md](../architecture.md) rules R-CACHE-1 to R-CACHE-5, R-SEC-3
- Tests: `tests/implementation/unit/table_view/` (query, columns, build, page), `tests/implementation/unit/table_view_cache.rs`, `tests/implementation/unit/table_request.rs`, `tests/implementation/integration/table_endpoint.rs`; columns: `tests/implementation/unit/snv_columns.rs`, `tests/implementation/integration/snv_columns_endpoint.rs`; benchmark `tests/implementation/integration/table_view_benchmark.rs`
