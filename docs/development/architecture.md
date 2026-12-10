# Architecture rules

<!-- Binding architecture of this project. Always English; MUST, SHOULD, and
MAY have their RFC 2119 meaning. Keep this file short: rules that apply to the
whole project only. Rules for one area go into a scope file. A rule that can
be checked mechanically names its test, e.g. "Enforced by:
tests/architecture/test_layers.py". -->

VariantFilter is a Domain plugin of the EZF-Backend plugin system. The binding
plugin specification is the backend's Domain plugin cookbook together with its
REST API and database plugin architecture documents. Unchanged copies live in
[docs/EZF-Backend_core_rules/](../EZF-Backend_core_rules/README.md) (source
and update rules in its README); they are never edited here. The rules below
make the points that matter for this repository explicit and checkable. If
this file and those documents disagree, the AI names the conflict; it does not
resolve it alone.

## Rules

### 1. Boundary to other repositories

- **R-EXT-1 (MUST):** The AI never changes the repositories EZF-Backend,
  Plugin-Platform, or Plugin-SDK — not from this work, not on its own
  initiative, not as a "small fix". Reading them is allowed.
- **R-EXT-2 (MUST):** Functionality that belongs to the SDK, the host, or the
  backend is never rebuilt, copied, or worked around inside this plugin (no
  copied contract or ABI types, no own HTTP, auth, or database driver code,
  no local substitute for a missing SDK feature).
- **R-EXT-3 (MUST):** If a change here needs anything from those repositories
  (a new SDK type, a host behavior, a new required endpoint in the backend),
  the AI stops and puts the need in front of the project owner for
  clarification. Implementation continues only after the owner's decision.
- **R-EXT-4 (MUST):** `PluginContracts` is used only as an immutable Git pin
  in `Cargo.toml`. The pin MUST match the SDK revision of the backend's
  `Plugin-Platform/Plugin-SDK` submodule; it is advanced only together with
  the backend. Contract versioning is the SDK's concern and is not repeated
  here.

### 2. Plugin structure and dependency direction

The plugin follows the shape of the cookbook and of the sibling plugins
ProcessTracker and PatientMaster.

| Module | Responsibility | May import | MUST NOT import |
|---|---|---|---|
| `lib.rs` | `IPlugin` implementation, `declare_plugin!`, ownership of plugin state | `Api`, cache types of `Application`, SDK | — |
| `Api` | Manifest, endpoint dispatch, decoding/validation of requests, mapping to SDK responses and errors, wiring of adapters | `Application`, `Domain`, `Adapters`, `PluginContracts` | — |
| `Application` | Use cases, caches, filter engine; I/O only through port traits defined here | `Domain` | `Api`, `Adapters`, `Support`, `PluginContracts`, `DatabaseContracts` |
| `Adapters` | Implementations of `Application` ports (database access) | `Application` (ports), `Domain`, `Support`, `PluginContracts`, `DatabaseContracts` | `Api` |
| `Domain` | Data types (structs, enums, including the filter and load contract types) and the rules that create, validate, and transform them | `std`, `serde`, `chrono`, `uuid` and similar libraries | every other module, the SDK |
| `Support` | Technical helpers without business logic | — | every other module |

- **R-LAYER-1 (MUST):** Imports follow the table above.
  Enforced by: `tests/implementation/unit/architecture_rules.rs`.
- **R-LAYER-2 (MUST):** `Support` is used only by `Adapters`.
  Enforced by: `tests/implementation/unit/architecture_rules.rs`.
- **R-LAYER-3 (MUST):** Inside `Domain`, the model and rule files (all except
  `SnvFilter.rs` and `SnvLoad.rs`, which hold the request, response, and filter
  contract types) do not use those contract types. A change of the REST format
  therefore does not reach the rules.
  Enforced by: `tests/implementation/unit/architecture_rules.rs`.
- **R-LAYER-4 (MUST):** Tests live only under `tests/`; `src/` contains no
  test modules (`#[cfg(test)]`, `#[test]`).
  Enforced by: `tests/implementation/unit/architecture_rules.rs`
  (`source_files_contain_no_tests`).

### 3. Plugin contract

