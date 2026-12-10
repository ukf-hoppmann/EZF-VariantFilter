# TASK-051 — Spec

## Was und warum

Das Plugin-SDK (`EZF-Plugin-SDK`, `PluginContracts/src/ApiContract.rs`,
Vertragsversion 12) hat `PluginEndpointError` um das optionale Feld
`display_handling` erweitert. Es sagt der UI, wie ein Fehler angezeigt werden
soll; Farben, Icons, Popup und Zeitdauer bestimmt weiter die UI. Fehlt das
Feld, nutzt die UI ihre Standarddarstellung.

Dieses Plugin setzt das Feld künftig für jeden Fehler. Die eingebundene
SDK-Revision `ee994ac` (`Cargo.toml`) enthält es bereits; kein Versionssprung
nötig.

Beschreibung im Core: `EZF-Backend` (Branch `Development`)
`docs/REST_API_ARCHITECTURE.md` (Abschnitt zu Fehlern, Zeile 128) und
`docs/DOMAIN_PLUGIN_COOKBOOK.md` (Zeile 194).

## SDK-Typen

```rust
PluginEndpointError::new(...).with_display_handling(PluginEndpointDisplayHandling {
    severity: PluginEndpointDisplaySeverity::Warning,   // Info | Warning | Error
    behavior: PluginEndpointDisplayBehavior::Transient, // Transient | Dismissable | Permanent
})
```

Auf dem Draht: `"display_handling": { "severity": "warning", "behavior": "transient" }`.

`behavior` hat genau einen Wert; die Werte sind nicht kombinierbar (die
internen Nummern 2, 4, 8 werden nicht übertragen):

| Wert | Bedeutung |
|---|---|
| `transient` | verschwindet von selbst |
| `dismissable` | bleibt stehen, bis man ihn wegklickt |
| `permanent` | lässt sich nicht wegklicken |

## Regel (Projektinhaber, 2026-12-10)

- Info und Warnung: `transient`.
- Fehler, die nicht sehr gravierend sind: `dismissable`, damit sie nicht für
  immer stehen bleiben.
- `permanent` nur in extremen, begründeten Ausnahmen.

Diese Regel wird als neue Architekturregel (z. B. R-ERR-5) in
`docs/development/architecture.md`, Abschnitt 5, festgehalten: Jeder Eintrag
des Fehler-Enums bekommt in `Api::error_response` Schweregrad und Verhalten;
kein Eintrag bleibt ohne.

Durchsetzung (entschieden 2026-12-10, Form c): Die eine Übersetzung bleibt
eine erschöpfende `match` ohne Pauschalzweig; jeder Arm liefert alle fünf
Werte (Status, Code, Meldung, Schweregrad, Verhalten), z. B. als eine Zeile
mit einem kleinen Hilfstyp oder einer Hilfsfunktion, die alle fünf als
Pflichtargumente nimmt. Ein Eintrag ohne einen der Werte baut nicht. Keine
zweite Zuordnung. R-ERR-1 (eine Übersetzung, kein Pauschalzweig) bleibt.

## Zuordnung der bestehenden Einträge

