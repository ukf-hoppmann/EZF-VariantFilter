# TASK-026 – Spec: configuration file for plugin settings

## What and why

Today every setting is an environment variable of the backend process
(`CachePolicy::from_env`, `docs/techdocs/configuration.md`). The operator has
to export them and cannot see in one place what is set. One file shows it.
Environment variables stay as overrides, so existing setups keep working.

## Design

- Precedence: environment variable, then file, then default. Same fallback
  rule for every value: missing, empty, not a number, or `0` is ignored with a
  log warning and the next source applies.
- The settings are resolved once per plugin instance when the host loads it
  (`on_load_with_host`), because only then the plugin directory is known; the
  instance is created earlier and starts with the environment and the
  defaults. The caches are still empty at that point and are rebuilt with the
  resolved limits. A change takes effect after a restart. No hot reload, no
  process-wide state (R-CONC-3). Without host services (`on_load`) or without
  a plugin directory, only environment and defaults apply.
- Location: the plugin's own directory. Verified in the pinned SDK
  (`PluginHostServices::plugin_directory() -> Option<PathBuf>`, revision
  `e7053b0`); no change of the SDK or host is needed (R-EXT-3).
- The plugin root is shared by several plugins, so the file name is
  plugin-specific (for example `VariantFilter.VariantFilter.config.json`), never a bare
  `VariantFilter.config.json`. JSON, because `serde_json` is already a dependency.
- Contents (all keys optional, positive integers):
  `filter.block_size`, `snv_cache.{ttl_secs, max_sessions, max_bytes}`,
  `filtered_cache.{ttl_secs, max_sessions, max_bytes}`. The thread count
  (`filter.threads`) is added by `TASK-023`. The environment names
  do not change (`VARIANT_FILTER_FILTER_BLOCK_SIZE`,
  `VARIANT_FILTER_SNV_CACHE_*`, `VARIANT_FILTER_FILTERED_CACHE_*`).
- Unknown keys are not an error: they are reported in a log warning, so a typo
  is visible.
- Structure: `Application` defines a port that returns the text of the file
  (missing, text, or unreadable) and merges the three sources
  (`resolve_settings`, pure and testable); an adapter in `Adapters`
  implements the port with `std::fs`, so `Application` stays free of I/O
  (R-LAYER-1). `lib.rs` wires them in `on_load_with_host` and exposes the
  effective settings read-only.
- At load the effective values are logged once (`log::info`), with the source
  of each value (environment, file, default). No patient data, no tokens
  (R-SEC-2).

## Constraints

R-EXT-1..3, R-LAYER-1/2, R-CONC-3, R-ERR-3 (no `unwrap`).

## Not in scope

Hot reload, changing the SDK or host, settings that are not listed above.
