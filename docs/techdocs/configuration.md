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
    "filter": { "block_size": 4096 },
    "snv_cache": { "ttl_secs": 1800, "max_sessions": 16 },
    "filtered_cache": { "ttl_secs": 600, "max_sessions": 16, "max_bytes": 134217728 }
}
```

## Cache limits

Both in-memory caches are bounded per plugin instance; instances do not share data. The memory
budget of the filtered-result cache counts the estimated resident size of the cached data, not the
process memory. The SNV cache has no byte budget: datasets are expected to stay at about 10,000
index variants (about 235 MB each). A load logs the variant count and the number of cached
sessions and warns above 10,000 variants, but is never refused for its size. If the host runs out
of memory, look for that warning in the log before the crash. A former `snv_cache.max_bytes` in a
settings file is ignored with an "unknown key" warning.

| File key | Environment variable | Type | Default | Effect |
|---|---|---|---|---|
| `snv_cache.ttl_secs` | `VARIANT_FILTER_SNV_CACHE_TTL_SECS` | integer, seconds | `1800` (30 min) | Idle time after which a session's SNV dataset expires. Reads and successful writes restart the timer. |
| `snv_cache.max_sessions` | `VARIANT_FILTER_SNV_CACHE_MAX_SESSIONS` | integer | `16` | Maximum number of sessions with an SNV dataset. When full, the least recently used inactive session is evicted; if none can be evicted, a load fails with `503 variant_filter_cache_capacity`. |
| `filtered_cache.ttl_secs` | `VARIANT_FILTER_FILTERED_CACHE_TTL_SECS` | integer, seconds | `600` (10 min) | Idle time after which a session's filtered result expires. |
| `filtered_cache.max_sessions` | `VARIANT_FILTER_FILTERED_CACHE_MAX_SESSIONS` | integer | `16` | Maximum number of sessions with a filtered result; eviction as above. |
| `filtered_cache.max_bytes` | `VARIANT_FILTER_FILTERED_CACHE_MAX_BYTES` | integer, bytes | `134217728` (128 MiB) | Memory budget of all filtered results. |

Eviction never removes a session with a load in progress. A session is also cleared when the
backend closes it (`on_session_closed`), and both caches are emptied on `on_unload`.

## Filter engine

| File key | Environment variable | Type | Default | Effect |
|---|---|---|---|---|
| `filter.block_size` | `VARIANT_FILTER_FILTER_BLOCK_SIZE` | integer, number of variants | `4096` | Number of variants the filter engine handles in one go during a filter request. It changes how the work is divided, never the result. |

## Build-time settings

| Setting | Where | Effect |
|---|---|---|
| `PluginContracts` revision | `Cargo.toml` (`rev`) | SDK version the plugin is built against. It must match the SDK revision of the backend; it is advanced only together with the backend (rule R-EXT-4 in [architecture.md](../development/architecture.md)). |

Everything else (endpoint paths, request size limits, login) is set by the
plugin manifest in `src/Api/mod.rs` and by the backend, not by the operator.