- **R-API-1 (MUST):** Endpoints are declared only through `PluginManifest` in
  `Api`. Paths are relative (no `baseUrlExtension`); query parameters,
  `consumes`, and the body limit are declared in the endpoint descriptor. No
  second route table anywhere.
- **R-API-2 (MUST):** No Rocket or other HTTP framework, no cookies, no
  identity-provider tokens in the plugin. The plugin uses only
  `PluginPrincipal`. `session_id` is a cache key only — never used as a
  credential and never logged.
- **R-API-3 (MUST):** Failures are returned as `PluginEndpointError` with a
  4xx/5xx status and a stable code. Never HTTP 200 with `null` or with an
  error object in a success body; 204 has an empty body. User message and
  diagnostic detail stay separate.
- **R-API-4 (MUST):** Database access only through the host capability taken
  over in `on_load_with_host` and used via `with_database_executor` /
  `execute_database_query`, with typed `DatabaseContracts` requests and bound
  parameters. SQL text comes only from the embedded assets under `sql/`, never
  from request strings. No dependency on MolgenDB or a database driver.

### 4. State and concurrency

The host may call one plugin instance from several threads at the same time.

- **R-CONC-1 (MUST):** A lock is never held across database access, filter
  computation, or other long work. Take the needed data out under a short
  lock, release it, then work. An exception needs a justification in a code
  comment.
- **R-CONC-2 (MUST):** State that concurrent requests can write uses the
  ticket pattern of the `raw` access in `Application/session_cache/` (`begin_load` / `publish` /
  `abort_load`, generation counter, stale-load detection).
- **R-CONC-3 (MUST):** No process-wide state (`static` with interior
  mutability, `OnceLock`, `thread_local`). State belongs to the plugin
  instance; `clone()` / `to_box()` create an independent instance without
  session data.
  Enforced by: `tests/implementation/unit/architecture_rules.rs`.
- **R-CONC-4 (MUST):** Session state is bounded by the session timer, the
  sub-cache timers and the number of sessions (`SessionCachePolicy`) and
  cleared in `on_session_closed` and `on_unload`; in-flight loads are not
  evicted. The `raw` sub-cache has deliberately no byte budget while datasets stay at about 10,000 index
  variants (owner decision 2026-11-18); a load logs its variant count and the
  session count and warns above 10,000 variants. A memory crash is the signal
  to introduce a budget.
- **R-CONC-5 (MUST):** The host MAY send a cancellation at any time; the
  plugin MUST check the token (`is_cancelled()`) at the start and at safe
  points of long operations (SNV load, filtering) and then stop on its own
  and in an orderly way. After a detected cancellation nothing is published
  and no cache is overwritten, so the previous state stays intact; a running
  load ends with `abort_load`; the response reports the cancellation as
  `PluginEndpointError` 499 `plugin_cancelled`. `Application` receives the
  token through its own port, not as an SDK type. Clarified by the project
  owner on 2026-11-23 (TASK-016).

- **R-CACHE-1 (MUST):** The
  `filtered` sub-cache holds the identity of a filter result only: the ordered
  ids of the surviving occurrences, their count, the load generation of the
  dataset they refer to, the settings fingerprint, and the owner. It holds no
  copy of data records (no `SnvRawData`, no JSON tree). A response or a page of
  it is built from the dataset of the `raw` sub-cache by lookup of these ids. Values the
  dataset holds (for example the zygosity) are looked up, not copied into the
  result. Facts the filter derives and the dataset does not hold (for example
  the MOI outcome of a survivor) MAY be stored next to the id.
  Enforced by: `tests/implementation/unit/architecture_rules.rs`.
- **R-CACHE-2 (MUST):** The `raw` sub-cache hands out a dataset by shared reference
  (`Arc`), never by a deep copy. The lock is held only to clone the reference
  (R-CONC-1).
  Enforced by: `tests/implementation/unit/snv_cache_sharing.rs`.
- **R-CACHE-3 (MUST):** A filtered result is valid only
  for the load generation of the `raw` dataset it was built from. If `raw` has
  another generation or is gone, the result counts as not found; it is never
  combined with another dataset. A write that carries another generation than
  the current `raw` is dropped. The owner check of R-SEC-3 applies to every
  sub-cache. Changed by the project owner on 2026-11-27 (TASK-048).
  Enforced by: `tests/implementation/unit/filtered_cache.rs`.
