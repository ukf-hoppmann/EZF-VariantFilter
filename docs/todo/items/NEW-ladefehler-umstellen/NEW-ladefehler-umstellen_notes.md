# Ladefehler auf das gemeinsame Fehler-Enum umstellen

## State

- Goal/Status: Offen; wartet auf TASK-017 (Enum und Übersetzung müssen bestehen).
- Next step: Nach Abschluss von TASK-017 Umsetzungsplan erstellen.
- Open:
  - Welche Varianten von SnvLoadError, SnvSourceError und SnvLoadReadError fallen nach R-ERR-4 zu einem Eintrag zusammen; heute gehen acht Varianten gemeinsam auf 500 variant_filter_load_failed (2026-11-13)
- Decided:
  - SnvModelError reist als Detail eines Eintrags „Datenmodell ungültig“ mit (Variante A) und zieht an den Ort des gemeinsamen Enums (2026-11-13)
  - Status und Codes von /loadSnvData bleiben unverändert (2026-11-13)
- References: Spec der Story NEW-fehler-einheitlich-melden_spec.md; TASK-017; src/Application/load.rs (SnvLoadError, SnvSourceError), src/Application/snvloader.rs (SnvLoadReadError), src/Domain/RawData.rs (SnvModelError), src/Api/mod.rs (load_error); tests/snv_load.rs

State confirmed after entry 2026-11-13 — Anlage (c18146b646d3)

## 2026-11-13 — Anlage

### Discussed

- Zweiter Task der Story. Konzept und Regeln stehen in der Spec der Story. Betroffen: SnvLoadError (11 Varianten), SnvSourceError (3), SnvLoadReadError (3), SnvModelError (6 Detailvarianten) und load_error in Api.
- Heutige Übersetzung in load_error: OwnerMismatch → 403 variant_filter_owner_mismatch; EmptyPatientList → 400 missing_patient_ids; DuplicatePatientIds → 400 duplicate_patient_ids; Cache(CapacityExceeded | EntryTooLarge) → 503 variant_filter_cache_capacity; Source, InvalidPayload, Abort, SelectionMismatch, MissingRawData, InvalidRawData, InvalidModel, Cache(sonstige) → 500 variant_filter_load_failed.
- Die Owner- und Cache-Fehler des Ladens werden bereits in TASK-017 umgestellt.
- SnvLoadError::InvalidRawData bettet heute serde_json::Error ein; im gemeinsamen Enum in Domain wird das Detail als Text mitgeführt.

### Decided

- Wie im Kopf.

### Open

- Siehe Kopf.
