# NEW-display-handling — Spec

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
kein Eintrag bleibt ohne. Durchsetzung so, dass ein neuer Eintrag ohne Angabe
nicht baut (z. B. die Übersetzung liefert je Arm ein Tupel aus Status, Code,
Meldung und `display_handling`, oder eine zweite erschöpfende `match` ohne
Pauschalzweig). Die Form legt der Umsetzungsplan fest; R-ERR-1 (eine
Übersetzung, kein Pauschalzweig) bleibt.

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

## Nicht in diesem Task

- Fehler, die nicht aus dem Fehler-Enum kommen (`plugin_cancelled`,
  `not_supported`, Lebenszyklusfehler in `lib.rs` oder im SDK, R-ERR-1)
  bleiben ohne `display_handling`; die UI nutzt dort ihre Standarddarstellung.
  Wenn der Umsetzungsplan dafür einen einfachen Weg sieht, wird er als Frage
  vorgelegt.
- Status, Codes und Nutzermeldungen ändern sich nicht.

## Dateien

`src/Api/mod.rs` (`error_response`), `docs/development/architecture.md`
(neue Regel), `docs/development/interfaces/error-handling.md` (Spalten
severity und behavior, Regel für neue Einträge),
`docs/techdocs/interfaces.md`, Tests (z. B.
`tests/implementation/integration/error_translation.rs`), ggf.
`tests/implementation/unit/architecture_rules.rs`.

## Offen mit der UI

Die UI sollte bestätigen, dass sie `dismissable` als „bleibt bis zum
Wegklicken“ umsetzt.

## Abnahme

Die Abschlusskriterien von `NEW-display-handling`.
