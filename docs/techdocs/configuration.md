# Configuration

<!-- Every setting with type, default, required, and effect. -->

VariantFilter reads its settings from three sources. For every value the first one that gives a
usable value wins:

1. an **environment variable** of the backend process,
2. the **settings file** `VariantFilter.config.json` in the plugin's own directory (the folder
   that holds the plugin library; the host tells the plugin where it is),
3. the **default** in the tables below.

The settings are read once when the host loads the plugin, so a change takes effect after the
backend is restarted. Without a settings file the plugin behaves as before (environment variables
and defaults). A value that is missing, empty, not a positive integer, or `0` is ignored and the
next source applies; an ignored value that is not empty, an unknown key, or a file that cannot be
read or parsed is written to the log as a warning. The plugin never fails to load because of its
settings.

When the plugin loads it writes one log line per setting, for example
`setting filter.block_size = 128 (file)`, so you can see which value is in effect and where it
came from (`default`, `file`, or `environment`).

## Settings file

All keys are optional. An example with all defaults is
[VariantFilter.config.example.json](VariantFilter.config.example.json); copy it to
`VariantFilter.config.json` next to the plugin library and keep only the keys you want to change.

```json
{
    "filter": { "block_size": 4096, "threads": 1 },
    "session": { "ttl_minutes": 30, "max_sessions": 16 },
    "raw": { "ttl_minutes": "session" },
    "filtered": { "ttl_minutes": "session", "max_bytes": 134217728 },
    "table_view": { "ttl_minutes": "session", "max_bytes": 134217728 },
    "state": { "ttl_minutes": "session" }
}
```

## Session cache

All session data lives in one cache per plugin instance (instances do not share data): one entry
per session with the sub-caches `raw` (the loaded SNV dataset with its lookup data), `filtered`
(the filtered result), `table_view` (the ordered ids of the UI table) and `state` (small facts about
the session: the patients and warnings of the load and the applied filter; no data records).

- The **session timer** (`session.ttl_minutes`) is an idle timer for the whole entry: reads and
  successful writes of any sub-cache restart it. When it runs out the whole entry is removed,
  unless a load is in progress.
- Each sub-cache has its own timer (`raw.ttl_minutes`, `filtered.ttl_minutes`,
  `table_view.ttl_minutes`, `state.ttl_minutes`). A number is the idle time in minutes after which only that sub-cache
  is cleared. The word `session` (the default) means: no timer of its own, it lives as long as the
  session. A timer longer than the session timer has no effect and is reported as a warning.
- A new load replaces `raw` and `state` and clears `filtered` and `table_view` in the same step;
  the applied filter is none afterwards. When `raw` runs out, they are cleared with it: they are only valid for the dataset they were built from.
- A load ticket that is older than the session timer counts as dead: it neither keeps its session
  alive nor counts as a load in progress.

The memory budget of the filtered results (`filtered.max_bytes`) and of the table views
(`table_view.max_bytes`) counts the estimated resident size of the cached data, not the process
memory; when it is exceeded the value of the least recently used other session is cleared. The
`raw` sub-cache has no byte budget: datasets are expected to stay at about 10,000 index variants
(about 235 MB each). A load logs the variant count and the number of cached sessions and warns
above 10,000 variants, but is never refused for its size. If the host runs out of memory, look for
that warning in the log before the crash.

| File key | Environment variable | Type | Default | Effect |
|---|---|---|---|---|
| `session.ttl_minutes` | `VARIANT_FILTER_SESSION_TTL_MINUTES` | integer, minutes | `30` | Idle time after which a whole session entry is removed. |
| `session.max_sessions` | `VARIANT_FILTER_SESSION_MAX_SESSIONS` | integer | `16` | Maximum number of sessions. When full, the least recently used session without a load in progress is evicted; if none can be evicted, a load fails with `503 variant_filter_cache_capacity`. |
| `raw.ttl_minutes` | `VARIANT_FILTER_RAW_TTL_MINUTES` | integer, minutes, or `session` | `session` | Idle time after which the loaded dataset is cleared on its own, together with the filtered result and the table view. |
| `filtered.ttl_minutes` | `VARIANT_FILTER_FILTERED_TTL_MINUTES` | integer, minutes, or `session` | `session` | Idle time after which the filtered result is cleared on its own. |
| `filtered.max_bytes` | `VARIANT_FILTER_FILTERED_MAX_BYTES` | integer, bytes | `134217728` (128 MiB) | Memory budget of all filtered results. |
| `table_view.ttl_minutes` | `VARIANT_FILTER_TABLE_VIEW_TTL_MINUTES` | integer, minutes, or `session` | `session` | Idle time after which the table view is cleared on its own. |
| `state.ttl_minutes` | `VARIANT_FILTER_STATE_TTL_MINUTES` | integer, minutes, or `session` | `session` | Idle time after which the session state (load facts and applied filter) is cleared on its own. |
| `table_view.max_bytes` | `VARIANT_FILTER_TABLE_VIEW_MAX_BYTES` | integer, bytes | `134217728` (128 MiB) | Memory budget of all table views. |

Eviction never removes a session with a load in progress. A session is also cleared when the
backend closes it (`on_session_closed`), and the whole cache is emptied on `on_unload`.

The former keys `snv_cache.*` and `filtered_cache.*` (in seconds) and their environment variables
(`VARIANT_FILTER_SNV_CACHE_*`, `VARIANT_FILTER_FILTERED_CACHE_*`) are no longer read. A settings
file or an environment that still has one is reported with a warning that names the new key.

## Filter engine

| File key | Environment variable | Type | Default | Effect |
|---|---|---|---|---|
| `filter.block_size` | `VARIANT_FILTER_FILTER_BLOCK_SIZE` | integer, number of variants | `4096` | Number of variants the filter engine handles in one go during a filter request. It changes how the work is divided, never the result. |
| `filter.threads` | `VARIANT_FILTER_FILTER_THREADS` | integer, number of threads | `1` | Number of threads one filter request may use for the per-variant filters (the request's own thread included). `1` keeps everything on one thread. It never changes the result or its order. See below. |

**Threads.** The threads share the blocks of `filter.block_size` variants, so a request never uses
more threads than it has blocks. The threads exist only while a request runs; the plugin keeps no
thread pool. The setting is per request: when several requests run at the same time, they add up
(requests × threads), so keep the value below the number of cores the backend may use. With more
than one thread the candidates of the first pass are collected before it starts instead of being
read one after the other; that costs a small amount of memory (a few dozen bytes per index
variant). The other steps of a request, for example the preparation of the data and the COMP_HET
check, always run on one thread. Measured on generated trio data (100,000 index variants, 4
cores): the per-variant pass took 0.17 s with one thread and 0.07 s with four, while the
preparation of the data (1.5 s) did not change.

## Build-time settings

| Setting | Where | Effect |
|---|---|---|
| `PluginContracts` revision | `Cargo.toml` (`rev`) | SDK version the plugin is built against. It must match the SDK revision of the backend; it is advanced only together with the backend (rule R-EXT-4 in [architecture.md](../development/architecture.md)). |

Everything else (endpoint paths, request size limits, login) is set by the
plugin manifest in `src/Api/mod.rs` and by the backend, not by the operator.
