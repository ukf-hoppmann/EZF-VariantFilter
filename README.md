# VariantFilter plugin

[Deutsche Dokumentation](README_DE.md) · [Architecture](docs/techdocs/architecture.md) · [Interfaces](docs/techdocs/interfaces.md) · [Configuration](docs/techdocs/configuration.md) · [Architecture rules](docs/development/architecture.md) · [EZF-Backend plugin specification (copy)](docs/EZF-Backend_core_rules/README.md)

`VariantFilter` owns session-scoped SNV loading, cache retrieval, and variant filtering. It exposes framework-neutral endpoint metadata; HTTP, authentication, CORS, and session-cookie handling remain in `UserApi`.

## Status

| Property | Current value |
| --- | --- |
| Package | `VariantFilter` |
| Package version | `0.13.6` |
| Plugin kind | `Domain` |
| Library type | Rust `cdylib` |
| Runtime name | `VariantFilter` |
| Logical contract | `11` |
| Stable ABI | V2 / `InstantiateV2` |

## Endpoints

| Method | Path | Purpose |
| --- | --- | --- |
| POST | `/loadSnvData` | load the chosen analysis of each patient (unique patient UUIDs) into the session cache |
| POST | `/filterSnvData` | evaluate typed `FilterSettings` against the current session cache |
| GET | `/getSnvState` | report what the session holds: loaded patients, applied filter, running load |
| GET | `/getSnvColumns` | return the columns of the UI table (path, group, label, type) of the loaded data with the load generation |
| GET | `/getSnvTable` | return one page of the UI table (one row per variant): all loaded variants, or the filtered ones, after the table's own filter and sort |

### Request behavior

`/loadSnvData` accepts JSON with a `selections` array of `{patient_id, analysis_id}` pairs (both required; offer the analyses with `/getPatientAnalyses`). An empty list, a duplicate patient, an analysis that does not belong to its patient, and an analysis without SNV data are rejected before anything is loaded.

`/filterSnvData` accepts the typed filter contract from `src/Domain/SnvFilter.rs`. Active filters are combined with `AND`. Simple filters operate on the indexed variants; optional parent identifiers select the supported MOI evaluation modes.

`/getSnvState` takes no parameter and always answers 200 (`status` `none` or `loaded`, with `loading`), except 403 for data of another user.

`/getSnvColumns` takes no parameter and returns `generation` and `columns`; the UI asks once per load generation, before the first page. `404` if nothing is loaded, `403` for data of another user.

`/getSnvTable` takes the table query of the UI (`ezf-ui` AG Grid table: filter, sort, and rows) as the base64 `filter` parameter and returns one page with the total row count and the `source` of the rows (`loaded` without an applied filter, `filtered` after `/filterSnvData`). A row is a variant with `variant`, `general` (lists), and `specific.<patient uuid>` values, typed like the columns of `/getSnvColumns`; a column is named in the query by its `path` as a JSON list (`["specific", "<patient uuid>", "zygosity"]`). The table filter and sort never change the source. `/filterSnvData` with the body `null` resets the session to `loaded`.

A cache miss is reported as `404`. The raw browser session cookie is never exposed in the response or sent to the plugin.

The current implementation returns a descriptive `400` for filter families whose source data is not loaded yet, including CNV and gnomAD-based filters.

## Data flow

```mermaid
flowchart LR
    Client --> UserApi
    UserApi -->|sanitized principal + opaque session id| VF[VariantFilter]
    VF --> Load[Application load service]
    Load --> Cache[(session cache)]
    Load --> Adapter[Molgen adapter]
    Adapter --> Contracts[DatabaseContracts]
    Contracts --> Host[PluginHost]
    Host --> MDB[MolgenDB]
    MDB --> SQL[(Microsoft SQL Server)]
```

## Database boundary

`src/Adapters/Reading/Molgen.rs` owns the SNV SQL and converts the patient-ID input into a neutral `DatabaseContracts` request. It declares the expected `payload` result column and calls the database capability through `PluginContracts::ApiContract::execute_database_query`.

MolgenDB sees only neutral database contracts. It does not import VariantFilter domain DTOs or filtering logic.

`Application::load` owns validation, load tickets, payload normalization, domain validation, generation ordering, and atomic publication. Failed loads do not replace the previous successful cache entry.

## Session boundary

`UserApi` derives an opaque session identifier from the browser's `sid_token` and places only that value in `PluginPrincipal.session_id`.

`VariantFilter` uses that identifier as the session-cache key and checks the authenticated user when reading filtered results.

When a backend session closes, `VariantFilter::on_session_closed()` clears the cache entry for that opaque session identifier.

The plugin never receives:

- the raw session cookie
- Keycloak access/refresh tokens
- identity-provider tokens
- Keycloak client secrets

## Bounded in-memory caches

All session data lives in one in-memory session cache per plugin instance: one entry per session with the sub-caches `raw` (the loaded SNV dataset), `filtered` (the filtered result) and `table_view` (the table view). The entry has a session timer (default 30 minutes of idle time) and each sub-cache can have a timer of its own; `filtered` and `table_view` are also bounded by a memory budget, `raw` has none (a load above 10,000 variants is logged with a warning). The limits and their environment variables are listed in [Configuration](docs/techdocs/configuration.md). Eviction is least-recently-used among sessions without a load in progress; in-flight SNV loads are protected from eviction. Each `VariantFilter` instance owns its own session cache, so PluginHost instances do not share SNV or filtered results. `on_session_closed` removes the session, and `on_unload` clears the whole cache.

## Lifecycle

`VariantFilter` owns its session cache together with the database capability supplied by the host. Session close clears that session; unload clears the whole cache, releases the capability, and marks the instance as unloaded.

PluginHost guarantees that admitted calls are quiesced before `on_unload` and that the library remains loaded until lifecycle completion is safe.

## Testing

VariantFilter tests cover:

- endpoint/manifest migration away from the old protocol operation
- session ownership and cleanup
- SNV load selection and normalization
- invalid/malformed SNV relationships and hashes
- session and sub-cache timers, session limits and (filtered and table view sub-caches) memory budget behavior
- concurrent load publication ordering
- filtered-result caching
- per-plugin-instance cache isolation, clone isolation, and unload cleanup

Useful commands:

```bash
cargo test -p VariantFilter
cargo test -p VariantFilter --test plugin_lifecycle
cargo test -p VariantFilter --test snv_cache
cargo test -p VariantFilter --test snv_loader
cargo test -p VariantFilter --test snv_raw_data
cargo test -p VariantFilter --test architecture_rules
cargo test -p VariantFilter --test load_endpoint_errors
```

## Source structure

```text
VariantFilter/
├── Cargo.toml
├── README.md
├── README_DE.md
├── sql/snv_loaded.sql
└── src/
    ├── Api/
    ├── Adapters/Reading/
    ├── Application/
    ├── Domain/
    ├── Support/
    └── lib.rs
```

## Configuration deployment

The plugin owns its configuration at `config/VariantFilter.config.json`. The backend build deploys it to `deployment/debug/plugins/_configuration/VariantFilter/VariantFilter.config.json` or `deployment/release/plugins/_configuration/VariantFilter/VariantFilter.config.json`. At runtime the plugin resolves that directory through `PluginHostServices::plugin_configuration_directory("VariantFilter")`; the host provides the path but does not interpret the settings. See [configuration.md](docs/techdocs/configuration.md).
