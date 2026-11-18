# VariantFilter-Plugin

[English documentation](README.md) · [Architektur](docs/techdocs/architecture.md) · [Schnittstellen](docs/techdocs/interfaces.md) · [Konfiguration](docs/techdocs/configuration.md) · [Architekturregeln](docs/development/architecture.md) · [EZF-Backend-Plugin-Spezifikation (Kopie)](docs/EZF-Backend_core_rules/README.md)

`VariantFilter` verantwortet sessionbezogenes SNV-Loading, Cache-Lesen und Variant-Filtering. Das Plugin liefert framework-neutrale Endpoint-Metadaten; HTTP, Authentifizierung, CORS und Session-Cookies bleiben in `UserApi`.

## Status

| Eigenschaft | Aktueller Wert |
| --- | --- |
| Paket | `VariantFilter` |
| Paketversion | `0.10.1` |
| Plugin-Typ | `Domain` |
| Bibliothekstyp | Rust `cdylib` |
| Laufzeitname | `VariantFilter` |
| Logischer Vertrag | `9` |
| Stabile ABI | V2 / `InstantiateV2` |

## Endpunkte

| Methode | Pfad | Zweck |
| --- | --- | --- |
| POST | `/loadSnvData` | SNV-Daten für eindeutige Patienten-UUIDs in den Session-Cache laden |
| GET | `/getSnvCache` | SNV-Daten des authentifizierten Session-Scopes liefern |
| POST | `/filterSnvData` | typisiertes `FilterSettings` gegen den aktuellen Session-Cache auswerten |
| GET | `/getSnvTable` | eine Seite des Filterergebnisses für die UI-Tabelle liefern, nach Tabellenfilter und -sortierung |

### Request-Verhalten

`/loadSnvData` akzeptiert JSON mit `patient_ids`. Leere und doppelte Patienten-IDs werden abgewiesen.

`/filterSnvData` verwendet den Filtervertrag aus `src/Domain/SnvFilter.rs`. Aktive Filter werden mit `AND` kombiniert. Simple Filters arbeiten auf den indizierten Varianten; optionale Parent-IDs wählen die unterstützten MOI-Auswertungsmodi.

`/getSnvTable` nimmt die Tabellenanfrage der UI (AG-Grid-Tabelle in `ezf-ui`: Filter, Sortierung und Zeilen) als Base64-Parameter `filter` und liefert eine Seite mit der Gesamtzahl der Zeilen. Tabellenfilter und -sortierung verändern das Filterergebnis nie.

Ein Cache-Miss wird als `404` gemeldet. Das rohe Browser-Session-Cookie wird weder an das Plugin weitergegeben noch in Responses offengelegt.

Die aktuelle Implementierung liefert für Filterfamilien, deren Quelldaten noch nicht geladen sind, eine beschreibende `400`-Antwort, darunter CNV- und gnomAD-basierte Filter.

## Datenfluss

```mermaid
flowchart LR
    Client --> UserApi
    UserApi -->|bereinigter Principal + opake Session-ID| VF[VariantFilter]
    VF --> Load[Application Load Service]
    Load --> Cache[(SNV Session-Cache)]
    Load --> Adapter[Molgen-Adapter]
    Adapter --> Contracts[DatabaseContracts]
    Contracts --> Host[PluginHost]
    Host --> MDB[MolgenDB]
    MDB --> SQL[(Microsoft SQL Server)]
    VF --> Filtered[(Filterergebnis-Cache)]
```

## Datenbankgrenze

`src/Adapters/Reading/Molgen.rs` besitzt das SNV-SQL und wandelt die Patienten-IDs in einen neutralen `DatabaseContracts`-Request um. Als Result-Spalte wird ausschließlich das erwartete `payload`-Feld angefordert; die Ausführung erfolgt über `PluginContracts::ApiContract::execute_database_query`.

MolgenDB sieht nur die neutralen Datenbankverträge und kennt weder VariantFilter-Domain-DTOs noch Filterlogik.

`Application::load` besitzt Validierung, Load-Tickets, Payload-Normalisierung, Domain-Validierung, Generation Ordering und atomare Veröffentlichung. Fehlgeschlagene Loads ersetzen den letzten erfolgreichen Cache-Eintrag nicht.

## Session-Grenze

`UserApi` leitet aus dem Browser-`sid_token` eine opake Session-ID ab und setzt nur diesen Wert in `PluginPrincipal.session_id`.

`VariantFilter` verwendet diese ID als Cache-Schlüssel und prüft beim Zugriff auf Filterergebnisse den zugehörigen authentifizierten Benutzer.

Beim Schließen einer Backend-Session führt `VariantFilter::on_session_closed()` das Cleanup für genau diese opake Session-ID aus.

Das Plugin erhält niemals:

- das rohe Session-Cookie
- Keycloak Access-/Refresh-Tokens
- Identity-Provider-Tokens
- Keycloak Client-Secrets

## Begrenzte In-Memory-Caches

Der SNV-Cache ist pro Plugin-Instanz nach Idle-TTL und Session-Anzahl begrenzt (er hat kein Byte-Budget; ein Load mit mehr als 10.000 Varianten wird mit einer Warnung protokolliert), der Filterergebnis-Cache zusätzlich durch ein Memory-Budget; die Limits und ihre Umgebungsvariablen stehen in der [Konfiguration](docs/techdocs/configuration.md). Die Eviction erfolgt LRU-basiert unter geeigneten inaktiven Sessions; aktive SNV-Loads werden nicht verdrängt. Jeder `VariantFilter` besitzt eigene Instanzen beider Caches; PluginHost-Instanzen teilen daher keine SNV- oder Filterergebnisse. `on_session_closed` entfernt die Session aus beiden Caches, und `on_unload` leert beide vollständig.

## Lifecycle

`VariantFilter` besitzt seine SNV- und Filterergebnis-Caches sowie die vom Host übergebene Datenbank-Capability. Beim Schließen einer Session werden beide Caches für diese Session geleert; beim Unload werden beide Caches vollständig geleert, die Capability freigegeben und die Instanz als unloaded markiert.

`PluginHost` stellt sicher, dass zugelassene Calls vor `on_unload` gequiesced sind und die Bibliothek erst nach einem sicheren Lifecycle-Ende freigegeben wird.

## Tests

Die VariantFilter-Tests decken ab:

- Endpoint-/Manifest-Migration weg vom alten Protocol-Operation
- Session-Ownership und Cleanup
- SNV-Auswahl und Normalisierung
- ungültige/missgebildete SNV-Relations und Hashes
- TTL-, Session- und Memory-Limits des Caches
- Reihenfolge paralleler Load-Publikationen
- Cache für Filterergebnisse
- Instanzisolation der Caches, Clone-Isolation und Cleanup beim Unload

Sinnvolle Befehle:

```bash
cargo test -p VariantFilter
cargo test -p VariantFilter --test process_tracker_redesign
cargo test -p VariantFilter --test snv_cache
cargo test -p VariantFilter --test snv_load
cargo test -p VariantFilter --test snv_raw_data
cargo test -p VariantFilter --test architecture_rules
cargo test -p VariantFilter --test load_endpoint_errors
```

## Quellstruktur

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
