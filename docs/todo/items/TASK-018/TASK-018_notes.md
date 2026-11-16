# TASK-018 — Ladefehler auf das gemeinsame Fehler-Enum umstellen

## State

- Goal/Status: Umgesetzt und getestet (cargo test grün); wartet auf Bestätigung des Projektinhabers.
- Next step: Bestätigung abwarten; danach TASK-019 (Filterfehler, Architekturtest, Übergangsklausel).
- Open:
  - Ob SnvModelError physisch an den Ort des Enums zieht, bleibt für TASK-019 (Architekturtest „Fehler-Enum nur an einem Ort“) zu klären; er ist ein Detail-Typ und wird nur noch als Text gemeldet (2026-11-16)
- Decided:
  - D1: Cache-Fehler beim Laden werden unverändert durchgereicht; Code am Ladeendpunkt wechselt auf variant_filter_cache_failed (2026-11-16)
  - D2: LoadFailed wiederverwenden, kein Eintrag „Datenmodell ungültig“; Abschlusskriterium 2 entsprechend geändert (2026-11-16)
  - D3: Fehler nur von Api (Body, leere und doppelte IDs) bekommen Einträge; Handprüfung im Handler entfällt (2026-11-16)
  - D4: Bestehende Tests nur im Muster angepasst (2026-11-16)
  - Status und Codes von /loadSnvData bleiben unverändert, außer der Änderung aus D1 (2026-11-16)
- References: Spec der Story STORY-006_spec.md; docs/development/interfaces/error-handling.md; src/Domain/Error.rs, src/Application/load.rs, src/Application/snvloader.rs, src/Adapters/Reading/Molgen.rs, src/Api/mod.rs

State confirmed after entry 2026-11-16 — Entscheidungen und Umsetzung (ff73fc44214c)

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

## 2026-11-16 — Umsetzungsplan: Befunde aus dem Code und offene Entscheidungen

### Discussed

- Themenplan: (1) Gruppierung der 500er-Varianten, (2) Cache-Ausfall beim Laden (D1), (3) Eintrag „Datenmodell ungültig“ (D2), (4) Fehler nur von Api am Ladeendpunkt (D3), (5) bestehende Tests (D4).
- (1) Gruppierung, bisher offen: Source (3 Varianten von SnvSourceError), InvalidPayload (3 Varianten von SnvLoadReadError), Abort, SelectionMismatch, MissingRawData und InvalidRawData bekommen heute alle 500 variant_filter_load_failed mit demselben Text. Nach R-ERR-4 ist das der vorhandene Eintrag LoadFailed; der Unterschied steht im Detail (die bisherigen Display-Texte). Kein neuer Eintrag.
- (2) D1: begin_load, publish und abort_load können SnvCacheFailed liefern (Sperre, Größenschätzung). Über die eine Übersetzung wäre das 500 variant_filter_cache_failed; heute liefert der Ladeendpunkt 500 variant_filter_load_failed. Optionen: (a) Code wechselt – widerspricht „Status und Codes unverändert“ (entschieden 2026-11-13, Abschlusskriterium 4); (b) load.rs schlüsselt SnvCacheFailed an der Grenze des Use Case auf LoadFailed um (Detail bleibt) – Code bleibt, kleine Ausnahme von „Schlüssel geht unverändert bis Api“. Empfehlung der KI: (b).
- (3) D2: InvalidModel hat heute Status, Code und Text wie LoadFailed. Ein eigener Eintrag ist durch Variante A entschieden, R-ERR-4 verlangt dafür aber eine andere Antwort. Empfehlung: Eintrag InvalidDataModel mit SnvModelError als Detail, 500 variant_filter_load_failed (Code bleibt), eigener Benutzertext. Dazu: SnvRawData::validate, SnvDataset::try_from_raw_data und annotations_for_occurrence stellen den Fehler in Domain fest; nach R-ERR-1 liefern sie den Eintrag direkt. detail() des Enums liefert dann String statt &str (einziger Aufrufer: error_response).
- (4) D3: Der Handler prüft leere und doppelte Patientenlisten von Hand und baut die Antwort selbst; validate_request in load.rs prüft dasselbe in derselben Reihenfolge. Empfehlung: neue Einträge MissingPatientIds und DuplicatePatientIds (400, bestehende Codes), Handprüfung im Handler entfällt; für den ungültigen Body ein Eintrag InvalidLoadRequest (400 invalid_snv_request), den Api erzeugt und über error_response übersetzt. Grundlage: Spec „die übrigen folgen mit TASK-018 und TASK-019“.
- (5) D4: tests/process_tracker_redesign.rs und tests/snv_load.rs prüfen auf SnvLoadError::Source, SnvSourceError::Database, SnvLoadError::InvalidPayload, SnvLoadReadError::InvalidPayload und SnvLoadError::Shared. Diese Typen entfallen; die Prüfungen müssen auf den Eintrag des gemeinsamen Enums umgeschrieben werden. Abschlusskriterium 4 („ohne inhaltliche Änderung“) wird so gelesen: gleiche Fälle, gleiche Erwartung, nur der Typ im Muster ändert sich. tests/snv_raw_data.rs prüft nur Texte über to_string() und bleibt unverändert.
- Weitere Befunde: Der Port SnvLoadSource ändert seine Signatur auf Result<String, VariantFilterError> (Adapter Molgen.rs, Abschnitt SnvLoadSource in docs/techdocs/interfaces.md). Namen neuer Einträge dürfen SnvLoad oder SnvFilter nicht enthalten (Architekturtest R-LAYER-3). R-CONC-5: Ab 2026-11-24 gilt der Stopp vor Änderungen an Api und Application/load*, falls die Klärung zu TASK-016 fehlt.

### Decided

- Noch nichts; D1–D4 liegen mit Empfehlung beim Projektinhaber.

### Open

- D1–D4 siehe Kopf.

## 2026-11-16 — Entscheidungen und Umsetzung

### Discussed

- D1: Durchreichen verletzt keine Architekturregel; „unverändert bis Api“ ist Konzept der Story-Spec. Umschlüsseln (b) hätte den Code erhalten, Durchreichen (a) ändert ihn für den Cache-Ausfall.
- D2: R-ERR-4 verlangt Wiederverwendung, solange die Antwort gleich bleibt; ein Eintrag „Datenmodell ungültig“ hätte dieselbe Antwort wie LoadFailed.
- D3: Der Handler prüfte leere und doppelte Patientenlisten vor validate_request; die zweite Prüfung war über den Endpunkt unerreichbar.

### Decided

- D1 = a (durchreichen). Der Projektinhaber nimmt die Codeänderung für den Cache-Ausfall beim Laden hin.
- D2 = LoadFailed wiederverwenden (Vorschlag der KI vom Projektinhaber übernommen); Kriterium 2 geändert.
- D3 wie vorgeschlagen; D4 = Tests im Muster anpassen.
- Umsetzung nach Plan: Tests zuerst (Tabelle in error_translation, Duplikate in load_endpoint_errors), dann Enum und Übersetzung, Port/Loader/Adapter, Use Case und Api, Doku. cargo test grün, keine Warnungen.

### Open

- Siehe Kopf.