- **R-CACHE-4 (MUST):** The `raw` sub-cache is the one place
  that holds the loaded data. Lookup data derived from a dataset (for example
  the index from an occurrence to its annotations) belongs to the `raw` entry
  of that dataset: it is built once per dataset and dropped with the
  entry. A filter request does not rebuild
  it and no other cache keeps a copy of it.
  The data is built when the entry is created, in the load before
  `SnvCacheStore::publish` and outside any lock (R-CONC-1). The entry is
  immutable once published; a request never builds or changes lookup data.
  New lookup data is added to that build step, never to the request path.
  Enforced by: `tests/implementation/unit/architecture_rules.rs`
  (`lookup_data_is_built_only_when_a_dataset_is_loaded`) and
  `tests/implementation/unit/snv_cache_sharing.rs`.

- **R-CACHE-5 (MUST):** The `table_view` sub-cache holds the ordered row ids of
  the table's current source after the table's own filter and sort, and
  nothing else of the data: no copy of data records, no sort keys, no JSON
  tree. A row is a variant, so the row ids are variant ids. The source is
  `loaded` (all loaded variants, when the session has no filter settings) or
  `filtered` (the variants of the filtered result). There is one view per
  session, the latest; a new table query or a change of the source replaces
  it, views never stack. A view is valid only for the load generation of the
  dataset, the source, for `filtered` also the filtered result, and the
  table query (filter and sort, not the rows) it was built from; otherwise
  it counts as not found and is built again in the request (R-CACHE-3). A
  page is a slice of the view whose records are read from the SNV cache's
  dataset by lookup (R-CACHE-1, R-CACHE-4). The owner checks of R-SEC-3
  apply. Approved by the project owner on 2026-11-26 (TASK-041).
  Enforced by: `tests/implementation/unit/architecture_rules.rs`
  (`the_filtered_and_the_table_view_sub_caches_hold_no_records`) and
  `tests/implementation/unit/table_view_cache.rs`.
- **R-CACHE-6 (MUST):** Session data lives in one session cache: one entry per
  `session_id`, with one owner (`user_id`) and the sub-caches `raw` (the loaded
  dataset with its lookup data), `filtered` (the filtered result),
  `table_view` (the table view) and `state` (small facts). Further sub-caches MAY be added. A sub-cache
  holds at most one value per session. The entry has one idle timer, the
  session timer; each sub-cache has its own idle timer, a number of minutes or
  `session`, which stands for the session timer. A read or a successful write
  refreshes the timer of its sub-cache and the session timer. When the session
  timer runs out the whole entry is removed, unless a load is in progress; when
  a sub-cache timer runs out only that sub-cache is cleared. A new load
  replaces `raw` and clears every other sub-cache in the same step; so does the
  expiry of `raw`. The sub-cache `state` holds small facts about the session: the
  patients of the load with their analysis ids, the warnings of the load, and the
  applied filter (its settings, the count of kept variants, and the time it was
  applied). It holds no data records. It is written together with `raw` when a
  load is published and together with `filtered` when a filter run is published,
  and it is cleared with `raw`. A load ticket older than the session timer is dead: it
  neither keeps the entry alive nor counts as a load in progress. A timer
  longer than the session timer has no effect and is reported when the
  settings are read. The map of entries is private to the session cache; the
  application reaches a sub-cache only through its access
  (`SessionCache::raw`, `::filtered`, `::table_view`, `::state`). Approved by the
  project owner on 2026-11-27 (TASK-048). Changed by the project owner on
  2026-11-27 (TASK-038).
  Enforced by: `tests/implementation/unit/session_cache.rs`,
  `tests/implementation/unit/state_cache.rs` and
  `tests/implementation/unit/architecture_rules.rs`
  (`session_data_is_kept_only_in_the_session_cache`,
  `the_filtered_and_the_table_view_sub_caches_hold_no_records`).

### 5. Error handling

