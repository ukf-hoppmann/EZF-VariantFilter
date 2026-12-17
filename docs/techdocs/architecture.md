# Architecture

<!-- Current state only. History belongs in the daily reports, reasons in the
backlog notes. -->

## Overview

VariantFilter is a Domain plugin of the EZF-Backend plugin system. It loads
SNV data of selected patients from MolgenDB into a per-session cache and
filters it on request. The backend (`UserApi`) owns HTTP, login, and sessions;
the plugin host (Plugin-Platform) owns loading, admission, and lifecycle; the
plugin owns only the business logic behind its four endpoints.

The binding rules are in
[docs/development/architecture.md](../development/architecture.md). The
plugin specification of the backend team is kept as an unchanged copy in
[docs/EZF-Backend_core_rules/](../EZF-Backend_core_rules/README.md).

## Components

| Component | Responsibility | Location |
|---|---|---|
| Plugin entry | `IPlugin` implementation, owns caches and the database capability, lifecycle callbacks | `src/lib.rs` |
| Api | Manifest, endpoint dispatch, request validation, mapping of results and errors to SDK responses | `src/Api/` |
| Application | Load use case with ticket-based publication, the session cache (`raw`, `filtered`, `table_view`, `state` sub-caches), filter engine, table view, filter settings, plugin settings (environment, settings file, defaults) | `src/Application/` |
| Adapters | Molgen database adapter implementing the `SnvLoadSource` port; reader of the settings file implementing the `SettingsFileSource` port | `src/Adapters/` |
| Domain | SNV data model and validation, MOI rules, derived-value resolvers, request/response and filter contract types, the shared error enum `VariantFilterError` | `src/Domain/` |
| Support | Technical helpers (embedded SQL assets) | `src/Support/` |
| SQL | Query for the SNV payload | `sql/snv_loaded.sql` |

Imports point from Api and Adapters to Application and Domain, never back;
only Api, Adapters, and `lib.rs` use the SDK (`PluginContracts`). This is
checked by `tests/implementation/unit/architecture_rules.rs`.

## Data flow

More detailed diagrams (data flow per endpoint, classes, cache) are in [diagrams](diagrams/README.md).

```mermaid
flowchart LR
    Client --> UserApi
    UserApi -->|PluginEndpointRequest + PluginPrincipal| Host[PluginHost]
    Host --> Api
    Api --> Load[Application load]
    Load -->|SnvLoadSource port| Adapter[Molgen adapter]
    Adapter -->|DatabaseContracts| Host
    Host --> MDB[MolgenDB DataSource] --> SQL[(SQL Server)]
    Load --> Cache[(session cache: raw)]
    Api --> Filter[Application filter engine]
    Filter --> Cache
    Filter --> Filtered[(session cache: filtered)]
    Api --> Table[Application table view]
    Table --> Filtered
    Table --> Cache
    Table --> View[(session cache: table_view)]
    Api --> State[Application session state]
    State --> Cache
    State --> Info[(session cache: state)]
    Load --> Info
    Filter --> Info
```

1. `POST /loadSnvData`: Api reads the chosen (patient, analysis) pairs, Application validates them
   and has the adapter check them in one small query (a faulty pair is a 400 and nothing else
   happens), opens a
   load ticket, the adapter queries MolgenDB through the host's database
   capability, Application normalizes and validates the payload and publishes
   it to the `raw` sub-cache of the session cache. A failed load leaves the previous dataset untouched.
