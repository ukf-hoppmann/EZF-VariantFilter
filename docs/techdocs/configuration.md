# Configuration

<!-- Every setting with type, default, required, and effect. -->

VariantFilter has no configuration file. The host (Plugin-Platform) hands the
plugin only a database capability; the plugin's own settings are environment
variables of the backend process. They are read when a plugin instance is
created (`CreatePlugin`, and again for every `clone()` / `to_box()` instance),
so a change takes effect after the backend is restarted.

## Cache limits (environment variables)

Both in-memory caches are bounded per plugin instance; instances do not share
data. A value that is missing, empty, not a number, or `0` is ignored and the
default applies. The memory budget counts the estimated resident size of the
cached data, not the process memory.

| Setting | Type | Default | Required | Effect |
|---|---|---|---|---|
| `VARIANT_FILTER_SNV_CACHE_TTL_SECS` | integer, seconds | `1800` (30 min) | no | Idle time after which a session's SNV dataset expires. Reads and successful writes restart the timer. |
| `VARIANT_FILTER_SNV_CACHE_MAX_SESSIONS` | integer | `16` | no | Maximum number of sessions with an SNV dataset. When full, the least recently used inactive session is evicted; if none can be evicted, a load fails with `503 variant_filter_cache_capacity`. |
| `VARIANT_FILTER_SNV_CACHE_MAX_BYTES` | integer, bytes | `268435456` (256 MiB) | no | Memory budget of all SNV datasets. An entry that does not fit fails with `503 variant_filter_cache_capacity`. |
| `VARIANT_FILTER_FILTERED_CACHE_TTL_SECS` | integer, seconds | `600` (10 min) | no | Idle time after which a session's filtered result expires. |
| `VARIANT_FILTER_FILTERED_CACHE_MAX_SESSIONS` | integer | `16` | no | Maximum number of sessions with a filtered result; eviction as above. |
| `VARIANT_FILTER_FILTERED_CACHE_MAX_BYTES` | integer, bytes | `134217728` (128 MiB) | no | Memory budget of all filtered results. |

## Filter engine (environment variables)

Read once when a plugin instance is created, like the cache limits. A value that is
missing, empty, not a number, or `0` is ignored and the default applies.

| Setting | Type | Default | Required | Effect |
|---|---|---|---|---|
| `VARIANT_FILTER_FILTER_BLOCK_SIZE` | integer, number of variants | `4096` | no | Number of variants the filter engine handles in one go during a filter request. It changes how the work is divided, never the result. |

Eviction never removes a session with a load in progress. A session is also
cleared when the backend closes it (`on_session_closed`), and both caches are
emptied on `on_unload`.

## Build-time settings

| Setting | Where | Effect |
|---|---|---|
| `PluginContracts` revision | `Cargo.toml` (`rev`) | SDK version the plugin is built against. It must match the SDK revision of the backend; it is advanced only together with the backend (rule R-EXT-4 in [architecture.md](../development/architecture.md)). |

Everything else (endpoint paths, request size limits, login) is set by the
plugin manifest in `src/Api/mod.rs` and by the backend, not by the operator.