- **R-ERR-1 (MUST):** Every failure of this plugin is named by an entry of
  the shared error enum in `Domain`. It lives in one place and MAY be split
  into several enums there if it grows. Code that detects a failure returns
  an entry of this enum. `Domain` and `Application` know no HTTP status, no
  error code, and no `PluginEndpointError`. `Api` holds exactly one mapping
  from every entry to status, code, message, severity, and behavior; it has
  no catch-all arm. This includes the failures of the host contract
  (`Cancelled`, `EndpointNotSupported`). Only lifecycle errors
  (`PluginLifecycleError`), which are not endpoint answers, are not entries of
  the enum.
  Enforced by: `tests/implementation/unit/architecture_rules.rs`.
- **R-ERR-2 (MUST):** The status matches the kind of failure: errors caused
  by the client map to 4xx, only internal failures to 5xx. An error enum is
  not mapped to 500 as a whole.
- **R-ERR-3 (MUST):** No `unwrap()`, `panic!`, `todo!`, or `unimplemented!`
  outside tests. `expect("…")` is allowed only for an invariant checked
  directly before, with a message that states it.
  Enforced by: `tests/implementation/unit/architecture_rules.rs`.
- **R-ERR-4 (MUST):** Entries of the shared error enum are grouped by what
  the caller receives. Two failures get separate entries only if the caller
  needs a different status or a different message; otherwise the existing
  entry is reused and the difference goes into the diagnostic detail. Each
  entry has a doc comment that states when it applies. A new entry is named
  in the implementation plan with the reason why no existing entry fits.
- **R-ERR-5 (MUST):** Every entry of the shared error enum has a severity
  (`info`, `warning`, `error`) and a behavior (`transient`, `dismissable`,
  `permanent`) in `Api::error_response`, which the SDK sends as
  `display_handling`. The row helper `answer` takes both as required
  arguments, so an entry without them does not compile. The combination is
  chosen for each entry on its own merits. Rule of thumb: `info` and
  `warning` are `transient`, `error` is `dismissable`; any combination is
  allowed where it makes more sense for the user (for example a `warning`
  that stays until clicked away). `permanent` only in an extreme exception
  with a reason in the spec of the entry (today only `ConfigurationInvalid`).
  Added by the project owner on 2026-12-10 (TASK-051).
  Enforced by: `tests/implementation/integration/error_translation.rs`
  (`every_entry_has_its_message_and_display_handling_on_the_wire`,
  `only_the_configuration_error_is_permanent`).

### 6. Security

- **R-SEC-1 (MUST):** No secrets, API keys, or passwords in code or
  configuration files.
- **R-SEC-2 (MUST):** Logs and error diagnostic details contain no patient or
  variant data and no tokens or `session_id`. Database UUIDs MAY appear when
  they make troubleshooting easier.
- **R-SEC-3 (MUST):** Cached data is returned only when both `session_id` and
  `user_id` match the owner of the session entry. The check is made once, in
  the session cache, for every sub-cache. Changed by the project owner on
  2026-11-27 (TASK-048).

## Scopes

<!-- Areas with additional rules in architecture/<Scope>.md. A scope applies
in addition to this file, never instead of it. Paths: patterns relative to
the project root in backticks, comma-separated; `*` stays within one path
part, `**` spans any number of parts. Example row:
| llm-integration | `src/llm/**`, `src/prompts/*.py` | Model calls and prompts | -->

| Scope | Paths | Covers |
|---|---|---|

## Required on use

<!-- Files that must be read in full before new code uses certain identifiers
from them. Uses: identifiers in backticks; Read: files relative to the project
root in backticks. -->

| Uses | Read |
|---|---|
| `PluginEndpointError`, `VariantFilterError` | `docs/development/interfaces/error-handling.md` |

## Inherited rules

<!-- Only in a repository with subprojects: rules of another project that
apply here as well, e.g. the core's rules for a plugin. Project: a name from
[projects] of the root config, or root. Rules in backticks: architecture.md
(that project's main rules file) or scope names of that project; an inherited
scope applies regardless of its path patterns. Nothing is inherited further.
If an inherited rule contradicts a rule of this project, this project's rule
wins and the conflict is named. Example row:
| root | `architecture.md`, `plugin-api` | -->

| Project | Rules |
|---|---|

## Changing these rules

These rules are guidelines the project owner may deliberately break. If a
requirement or design does not fit them, the AI names the conflict and
proposes solutions, and the project owner decides (skill
`claude-harness:conflicts`). A change to this file or a scope file becomes
binding only after the project owner approves it.
