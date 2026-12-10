# TASK-051 — Fehler mit Darstellungshinweis (`display_handling`) melden

## State

- Goal/Status: Abgeschlossen; vom Projektinhaber am 2026-12-10 bestätigt und archiviert. Release v0.14.0. (2026-12-10)
- Next step: Keiner. (2026-12-10)
- Open:
  - Bestätigung der UI, dass `dismissable` „bleibt bis zum Wegklicken“ bedeutet (liegt bei der UI, blockiert nichts) (2026-12-10)
- Decided:
  - R-ERR-5 ist eine Faustregel, Kombination je Fehler individuell; SDK-eigene Fehler bleiben ohne Hinweis (außerhalb des Plugins) (2026-12-10)
  - Durchsetzung (c): die eine Übersetzung liefert je Eintrag Status, Code, Meldung, Schweregrad und Verhalten; ein Eintrag ohne alle fünf baut nicht (2026-12-10)
  - `plugin_cancelled` und `plugin_endpoint_not_supported` werden Einträge des Fehler-Enums; R-ERR-1 wird angepasst; Hinweise info/transient und error/dismissable (2026-12-10)
  - Jeder Eintrag des Fehler-Enums bekommt Schweregrad und Verhalten; neue Architekturregel (2026-12-10)
  - Info und Warnung `transient`, nicht gravierende Fehler `dismissable`, `permanent` nur in extremen Ausnahmen (2026-12-10)
  - Zuordnung der 14 Einträge wie in der Spec; `permanent` nur `ConfigurationInvalid` (2026-12-10)
  - Werte sind nicht kombinierbar; „dismissable permanent“ ist `dismissable` (2026-12-10)
  - Kopien der Core-Regeln in `docs/EZF-Backend_core_rules/` auf EZF-Backend `Development` `cde254e` aktualisiert; SDK-Pin `ee994ac` passt zum Backend (R-EXT-4) (2026-12-10)
  - Task unter wiedereröffneter STORY-006; Voraussetzung für TASK-049 und TASK-050 (2026-12-10)
- References: Spec TASK-051_spec.md; STORY-006; STORY-008 (Notizen 2026-12-10); TASK-049, TASK-050; SDK `PluginContracts/src/ApiContract.rs`

State updated after entry 2026-12-10 — Umsetzung

State confirmed after entry 2026-12-10 — Bestätigung (c29bde7040a8)

## 2026-12-10 — Entstehung

### Discussed

- Beim Planen der neuen Fehler von STORY-008 meldete der Projektinhaber, dass der Core den Fehler umgebaut hat: `PluginEndpointError::with_display_handling` mit `severity` (info, warning, error) und `behavior` (transient, dismissable, permanent), optional, nur ein Hinweis an die UI. Gefunden in `EZF-Backend` (Branch `Development`) in der Doku und im SDK `EZF-Plugin-SDK` im Code; die eingebundene Revision `ee994ac` enthält es.
- Vorschlag: neue Architekturregel, dass jeder Fehler beides bekommt; Zuordnung für alle bestehenden Fehler; eigenes Item vor TASK-049. Projektinhaber: ja.
- Frage des Projektinhabers, ob die Verhalten kombinierbar sind („dismissable permanent“). Antwort: nein, `behavior` hat genau einen Wert; `dismissable` heißt schon „bleibt bis zum Wegklicken“, `permanent` „nicht wegklickbar“. Seine Regel: das meiste `transient` (Info, Warnung), nicht gravierende Fehler `dismissable`, `permanent` nur in extremen Ausnahmen, sonst bleiben Fehler für immer stehen.
- Erster Vorschlag der Zuordnung nach Fehlerart (400 warning/dismissable, 403 und 500 error/permanent) ist damit verworfen; die Zuordnung in der Spec folgt der Regel.
- Ort: STORY-006 (eine Übersetzung der Fehler) passt; sie war abgeschlossen und wird dafür wieder geöffnet.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-12-10 — Planung: Durchsetzung, Fehler außerhalb der Liste, Core-Regeln

### Discussed

- SDK-Pin geprüft: EZF-Backend `Development` → Plugin-Platform `885a595` → Plugin-SDK `ee994ac`, gleich unserem Pin (R-EXT-4); kein Eingriff in andere Repos nötig.
- Durchsetzung „kein Fehler ohne Hinweis“: (a) `.with_display_handling(...)` an jede Zeile von `error_response` hängen: kleinste Änderung, ein vergessener Hinweis fällt nur im Test auf; (b) eigene, zweite Zuordnung Fehler → Hinweis ohne Pauschalzweig: der Compiler erzwingt sie, aber zwei Tabellen; (c) die eine Tabelle bekommt je Zeile alle fünf Werte: eine Stelle, vom Compiler erzwungen. Empfehlung (c). Projektinhaber bat um eine verständlichere Erklärung.
- `plugin_cancelled` (499, in `lib.rs` gebaut) und `not_supported` (404, SDK-Konstruktor im Routing von `Api`) stehen nach R-ERR-1 bewusst nicht im Fehler-Enum („Fehler des Host-Vertrags“). Projektinhaber fragt, ob nicht alle Fehler in die Liste gehören.
- Die Kopien der Core-Regeln stammten von `DynamicRestAPI` `9750cde` (2026-11-10) und wichen ab. Neu u. a.: Vertrag 12 mit `display_handling`, Autorisierung je Endpunkt, keine zentrale Liste der Pflicht-Endpunkte mehr (der Host prüft die deklarierten Endpunkte), SDK-Pin `ee994ac`. Kein Widerspruch zu unseren Regeln gefunden.

