# VariantFilter plugin

[Deutsche Dokumentation](README_DE.md) · [Architecture](docs/techdocs/architecture.md) · [Interfaces](docs/techdocs/interfaces.md) · [Configuration](docs/techdocs/configuration.md) · [Architecture rules](docs/development/architecture.md) · [EZF-Backend plugin specification (copy)](docs/EZF-Backend_core_rules/README.md)

`VariantFilter` owns session-scoped SNV loading, cache retrieval, and variant filtering. It exposes framework-neutral endpoint metadata; HTTP, authentication, CORS, and session-cookie handling remain in `UserApi`.

## Status

| Property | Current value |
| --- | --- |
| Package | `VariantFilter` |
| Package version | `0.11.1` |
| Plugin kind | `Domain` |
| Library type | Rust `cdylib` |
| Runtime name | `VariantFilter` |
| Logical contract | `9` |
| Stable ABI | V2 / `InstantiateV2` |

## Endpoints

| Method | Path | Purpose |
| --- | --- | --- |
| POST | `/loadSnvData` | load SNV data for unique patient UUIDs into the session cache |
| GET | `/getSnvCache` | return the authenticated session's cached SNV dataset |
| POST | `/filterSnvData` | evaluate typed `FilterSettings` against the current session cache |
| GET | `/getSnvTable` | return one page of the filtered result for the UI table, after the table's own filter and sort |

### Request behavior

`/loadSnvData` accepts JSON with a `patient_ids` array. Empty and duplicate patient-ID lists are rejected.

`/filterSnvData` accepts the typed filter contract from `src/Domain/SnvFilter.rs`. Active filters are combined with `AND`. Simple filters operate on the indexed variants; optional parent identifiers select the supported MOI evaluation modes.

`/getSnvTable` takes the table query of the UI (`ezf-ui` AG Grid table: filter, sort, and rows) as the base64 `filter` parameter and returns one page with the total row count. The table filter and sort never change the filtered result.

A cache miss is reported as `404`. The raw browser session cookie is never exposed in the response or sent to the plugin.

The current implementation returns a descriptive `400` for filter families whose source data is not loaded yet, including CNV and gnomAD-based filters.

## Data flow

```mermaid
flowchart LR
    Client --> UserApi
    UserApi -->|sanitized principal + opaque session id| VF[VariantFilter]
    VF --> Load[Application load service]
    Load --> Cache[(SNV session cache)]
    Load --> Adapter[Molgen adapter]
    Adapter --> Contracts[DatabaseContracts]
    Contracts --> Host[PluginHost]
    Host --> MDB[MolgenDB]
    MDB --> SQL[(Microsoft SQL Server)]
    VF --> Filtered[(filtered-result cache)]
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

The SNV cache is bounded per plugin instance by idle TTL and session count (it has no byte budget; a load above 10,000 variants is logged with a warning), the filtered-result cache additionally by a memory budget; limits and their environment variables are listed in [Configuration](docs/techdocs/configuration.md). Eviction is least-recently-used among eligible inactive sessions, and in-flight SNV loads are protected from eviction. Each `VariantFilter` instance owns its own instances of both caches, so PluginHost instances do not share SNV or filtered results. `on_session_closed` removes the session from both caches, and `on_unload` clears both caches completely.

## Lifecycle

`VariantFilter` owns its SNV and filtered-result caches together with the database capability supplied by the host. Session close clears that session in both caches; unload clears both caches, releases the capability, and marks the instance as unloaded.

PluginHost guarantees that admitted calls are quiesced before `on_unload` and that the library remains loaded until lifecycle completion is safe.

## Testing

VariantFilter tests cover:

- endpoint/manifest migration away from the old protocol operation
- session ownership and cleanup
- SNV load selection and normalization
- invalid/malformed SNV relationships and hashes
- cache TTL, session limits and (filtered-result cache) memory budget behavior
- concurrent load publication ordering
- filtered-result caching
- per-plugin-instance cache isolation, clone isolation, and unload cleanup

Useful commands:

```bash
cargo test -p VariantFilter
cargo test -p VariantFilter --test process_tracker_redesign
cargo test -p VariantFilter --test snv_cache
cargo test -p VariantFilter --test snv_load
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
