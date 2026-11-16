# TASK-019 — Filterfehler umstellen und Fehlerkonzept absichern

## State

- Goal/Status: Abgeschlossen; vom Projektinhaber am 2026-11-16 bestätigt und archiviert.
- Next step: Keiner.
- Open:
  - Keine offenen Punkte (2026-11-16)
- Decided:
  - FilterSettingsError hält Operatoren und Datentypen als Text, damit Domain/Error.rs keine Filter-Vertragstypen nutzt (R-LAYER-3) (2026-11-16)
  - FilterSettingsError reist als Detail mit und zieht an den Ort des gemeinsamen Enums (2026-11-13)
  - Ein Eintrag InvalidFilterRequest für alle fünf Filterfälle (Gnomad, CNV, unbekannter Index-/Elternpatient, ungültige Einstellungen) mit 400 invalid_filter_request; Variante A mit zwei Einträgen entfällt (2026-11-16)
  - Fehler nur aus Api bekommen eigene Einträge: InvalidFilterBody (invalid_filter_settings) und ResponseSerializationFailed (variant_filter_response_serialization_failed) (2026-11-16)
  - plugin_cancelled und not_supported bleiben bewusst außerhalb des Enums (Host-Vertrag, Cancellation → TASK-016); der Architekturtest nimmt sie aus, R-ERR-1 erhält einen Satz dazu (2026-11-16)
  - Alle Fehler-Enums liegen in Domain/Error.rs; SnvModelError und FilterSettingsError werden dorthin verschoben (2026-11-16)
  - Status und Codes von /filterSnvData bleiben unverändert (2026-11-13)
  - Übergangsklausel in R-ERR-1 wird entfernt, da mit diesem Task alles umgesetzt ist; Projektinhaber hat zugestimmt (2026-11-16)
- References: Spec der Story STORY-006_spec.md; TASK-017, TASK-018; src/Application/filter_engine/mod.rs (FilterEngineError), src/Application/filter_settings.rs (FilterSettingsError), src/Domain/RawData.rs (SnvModelError), src/Api/mod.rs (filter_engine_error); tests/filter/pipeline.rs; tests/implementation/unit/architecture_rules.rs; docs/techdocs/interfaces.md, docs/techdocs/architecture.md

State confirmed after entry 2026-11-16 — Bestätigung (50f3fb9aec9f)



## 2026-11-13 — Anlage

### Discussed

- Letzter Task der Story. Betroffen: FilterEngineError (5 Varianten), FilterSettingsError (10 Detailvarianten) und filter_engine_error in Api. Heute gehen alle FilterEngineError auf 400 invalid_filter_request; ein ungültiger Body geht in Api auf 400 invalid_filter_settings.
- Nach R-ERR-4 zu prüfen: GnomadFilterUnavailable und CnvFilterUnavailable (Daten nicht geladen) gegenüber UnknownIndexPatient und UnknownParentPatient; eigene Einträge nur, wenn der Aufrufer eine andere Antwort braucht.
- Abschlussarbeiten der Story liegen hier: alte Übersetzer entfernen, Architekturtest, Dokumentation, Übergangsklausel.

### Decided

- Wie im Kopf.

### Open

- Siehe Kopf.

## 2026-11-16 — Klärung vor dem Plan

### Discussed

- Ist die Aufteilung in zwei Einträge (Variante A) noch nötig? Nein: TASK-018 hat nur Ladefehler und den Cache-Ausfall geändert; im Filterpfad antworten weiterhin alle Fälle mit 400 `invalid_filter_request`. Nach R-ERR-4 genügt daher ein Eintrag, der Unterschied steht im Detail.
- Fehler nur aus Api (JSON-Body, Serialisierung): wie bei InvalidLoadRequest eigene Einträge, weil Codes eigen und Vertrag sind.
- plugin_cancelled / not_supported: lib.rs darf Domain nicht importieren; beide gehören zum Host-Vertrag. Verworfen: Aufnahme ins Enum.
- Architekturtest: alle Fehler-Enums in Domain/Error.rs; Scan nach `enum …Error` und Pauschalzweig in error_response.

### Decided

- Wie im Kopf; Entscheidungen vom Projektinhaber am 2026-11-16.

### Open

- Siehe Kopf.

## 2026-11-16 — Umsetzung

### Discussed

- Konflikt mit R-LAYER-3: FilterSettingsError trug CustomFilterDataType und CustomFilterOperator aus dem Vertragsmodul SnvFilter; in Domain/Error.rs (Regeldatei) dürfen solche Typen nicht vorkommen. Option A: Felder als Text halten (gewählt, passt zur Spec-Regel „fremde Typen als Text“). Option B: Error.rs zur Vertragsdatei erklären (verworfen, ändert eine Regel).
- Neue Einträge (R-ERR-4): InvalidFilterRequest (kein vorhandener passt: andere Code/Meldung als InvalidLoadRequest), InvalidFilterBody und ResponseSerializationFailed (je eigener Vertragscode).

### Decided

- Umgesetzt wie im Plan: FilterEngineError und filter_engine_error entfernt; FilterSettingsError und SnvModelError in Domain/Error.rs; Architekturtests (ein Ort für Fehler-Enums, kein Pauschalzweig in error_response, per Gegenprobe bestätigt); Test tests/implementation/integration/filter_endpoint_errors.rs; Übergangsklausel aus R-ERR-1 entfernt, Satz zu Host-Vertragsfehlern ergänzt; Techdocs aktualisiert.
- Status und Codes von /filterSnvData unverändert.

### Open

- Keine.

## 2026-11-16 — Bestätigung

### Decided

- Der Projektinhaber hat den Task bestätigt; Merge in den Basiszweig angewiesen.
