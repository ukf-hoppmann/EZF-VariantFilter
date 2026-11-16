# TASK-018 — Ladefehler auf das gemeinsame Fehler-Enum umstellen

## State

- Goal/Status: In Arbeit; Umsetzungsplan (§1–§6) liegt dem Projektinhaber zur Freigabe vor, noch kein Code.
- Next step: Entscheidungen D1–D4 und Freigabe des Plans abwarten, dann §1 (Tests zuerst).
- Open:
  - D1: Cache-Ausfall beim Laden – Code variant_filter_load_failed behalten (Umschlüsseln auf LoadFailed in load.rs, Empfehlung) oder auf variant_filter_cache_failed wechseln (2026-11-16)
  - D2: Eintrag „Datenmodell ungültig“ – eigener Benutzertext (Empfehlung, erfüllt R-ERR-4) und Domain-Funktionen liefern den Eintrag direkt (2026-11-16)
  - D3: Fehler, die nur Api am Ladeendpunkt feststellt – Eintrag InvalidLoadRequest und Wegfall der doppelten Prüfungen im Handler (Empfehlung) (2026-11-16)
  - D4: Bestehende Tests, die auf die entfallenden Typen prüfen, werden in der Form angepasst, nicht im Inhalt (2026-11-16)
- Decided:
  - SnvModelError reist als Detail eines Eintrags „Datenmodell ungültig“ mit (Variante A) und zieht an den Ort des gemeinsamen Enums (2026-11-13)
  - Status und Codes von /loadSnvData bleiben unverändert (2026-11-13)
- References: Spec der Story STORY-006_spec.md; TASK-017; docs/development/interfaces/error-handling.md; src/Domain/Error.rs, src/Application/load.rs (SnvLoadError, SnvSourceError), src/Application/snvloader.rs (SnvLoadReadError), src/Domain/RawData.rs (SnvModelError), src/Adapters/Reading/Molgen.rs, src/Api/mod.rs (load_error); tests/snv_load.rs, tests/process_tracker_redesign.rs, tests/implementation/integration/error_translation.rs, load_endpoint_errors.rs

State confirmed after entry 2026-11-16 — Umsetzungsplan: Befunde aus dem Code und offene Entscheidungen (ac595499d1f3)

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
