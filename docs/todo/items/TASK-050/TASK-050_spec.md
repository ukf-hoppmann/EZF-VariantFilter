# TASK-050 — Spec

## Was und warum

Zweiter Schritt von `STORY-008`. Nachdem die Oberfläche über
`GET /getPatientAnalyses` (`TASK-049`) eine Analyse je Patient
gewählt hat, lädt `POST /loadSnvData` genau diese Analysen in den
Sitzungs-Cache. Die vorläufige automatische Wahl der ersten Analyse entfällt.
`GET /getSnvTable` bleibt unverändert.

Hintergrund und Entscheidungswege: Notizen von `STORY-008`.

## Anfrage

```json
{ "selections": [
    { "patient_id": "11111111-…", "analysis_id": "aaaaaaaa-…" },
    { "patient_id": "22222222-…", "analysis_id": "bbbbbbbb-…" }
] }
```

- Eine Liste von Paaren, weil Familien mehrere Patienten laden (Index und
  Eltern für den Filter).
- `patient_ids` wird nicht mehr akzeptiert; die Oberfläche ist der einzige
  Aufrufer (Projektinhaber, 2026-12-10). Ein Body mit `patient_ids` oder ohne
  `selections` ist eine ungültige Anfrage (`InvalidLoadRequest`, 4xx).
- Beide Felder je Paar sind Pflicht. Eine fehlende `analysis_id` ist ein
  Fehler, kein Rückfall auf eine automatische Wahl.
- Die Reihenfolge der Paare bleibt wie bisher die Reihenfolge der Patienten.

## Prüfungen (alle vor dem Veröffentlichen; bei Fehler bleibt ein bestehender Cache unverändert)

1. **Leere Auswahl:** 4xx, `MissingPatientIds` (Text in `detail` auf
   `selections` anpassen).
2. **Doppelter Patient** in `selections`: 4xx, `DuplicatePatientIds`.
3. **Analyse gehört nicht zum Patienten** (keine Verbindung über
   `samples → sequences → seq_ana_maps`; auch unbekannte Analyse): 4xx. Neuer
   Eintrag des Fehler-Enums (`AnalysisNotOfPatient`, entschieden 2026-12-10); Begründung
   nach R-ERR-4 im Umsetzungsplan: die Oberfläche braucht eine eigene
   Meldung.
4. **Analyse ohne SNV-Datensatz** (keine Zeile in `analysis_specific_variants`
   mit Eintrag in `simple_variants`; dieselbe Regel wie `has_snv_data` der
   Analysenliste): 4xx, eigener neuer Eintrag (
   `AnalysisWithoutSnvData`; Projektinhaber, 2026-12-10). Die Oberfläche soll
   solche Analysen gar nicht zum Laden anbieten; das Backend sichert den Fall
   ab.

`detail` nennt Patient und Analyse nur als Datenbank-UUIDs (R-SEC-2).

Die Prüfungen 3 und 4 laufen in einer eigenen, kleinen Prüfabfrage vor dem
Laden (Projektinhaber, 2026-12-10: jede Abfrage behält einen kleinen Auftrag).
Eigene Datei in `sql/` (`sql/snv_selection_check.sql`), die Paare
als ein gebundener JSON-Textparameter; sie liefert je Paar, ob die Analyse zum
Patienten gehört und ob sie SNV-Daten hat. Die Anwendung bildet das auf die
Fehler ab und lädt nur, wenn alle Paare bestehen. Die Prüfung läuft vor dem
Lade-Ticket oder bricht es ab, so dass bei Fehler nichts veröffentlicht wird;
der Abbruch-Token wird vor jedem der beiden Datenbankaufrufe geprüft
(R-CONC-5). Der Port bekommt dafür eine eigene Methode oder einen eigenen
Port; das legt der Umsetzungsplan fest.

## SQL

`sql/snv_loaded.sql` bekommt die Paare statt der Patienten-IDs (ein
gebundener JSON-Textparameter wie heute, R-API-4) und lädt genau die gewählten
Analysen. Die Unterabfrage `TOP (1) … ORDER BY a.id` entfällt. SQL bleibt in
`sql/`.

## Antwort

Das Feld `status` entfällt aus der Ladeantwort (Projektinhaber, 2026-12-10;
die UI wird angepasst). Mit expliziter Auswahl gibt es keinen Fall „nicht
geladen“ mehr: `SnvLoadStatus::NotLoaded`, `build_not_loaded_response` und
die Warnung `NO_ANALYSIS_FOUND` fallen weg; `load_id` und `generation` sind
immer gesetzt. Ein Patient ohne passende Analyse ist der Fehler aus Prüfung 3.

Der übrige Vertrag (`load_id`, `generation`, `patients` mit `analysis_id` und
Anzeigefeldern, `variant_count`, `annotation_names`, `duration_ms`,
`warnings`) und der Sitzungsstand (`state`, `GET /getSnvState`) bleiben. Die
`analysis_id` in `patients` ist die gewählte. Ob `GET /getSnvState` ein
eigenes `status`-Feld hat (`none`/`loaded`), ist davon nicht betroffen.

Entfällt außerdem die Warnung `TEMPORARY_ANALYSIS_AUTO_SELECTION` (Code und
`Application/load.rs::selection_warnings()`).

Bleiben: `GENERAL_ANNOTATION_MISMATCH`, `PATIENT_SPECIFIC_ANNOTATIONS_EMPTY`.

