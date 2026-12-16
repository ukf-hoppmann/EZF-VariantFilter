# VariantFilter-Plugin

[English documentation](README.md) · [Architektur](docs/techdocs/architecture.md) · [Schnittstellen](docs/techdocs/interfaces.md) · [Konfiguration](docs/techdocs/configuration.md) · [Architekturregeln](docs/development/architecture.md) · [EZF-Backend-Plugin-Spezifikation (Kopie)](docs/EZF-Backend_core_rules/README.md)

`VariantFilter` verantwortet sessionbezogenes SNV-Loading, Cache-Lesen und Variant-Filtering. Das Plugin liefert framework-neutrale Endpoint-Metadaten; HTTP, Authentifizierung, CORS und Session-Cookies bleiben in `UserApi`.

## Status

| Eigenschaft | Aktueller Wert |
| --- | --- |
| Paket | `VariantFilter` |
| Paketversion | `0.13.6` |
| Plugin-Typ | `Domain` |
| Bibliothekstyp | Rust `cdylib` |
| Laufzeitname | `VariantFilter` |
| Logischer Vertrag | `11` |
| Stabile ABI | V2 / `InstantiateV2` |

## Endpunkte

| Methode | Pfad | Zweck |
| --- | --- | --- |
| POST | `/loadSnvData` | die gewählte Analyse je Patient (eindeutige Patienten-UUIDs) in den Session-Cache laden |
| POST | `/filterSnvData` | typisiertes `FilterSettings` gegen den aktuellen Session-Cache auswerten |
| GET | `/getSnvTable` | eine Seite der UI-Tabelle (eine Zeile je Variante) liefern: alle geladenen oder die gefilterten Varianten, nach Tabellenfilter und -sortierung |

### Request-Verhalten

`/loadSnvData` akzeptiert JSON mit `selections`, einer Liste von Paaren `{patient_id, analysis_id}` (beide Pflicht; die Analysen bietet `/getPatientAnalyses` an). Eine leere Liste, ein doppelter Patient, eine Analyse, die nicht zum Patienten gehört, und eine Analyse ohne SNV-Daten werden abgewiesen, bevor etwas geladen wird.

`/filterSnvData` verwendet den Filtervertrag aus `src/Domain/SnvFilter.rs`. Aktive Filter werden mit `AND` kombiniert. Simple Filters arbeiten auf den indizierten Varianten; optionale Parent-IDs wählen die unterstützten MOI-Auswertungsmodi.

`/getSnvTable` nimmt die Tabellenanfrage der UI (AG-Grid-Tabelle in `ezf-ui`: Filter, Sortierung und Zeilen) als Base64-Parameter `filter` und liefert eine Seite mit der Gesamtzahl der Zeilen und der `source` der Zeilen (`loaded` ohne angewendeten Filter, `filtered` nach `/filterSnvData`). Eine Zeile ist eine Variante; Spalten heißen `variant:<Name>`, `general:<Annotation>` oder `specific:<Patienten-UUID>:<Annotation>`. Tabellenfilter und -sortierung verändern die Quelle nie. `/filterSnvData` mit dem Body `null` setzt die Sitzung auf `loaded` zurück.

Ein Cache-Miss wird als `404` gemeldet. Das rohe Browser-Session-Cookie wird weder an das Plugin weitergegeben noch in Responses offengelegt.

Die aktuelle Implementierung liefert für Filterfamilien, deren Quelldaten noch nicht geladen sind, eine beschreibende `400`-Antwort, darunter CNV- und gnomAD-basierte Filter.

## Datenfluss

```mermaid
flowchart LR
    Client --> UserApi
    UserApi -->|bereinigter Principal + opake Session-ID| VF[VariantFilter]
    VF --> Load[Application Load Service]
    Load --> Cache[(Session-Cache)]
    Load --> Adapter[Molgen-Adapter]
    Adapter --> Contracts[DatabaseContracts]
    Contracts --> Host[PluginHost]
    Host --> MDB[MolgenDB]
    MDB --> SQL[(Microsoft SQL Server)]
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

Alle Sitzungsdaten liegen in einem In-Memory-Session-Cache pro Plugin-Instanz: ein Eintrag je Session mit den Teilcaches `raw` (der geladene SNV-Datensatz), `filtered` (das Filterergebnis) und `table_view` (die Tabellensicht). Der Eintrag hat einen Session-Timer (Standard 30 Minuten Leerlauf), und jeder Teilcache kann einen eigenen Timer haben; `filtered` und `table_view` sind zusätzlich durch ein Memory-Budget begrenzt, `raw` hat keines (ein Load mit mehr als 10.000 Varianten wird mit einer Warnung protokolliert). Die Limits und ihre Umgebungsvariablen stehen in der [Konfiguration](docs/techdocs/configuration.md). Die Plugin-Konfiguration liegt im Plugin-Repository unter `config/VariantFilter.config.json` und wird beim Build nach `deployment/debug/plugins/_configuration/VariantFilter/VariantFilter.config.json` beziehungsweise `deployment/release/plugins/_configuration/VariantFilter/VariantFilter.config.json` deployt. Der Host stellt diesen reservierten Pfad über `PluginHostServices::plugin_configuration_directory("VariantFilter")` bereit. Die Eviction erfolgt LRU-basiert unter Sessions ohne laufenden Load; aktive SNV-Loads werden nicht verdrängt. Jeder `VariantFilter` besitzt einen eigenen Session-Cache; PluginHost-Instanzen teilen daher keine SNV- oder Filterergebnisse. `on_session_closed` entfernt die Session, und `on_unload` leert den ganzen Cache.

## Lifecycle

`VariantFilter` besitzt seinen Session-Cache sowie die vom Host übergebene Datenbank-Capability. Beim Schließen einer Session wird diese Session geleert; beim Unload wird der ganze Cache geleert, die Capability freigegeben und die Instanz als unloaded markiert.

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
