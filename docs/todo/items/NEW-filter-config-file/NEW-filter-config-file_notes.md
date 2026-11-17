# NEW-filter-config-file — Read the plugin settings from a configuration file

## State

- Goal/Status: SDK check passed: the host gives the plugin its directory; design refined; implementation plan to be approved. (2026-11-17)
- Next step: Owner approves the implementation plan. (2026-11-17)
- Open:
  - None (2026-11-17)
- Decided:
  - The plugin directory is available through `PluginHostServices::plugin_directory()`; no host or SDK change needed (2026-11-17)
  - The file is read in `on_load_with_host` (the instance is created before the host services are known); the caches are rebuilt with the resolved limits (2026-11-17)
  - JSON file with a plugin-specific name, order environment, file, default; unknown keys give a warning; effective values and their source are logged once (2026-11-17)
- References: Spec NEW-filter-config-file_spec.md; NEW-ifilter-refactor (FilterTuning); docs/techdocs/configuration.md

State confirmed after entry 2026-11-17 — SDK check and design (859917ce8ea2)

## 2026-11-17 — SDK check and design

### Discussed

- Criterion 1: read-only check of the pinned SDK (revision e7053b0). `PluginHostServices` has `plugin_directory() -> Option<PathBuf>`, filled by the host through the ABI (`PluginHostServicesV2.plugin_directory`). So no stop for R-EXT-3 is needed.
- The plugin instance is created by `CreatePlugin()` before the host services exist, so the file cannot be read at creation. It is read in `on_load_with_host`; the caches are empty then and can be rebuilt with the resolved limits.
- Settings are merged by a pure function in `Application`; a port returns the file text, an adapter reads the file.

### Decided

- As in the head.

### Open

- None.
