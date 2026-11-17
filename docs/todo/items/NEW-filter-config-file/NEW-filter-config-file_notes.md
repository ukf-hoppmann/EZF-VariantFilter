# NEW-filter-config-file — Read the plugin settings from a configuration file

## State

- Goal/Status: Implemented and verified; waiting for the owner's confirmation. The plugin reads `VariantFilter.config.json` from its directory when the host loads it; environment variables override it; the effective values and their source are logged. (2026-11-17)
- Next step: Owner confirms; then `NEW-filter-projection`. (2026-11-17)
- Open:
  - None (2026-11-17)
- Decided:
  - The plugin directory is available through `PluginHostServices::plugin_directory()`; no host or SDK change needed (2026-11-17)
  - The file is read in `on_load_with_host`; the caches are rebuilt with the resolved limits; a cloned instance keeps the resolved settings (2026-11-17)
  - JSON file with a plugin-specific name, order environment, file, default; invalid values, unknown keys, and an unreadable or unparsable file give a log warning and never stop the load (2026-11-17)
  - The adapter is wired in `Api` (`settings_file_source`), because `lib.rs` may not import `Adapters` (R-LAYER-1) (2026-11-17)
- References: Spec NEW-filter-config-file_spec.md; NEW-ifilter-refactor (FilterTuning); docs/techdocs/configuration.md; docs/techdocs/VariantFilter.config.example.json

State confirmed after entry 2026-11-17 — Implementation (bb91fd7a993f)

## 2026-11-17 — SDK check and design

### Discussed

- Criterion 1: read-only check of the pinned SDK (revision e7053b0). `PluginHostServices` has `plugin_directory() -> Option<PathBuf>`, filled by the host through the ABI (`PluginHostServicesV2.plugin_directory`). So no stop for R-EXT-3 is needed.
- The plugin instance is created by `CreatePlugin()` before the host services exist, so the file cannot be read at creation. It is read in `on_load_with_host`; the caches are empty then and can be rebuilt with the resolved limits.
- Settings are merged by a pure function in `Application`; a port returns the file text, an adapter reads the file.

### Decided

- As in the head.

### Open

- None.

## 2026-11-17 — Implementation

### Discussed

- Sections 1-5 were implemented in order: `Application/settings.rs` (pure merge, port, effective values with source), `Adapters/Settings.rs` (reads the file), wiring in `lib.rs`/`Api` (`on_load_with_host`, `effective_settings()`), documentation, full test run.
- The architecture test caught that `lib.rs` may not import `Adapters`; the adapter is created through `Api::settings_file_source` instead.
- A cloned instance (`clone()`/`to_box()`) copies the resolved settings, because the host may not call `on_load_with_host` for it.
- Verification: `cargo test` passes (226 tests, including the architecture rules); new tests: `tests/implementation/unit/settings.rs` (order, fallbacks, warnings, log lines) and `tests/implementation/integration/settings_file.rs` (real plugin directory through `PluginHostServices`: file applied, missing, unreadable, unparsable, clone).
- Documentation: `docs/techdocs/configuration.md` (sources, file keys with environment variables, defaults, log lines), an example file, the architecture overview, and the filter contract. No catalog exists.
- Not run: a load through a real host (only the SDK's `PluginHostServices` type is used in tests).

### Decided

- Status set to `Awaiting confirmation`.

### Open

- None.
