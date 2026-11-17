# NEW-filter-config-file – Spec: configuration file for plugin settings

## What and why

Today every setting is an environment variable of the backend process
(`CachePolicy::from_env`, `docs/techdocs/configuration.md`). The operator has
to export them and cannot see in one place what is set. One file shows it.
Environment variables stay as overrides, so existing setups keep working.

## Design

- Precedence: environment variable, then file, then default. Same fallback
  rule for every value: missing, empty, not a number, or `0` is ignored with a
  log warning and the next source applies.
- The file is read once when a plugin instance is created (`CreatePlugin`, and
  for every `clone()` / `to_box()` instance); a change takes effect after a
  restart. No hot reload, no process-wide state (R-CONC-3).
- Location: the plugin's own directory, found through the host services if the
  SDK offers it. This is verified first (read-only, R-EXT-1). If it does not
  offer it, work stops and the owner decides how the location is given
  (R-EXT-3); nothing is rebuilt locally (R-EXT-2).
- The plugin root is shared by several plugins, so the file name is
  plugin-specific (for example `VariantFilter.config.json`), never a bare
  `config.json`. JSON, because `serde_json` is already a dependency.
- Contents: the filter settings (`block_size`, `threads` from
  `NEW-ifilter-refactor` and `NEW-filter-parallel`) and the cache limits that
  today have the environment names `VARIANT_FILTER_SNV_CACHE_*` and
  `VARIANT_FILTER_FILTERED_CACHE_*`. The environment names do not change.
- Structure: file access in `Adapters`, the settings types and the merge of
  the three sources in `Application`, so `Application` stays free of I/O
  (R-LAYER-1). The result is handed to `lib.rs` at instance creation.
- At load the effective values are logged once (`log::info`), with the source
  of each value (environment, file, default). No patient data, no tokens
  (R-SEC-2).

## Constraints

R-EXT-1..3, R-LAYER-1/2, R-CONC-3, R-ERR-3 (no `unwrap`).

## Not in scope

Hot reload, changing the SDK or host, settings that are not listed above.