### Decided

- Kopien der Core-Regeln von `Development` `cde254e` aktualisiert, README angepasst (Projektinhaber).

### Open

- Siehe Kopf.

## 2026-12-10 — Durchsetzung und Fehler des Host-Vertrags entschieden

### Discussed

- Erklärung der drei Formen anhand der „Tabelle“ in `error_response`: (a) Angabe je Zeile anhängen, vergessene Angabe fällt nur im Test auf; (b) zweite Tabelle, vom Compiler erzwungen, aber zwei Stellen; (c) die eine Tabelle bekommt zwei Spalten mehr, eine Stelle, vom Compiler erzwungen.
- `plugin_cancelled` und `not_supported` waren nach R-ERR-1 als Fehler des Host-Vertrags bewusst außerhalb der Liste (aus STORY-006). Mit der Pflicht zum Hinweis spricht alles dafür, sie aufzunehmen: eine Stelle, nichts vergessen, Status und Code bleiben. Außerhalb bleiben nur Lebenszyklusfehler (`PluginLifecycleError`), die keine Endpunkt-Antworten sind.

### Decided

- Form (c) (Projektinhaber, Empfehlung angenommen).
- Beide Fehler kommen in die Liste: „Abgebrochen“ 499 `plugin_cancelled` info/transient, „Unbekannter Endpunkt“ 404 `plugin_endpoint_not_supported` error/dismissable (Projektinhaber).

### Open

- Siehe Kopf.

## 2026-12-10 — Umsetzung

### Discussed

- Die Spec nennt zwei von Hand gebaute 499-Stellen in `lib.rs`. Tatsächlich ist nur `handle_endpoint` ein Endpunkt-Fehler; die zweite (`on_session_closed`) ist ein `PluginLifecycleError` und bleibt nach R-ERR-1 außerhalb des Enums.
- `lib.rs` darf `Domain` nicht referenzieren (R-LAYER-1); deshalb baut `Api::cancelled_response()` den Eintrag `Cancelled` und übersetzt ihn.
- Die Techdocs nannten den Code der SDK-Antwort `not_supported`; der SDK-Code ist `plugin_endpoint_not_supported`. Tabelle korrigiert.
- `plugin_cancelled` hat jetzt ein `detail` (vorher `None`); sonst unverändert.

### Decided

- Hilfsfunktion `answer(status, code, message, severity, behavior, detail)` in `Api`; alle fünf Werte sind Pflicht. Architekturregel R-ERR-5 mit den durchsetzenden Tests.

### Open

- Bestätigung der UI zu `dismissable` (unverändert offen).
- SemVer: Empfehlung Minor (neues optionales Feld in der Fehlerantwort); nicht umgesetzt, da Versionsänderungen nicht in Änderungs-Commits gehören.

## 2026-12-10 — Prüfung der Umsetzung durch die Planungssitzung

### Discussed

- Die Umsetzung (Sonnet-Sitzung, Commits 1f4c3c1 bis 5275334 auf `claude/keen-bell-5mgvja`) entspricht dem Plan; `cargo test` nachgeprüft: 508 bestanden, 0 fehlgeschlagen, 5 übersprungen.
- R-ERR-5 war streng formuliert (`warning` → `transient`, `error` → `dismissable`) und widersprach damit der Vorgabe in TASK-050 (`warning` + `dismissable` für „Analyse gehört nicht zum Patienten“). Optionen: Regel als Faustregel oder TASK-050 ändern.
- Lücke: Das SDK baut in `PluginEndpointResponse::json` bei einem Serialisierungsfehler selbst `plugin_response_serialization_failed` ohne Hinweis. Option: im Plugin auf `ResponseSerializationFailed` umleiten.
- Ein abgebrochener Aufruf hat jetzt eine Detailangabe („cancelled before the endpoint started“), vorher keine.

### Decided

- R-ERR-5 ist eine Faustregel; jede Kombination wird je Fehler individuell überlegt (Projektinhaber). Regel und Fehler-Doku entsprechend umformuliert; TASK-050 bleibt bei `warning` + `dismissable`.
- Fehler, die das SDK selbst baut, liegen außerhalb des Plugins; wir halten uns an die SDK-Regeln und leiten nichts um (Projektinhaber, R-EXT-2). In der Fehler-Doku vermerkt.
- Der abgebrochene Aufruf behält seine Detailangabe (Projektinhaber).

### Open

- Bestätigung durch den Projektinhaber; UI-Bestätigung zu `dismissable`.

## 2026-12-10 — Bestätigung

### Decided

- Vom Projektinhaber bestätigt; Status `Completed`, archiviert. Auf `main` gemergt (`2418699`), Version 0.14.0; das Tag `v0.14.0` konnte aus der Cloud-Sitzung nicht gepusht werden (403), der Projektinhaber pusht es selbst.
