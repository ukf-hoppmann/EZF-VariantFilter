# Filterfehler umstellen und Fehlerkonzept absichern

## State

- Goal/Status: Offen; wartet auf NEW-ladefehler-umstellen.
- Next step: Nach Abschluss des Lade-Tasks Umsetzungsplan erstellen.
- Open:
  - Wie erkennt der Architekturtest einen Pauschalzweig in der Übersetzung und Fehler-Enums außerhalb des einen Orts (2026-11-13)
- Decided:
  - FilterSettingsError reist als Detail eines Eintrags „Filtereinstellungen ungültig“ mit (Variante A) und zieht an den Ort des gemeinsamen Enums (2026-11-13)
  - Status und Codes von /filterSnvData bleiben unverändert (2026-11-13)
  - Dieser Task entfernt die Übergangsklausel aus R-ERR-1; die Regeländerung braucht die Freigabe des Projektinhabers (2026-11-13)
- References: Spec der Story NEW-fehler-einheitlich-melden_spec.md; TASK-017, NEW-ladefehler-umstellen; src/Application/filter_engine/mod.rs (FilterEngineError), src/Application/filter_settings.rs (FilterSettingsError), src/Api/mod.rs (filter_engine_error); tests/filter/; tests/implementation/unit/architecture_rules.rs; docs/techdocs/interfaces.md, docs/techdocs/architecture.md

State confirmed after entry 2026-11-13 — Anlage (c70eb31aaaf5)

## 2026-11-13 — Anlage

### Discussed

- Letzter Task der Story. Betroffen: FilterEngineError (5 Varianten), FilterSettingsError (10 Detailvarianten) und filter_engine_error in Api. Heute gehen alle FilterEngineError auf 400 invalid_filter_request; ein ungültiger Body geht in Api auf 400 invalid_filter_settings.
- Nach R-ERR-4 zu prüfen: GnomadFilterUnavailable und CnvFilterUnavailable (Daten nicht geladen) gegenüber UnknownIndexPatient und UnknownParentPatient; eigene Einträge nur, wenn der Aufrufer eine andere Antwort braucht.
- Abschlussarbeiten der Story liegen hier: alte Übersetzer entfernen, Architekturtest, Dokumentation, Übergangsklausel.

### Decided

- Wie im Kopf.

### Open

- Siehe Kopf.