2. `POST /filterSnvData`: evaluates `FilterSettings` against the cached
   dataset. The result is the ordered list of surviving occurrence ids; it is
   cached per session and settings (ids only, no records). The response reports
   only the outcome (`source`, `kept_variant_count`, `generation`); the rows are read
   through `GET /getSnvTable`. The filter engine
   builds a list of independent filters from the settings, orders them by cost,
   and runs consecutive per-variant filters in one pass over blocks of
   candidates (on one thread, or on several when `filter.threads` is above 1). Each filter declares the annotations and parents it reads, so a
   request prepares only those for the index patient and the selected parents; the lookup data that depends on the dataset alone is not rebuilt per request (see Data model); the inheritance filter COMP_HET, which needs the whole set, is
   its own stage (see the [filter contract](../development/interfaces/filter-contract.md#engine-structure)).
3. `GET /getSnvState`: reports what the session holds. One snapshot of the session cache
   (running load, dataset entry, and `state`, read under one lock) is turned into the answer by
   `Application::session_state`; no record is copied.
4. `GET /getSnvColumns`: returns the column definition of the loaded dataset with its load
   generation. The definition is built with the lookups when the data is loaded and belongs to
   the `raw` entry; the request only reads it.
5. `GET /getSnvTable`: returns one page of the UI table. A row is a variant (one per SNV class).
   The source follows the session state: without applied filter settings every loaded variant
   (`loaded`), otherwise the variants of the filtered result (`filtered`; built again from the
   settings if it expired). The table's own filter and sort are applied to the rows in
   one pass (all column filters together, then one sort; the default order without a sort); the
   resulting ordered row ids are the table view, kept per session in the `table_view`
   sub-cache (ids only). A page is a slice of the table view; its rows (`variant`, `general`,
   `specific.<patient>`, typed like the columns) are read from the cached dataset by lookup and carry
   the load generation. A new table query or another source replaces the view; the source itself is
   never changed (see the [table view interface](../development/interfaces/table-view.md)).
   `POST /filterSnvData` with the body `null` resets the session to the source `loaded`.

## Data model

One load is held as two related structures (`src/Domain/`): `SnvRawData`, the
authoritative record set aligned with the MolgenDB tables (patients, samples,
sequences, analyses, simple variants, occurrences, and the annotations, each
annotation once and referenced by its variant when all loaded occurrences have it,
otherwise by the occurrence; only the columns the plugin reads), and `VariantMap`, a derived index `variant → patient → occurrences`
that holds IDs only. `SnvDataset::try_from_raw_data` validates the records
before it builds the index, so a dataset exists only complete and consistent;
the load use case publishes it atomically. The lookup data that every filter
request needs and that does not depend on the filter values (`SnvLookups`:
variant to simple variant, SNV identity across patients, the variants each
patient carries, the annotations of an occurrence, the column definition of the table, the distinct annotation
names) is built once during the load, before the publication, and kept with the
dataset in the cache entry. It is dropped with the entry, and a request only
reads it. Annotations are loaded by name
without a closed list; the raw value is always kept, and known names get a
typed interpretation (`Annotation.rs`). The model changes nothing in
MolgenDB.

## State and storage

All state is in memory and belongs to the plugin instance; there is no
process-wide state. It lives in one session cache: one entry per opaque
`session_id` from `PluginPrincipal`, with one owning `user_id` that is checked
for every access, and the sub-caches `raw` (the loaded dataset with its lookup
data), `filtered` (the filtered result, ids only) and `table_view` (the table
view, ids only) and `state` (small facts: the patients and warnings of the load and the
applied filter; no data records). The map of entries is private to the cache; the application
reaches each sub-cache only through its own access, and everything that spans
several sub-caches is done inside the cache: a new load replaces `raw` and
clears the other sub-caches in the same step, a result written for another
dataset than the current one is dropped, `state` is written together with `raw` at a load and
the applied filter together with the filtered result at a filter run, and a failed run changes
neither.

The entry has an idle timer, the session timer (default 30 minutes); when it
runs out the whole entry is removed unless a load is in progress. Each sub-cache
has its own idle timer, a number of minutes or `session` (no timer of its own,
the default), and is cleared alone when it runs out. A load ticket older than
the session timer counts as dead. The number of sessions is bounded, and the
`filtered` and `table_view` sub-caches also by a memory budget each; the `raw`
sub-cache has none (see [configuration](configuration.md)).
`raw` hands out a dataset by shared reference (`Arc`), so reading an entry copies no data; a request keeps the data it started with even if a newer load replaces the entry or the entry is evicted meanwhile, and the data is freed when the last request lets go. The plugin resolves its settings (environment, settings file in the plugin directory, defaults) when the host loads it and rebuilds the cache with the resulting limits. `on_session_closed` clears a session, `on_unload` clears everything. Writes
to `raw` use load tickets with a generation counter, so concurrent or
stale loads cannot overwrite newer data.

## Key decisions

| Decision | Short reason | Reference |
|---|---|---|
| Plugin structure follows the backend cookbook and the sibling plugins ProcessTracker and PatientMaster | One structure for all backend plugins | TASK-014 notes |
| Other repositories (EZF-Backend, Plugin-Platform, Plugin-SDK) are never changed from here; nothing is rebuilt locally | The backend is developed largely without AI | TASK-014 notes |
| Cancellation is checked only at the start of a call | Rule R-CONC-5 (periodic checks at safe points) is clarified and decided, implementation is pending | TASK-016 |
| Data types and the rules that handle them live together in one `Domain/` (no separate `Entities/`); `ImpactSeverity` exists once, in `Domain/Annotation.rs` | Matches the backend cookbook; a data type and its rules belong together in Rust | TASK-015 |
| The filter engine is a factory-built list of filters behind one `IFilter` trait; per-variant filters run bundled in blocks, set-level filters (COMP_HET) as their own stage | New filters are one type plus one factory entry; the pass can run on several threads (`filter.threads`, default 1) without changing results or their order | TASK-025 notes |
| Failures are named by one shared error enum in `Domain`; `Api` translates it once to status, code, and message; the architecture test guards both | The same cause gets the same answer at every endpoint | [error handling](../development/interfaces/error-handling.md), STORY-006 |
