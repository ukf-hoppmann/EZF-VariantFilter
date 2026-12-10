# NEW-display-handling — Fehler mit Darstellungshinweis (`display_handling`) melden

## State

- Goal/Status: Angelegt in der Planung von STORY-008; Spec mit Zuordnung aller Fehler, nicht begonnen. (2026-12-10)
- Next step: Umsetzungsplan aus der Spec erstellen und vorlegen; vor TASK-049. (2026-12-10)
- Open:
  - Form der Durchsetzung (Tupel je Arm oder zweite erschöpfende Zuordnung), im Umsetzungsplan (2026-12-10)
  - Bestätigung der UI, dass `dismissable` „bleibt bis zum Wegklicken“ bedeutet (2026-12-10)
- Decided:
  - Jeder Eintrag des Fehler-Enums bekommt Schweregrad und Verhalten; neue Architekturregel (2026-12-10)
  - Info und Warnung `transient`, nicht gravierende Fehler `dismissable`, `permanent` nur in extremen Ausnahmen (2026-12-10)
  - Zuordnung der 14 Einträge wie in der Spec; `permanent` nur `ConfigurationInvalid` (2026-12-10)
  - Werte sind nicht kombinierbar; „dismissable permanent“ ist `dismissable` (2026-12-10)
  - Task unter wiedereröffneter STORY-006; Voraussetzung für TASK-049 und TASK-050 (2026-12-10)
- References: Spec NEW-display-handling_spec.md; STORY-006; STORY-008 (Notizen 2026-12-10); TASK-049, TASK-050; SDK `PluginContracts/src/ApiContract.rs`

State confirmed after entry 2026-12-10 — Entstehung (3173c4520295)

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