## Fehlerdarstellung

Die neuen Fehler bekommen `display_handling` (SDK-Vertrag 12) nach der Regel
aus `TASK-051`, das vorher umgesetzt wird:

| Fehler | Status | Code | severity | behavior |
|---|---|---|---|---|
| Analyse gehört nicht zum Patienten | 400 | `analysis_not_of_patient` | warning | dismissable |
| Analyse ohne SNV-Daten | 400 | `analysis_without_snv_data` | warning | transient |

## Demo-Modus

Die Demo-Quelle nimmt die Paare. Sie lädt die Analyse, die ihre Analysenliste
für den Patienten anbietet (aus der `patient_id` abgeleitete `analysis_id`,
siehe `TASK-049`). Eine andere `analysis_id` wird wie in Prüfung 3
abgelehnt.

## Schichten und Dateien

- `Domain/SnvLoad.rs`: `LoadSnvDataRequest` mit Auswahlpaaren;
  `AnalysisSelection.analysis_id` wird Pflicht, soweit der Umsetzungsplan das
  ohne Bruch im Sitzungsstand kann; Warncodes entfernen.
- `Domain/Error.rs`: zwei neue Einträge mit Doc-Kommentar.
- `Application/load.rs`: Port `SnvLoadSource::load` nimmt die Paare;
  `validate_request` auf `selections`; `selection_warnings()` und der
  Not-loaded-Fall anpassen.
- `Adapters/Reading/Molgen.rs`, `Adapters/Reading/Demo.rs`.
- `Api/mod.rs`: `LoadRequest`, Beispiel im Manifest
  (`load_snv_data_request_example`).
- `sql/snv_loaded.sql`, neu `sql/snv_selection_check.sql`.
- Doku: `docs/development/interfaces/snv-load.md` (Abschnitte
  „POST /loadSnvData“, „Analysis selection (temporary)“ ersetzen, „Missing
  analysis“, „Scope“; Verweise auf `TASK-007` auf `STORY-008` umstellen),
  `docs/techdocs/interfaces.md`, Diagramme in `docs/techdocs/diagrams/`, falls
  sie die automatische Wahl zeigen; Erwähnung von `TASK-007` in
  `STORY-011_spec.md` auf `STORY-008` umstellen.

## Randbedingungen

R-LAYER-1/-3, R-API-1/-3/-4, R-ERR-1/-2/-4, R-SEC-2/-3, R-CONC-2/-5,
R-CACHE-6 (das Laden schreibt wie bisher nur über `raw` und `state`). Die
Prüfung „eine Analyse gehört genau einem Patienten“
(`SnvModelError::AnalysisSharedByPatients`) bleibt.

## Tests

- Unit (`tests/implementation/unit/load.rs` u. a.): Validierung (leer,
  doppelt, fehlende `analysis_id`), Abbildung der Prüfungen 3 und 4 auf die
  neuen Einträge, keine Auto-Warnung mehr.
- Fake-Host (`tests/helpers/fake_host.rs`: `load`, `load_patients` auf
  `selections` umstellen), `load_endpoint_errors.rs`,
  `load_database_request.rs` (gebundener Parameter enthält die Paare),
  `owner_mismatch_endpoints.rs`, `plugin_lifecycle.rs`, `state_endpoint.rs`.
- Funktionaler Filtertest `tests/functional/filters/` (lädt über
  `/loadSnvData`) mit `selections`.
- Demo-Modus: Laden der angebotenen Analyse gelingt, eine fremde wird
  abgelehnt.
- SQL gegen echte MolgenDB: manuelle Prüfung.

## Abnahme

Die Abschlusskriterien von `TASK-050`.

## Entscheidungen zum Umsetzungsplan (2026-12-10)

- **Abbruch:** neuer Port `Application/cancellation.rs`
  (`CancellationProbe::is_cancelled`); `lib.rs` reicht den Token an `Api`
  weiter, `Api` passt ihn an. Das Laden prüft vor der Prüfabfrage, vor der
  Ladeabfrage und vor dem Veröffentlichen (R-CONC-5).
- **Port:** `SnvLoadSource` bekommt `check(user_id, selections) ->
  Vec<SelectionCheck>`; `load` nimmt die Paare. `SelectionCheck { patient_id,
  analysis_id, belongs_to_patient, has_snv_data }` in `Domain/SnvLoad.rs`. Die
  Prüfung läuft vor `begin_load`. Unvollständiges Prüfergebnis: `LoadFailed`.
- **Anfrage:** `LoadRequest { selections }` mit `deny_unknown_fields`.
- **Pflichtfelder:** `AnalysisSelection.analysis_id` und
  `LoadedPatient.analysis_id` sind `Uuid`, `load_id` und `generation` nicht
  mehr optional.
- **Mehrere fehlerhafte Paare:** ein Fehler; gehört irgendeine Analyse nicht
  zum Patienten, `AnalysisNotOfPatient`, sonst `AnalysisWithoutSnvData`;
  `detail` nennt alle betroffenen Paare als UUIDs.
- **Meldungen:** `AnalysisNotOfPatient` „The selected analysis does not belong
  to the patient“, `AnalysisWithoutSnvData` „The selected analysis has no SNV
  data“.
- **Version:** Patch, obwohl sich die Ladeanfrage inkompatibel ändert: vor dem
  ersten Release, das Feature wird erst aufgebaut, die UI zieht mit
  (Projektinhaber).