| Eintrag | Status | Code | severity | behavior |
|---|---|---|---|---|
| `InvalidLoadRequest` | 400 | `invalid_snv_request` | warning | transient |
| `MissingPatientIds` | 400 | `missing_patient_ids` | warning | transient |
| `DuplicatePatientIds` | 400 | `duplicate_patient_ids` | warning | transient |
| `InvalidFilterRequest` | 400 | `invalid_filter_request` | warning | transient |
| `InvalidFilterBody` | 400 | `invalid_filter_settings` | warning | transient |
| `InvalidTableQuery` | 400 | `invalid_table_query` | warning | transient |
| `SnvCacheNotFound` | 404 | `snv_cache_not_found` | warning | transient |
| `CacheCapacity` | 503 | `variant_filter_cache_capacity` | warning | transient |
| `OwnerMismatch` | 403 | `variant_filter_owner_mismatch` | error | dismissable |
| `SnvCacheFailed` | 500 | `variant_filter_cache_failed` | error | dismissable |
| `FilteredCacheFailed` | 500 | `variant_filter_result_cache_failed` | error | dismissable |
| `LoadFailed` | 500 | `variant_filter_load_failed` | error | dismissable |
| `ResponseSerializationFailed` | 500 | `variant_filter_response_serialization_failed` | error | dismissable |
| `ConfigurationInvalid` | 500 | `variant_filter_configuration_invalid` | error | permanent |
| neu: Aufruf abgebrochen | 499 | `plugin_cancelled` | info | transient |
| neu: Endpunkt unbekannt | 404 | `plugin_endpoint_not_supported` | error | dismissable |

Begründung für `permanent` bei `ConfigurationInvalid`: Das Plugin ist an
jedem Endpunkt unbrauchbar, bis ein Admin die Konfigurationsdatei korrigiert
und das Plugin neu startet.

Vorgabe für die neuen Fehler aus `TASK-049` und `TASK-050` (dort umgesetzt,
nicht in diesem Task):

| Fehler | severity | behavior |
|---|---|---|
| Analysenliste: Patienten-ID fehlt oder ungültig | warning | transient |
| Analysenliste: Lesen in der Datenbank fehlgeschlagen | error | dismissable |
| Laden: Analyse gehört nicht zum Patienten | warning | dismissable |
| Laden: Analyse ohne SNV-Daten | warning | transient |

## Fehler des Host-Vertrags werden Einträge (entschieden 2026-12-10)

Bisher standen sie nach R-ERR-1 bewusst außerhalb des Fehler-Enums. Damit
jeder Fehler einen Hinweis bekommt, werden sie Einträge (Namen im
Umsetzungsplan, z. B. `Cancelled`, `EndpointNotSupported`):

- **Aufruf abgebrochen:** heute in `lib.rs` zweimal von Hand gebaut
  (`PluginEndpointError::new(499, "plugin_cancelled", "plugin call cancelled",
  None)`), in `handle_endpoint` und einer zweiten Stelle. Künftig über
  `error_response`. Status 499, Code `plugin_cancelled` und Meldung bleiben;
  `detail` nennt die Stelle des Abbruchs.
- **Endpunkt unbekannt:** heute der Pauschalzweig im Routing von `Api`
  (`_ => Err(PluginEndpointError::not_supported(...))`). Künftig ein Eintrag
  mit dem SDK-gleichen Status 404, Code `plugin_endpoint_not_supported` und
  Meldung „The plugin endpoint is not supported“; `detail` nennt die
  Endpunkt-ID. Der Pauschalzweig des Routings bleibt (er ist keine
  Fehlerübersetzung), liefert aber den Eintrag.

R-ERR-1 in `docs/development/architecture.md` und die Fehler-Doku werden
angepasst: Außerhalb des Enums bleiben nur Lebenszyklusfehler
(`PluginLifecycleError`), die keine Endpunkt-Antworten sind.

Status, Codes und Nutzermeldungen aller Fehler ändern sich nicht.

## Dateien

`src/Api/mod.rs` (`error_response`, Routing), `src/lib.rs` (Abbruch), `src/Domain/Error.rs` (zwei Einträge), `docs/development/architecture.md`
(neue Regel), `docs/development/interfaces/error-handling.md` (Spalten
severity und behavior, Regel für neue Einträge),
`docs/techdocs/interfaces.md`, Tests (z. B.
`tests/implementation/integration/error_translation.rs`), ggf.
`tests/implementation/unit/architecture_rules.rs`.

## Offen mit der UI

Die UI sollte bestätigen, dass sie `dismissable` als „bleibt bis zum
Wegklicken“ umsetzt.

## Abnahme

Die Abschlusskriterien von `TASK-051`.
