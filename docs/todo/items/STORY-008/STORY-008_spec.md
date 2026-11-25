# STORY-008 — Spec

## Was und warum

Die Oberfläche markiert jeden Treffer und jeden Chip mit „SNV-Daten vorhanden“, damit niemand Patienten auswählt, die `/loadSnvData` für die ganze Auswahl abbrechen lassen. Der Aufruf liest nur und ändert keinen Cache.

## Vertrag, den die Oberfläche wünscht

`POST /checkSnvAvailability` (Name offen):

```json
{ "patient_ids": ["…", "…"] }
```

Antwort `200`:

```json
{ "patients": [
  { "patient_id": "…", "has_snv_data": true, "analysis_count": 1 },
  { "patient_id": "…", "has_snv_data": false, "analysis_count": 0 }
] }
```

- Nur lesend; schnell genug für etwa 20 Patienten je Aufruf.
- Unbekannte Patienten-IDs ergeben `has_snv_data: false`.
- Validierung wie bei `/loadSnvData` (leere Liste, Doppelte).
- Die Antwort behält die Reihenfolge der Anfrage.

## Heutiger Code (Fakten)

- `Api/mod.rs::load_snv_data` dekodiert `LoadRequest { patient_ids }`; `Application/load.rs::validate_request` prüft leer und Doppelte.
- `Application/load.rs` definiert den Port `SnvLoadSource`; `Adapters/Reading/Molgen.rs::MolgenSnvSource` führt `sql/snv_loaded.sql` über `execute_database_query` aus, die IDs als ein JSON-Textparameter.
- Die Analyse eines Patienten findet man über `samples → sequences → seq_ana_maps → analyses`.

## Randbedingungen

R-LAYER-1 (Port in `Application`, Implementierung in `Adapters`), R-API-4 (SQL nur aus `sql/`, gebundene Parameter), R-ERR-1 und R-ERR-4 (gemeinsames Fehler-Enum; für die Validierung `InvalidLoadRequest`, `MissingPatientIds`, `DuplicatePatientIds` wiederverwenden), R-SEC-2 (keine Patienten-IDs in Logs oder Diagnosen, außer Datenbank-UUIDs, wo sie helfen), R-CONC-5 (Abbruch-Token vor dem Datenbankaufruf prüfen).

## Betroffene Dateien (erwartet)

`Api/mod.rs`, ein neuer Port in `Application/`, `Adapters/Reading/Molgen.rs`, ein neues Asset in `sql/`, `Domain/SnvLoad.rs` (Anfrage- und Antworttypen), `docs/development/interfaces/snv-load.md`, `docs/techdocs/interfaces.md`, Tests (Fake-Host wie bei den Ladetests).

## Abnahme

Die Abschlusskriterien von `STORY-008`.
