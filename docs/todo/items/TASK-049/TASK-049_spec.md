# TASK-049 — Spec

## Was und warum

Erster Schritt von `STORY-008`. Die Oberfläche wählt einen Patienten über
`PatientSearch` und braucht dann seine Analysen, um eine zum Laden auszuwählen.
Dieser Task baut den nur lesenden Endpunkt dafür. Das Laden selbst
(`POST /loadSnvData`) bleibt in diesem Task unverändert; es wird in
`TASK-050` umgestellt.

Hintergrund und Entscheidungswege: Notizen von `STORY-008`.

## Endpunkt

`GET /getPatientAnalyses?patient_id=<uuid>`

- Im Manifest in `Api` deklariert (R-API-1), wie `/getSnvState` und
  `/getSnvTable` mit `get(...)`, Query-Parameter im Endpunkt-Deskriptor
  beschrieben, `.authenticated_only()`.
- Genau ein Patient je Aufruf. Familien rufen den Endpunkt je Patient auf.
- Nur lesend: Der Aufruf schreibt und liest keinen Cache (weder `raw` noch
  `state` noch den Filter-Cache) und braucht keine geladenen Daten.
- `session_id` wird nicht gebraucht und nicht geloggt (R-API-2).

## Antwort `200`

JSON-Objekt mit einer Liste `analyses`. Typen in `Domain/SnvLoad.rs`
(entschieden 2026-12-10): `PatientAnalysesResponse`, `PatientAnalysis`,
`AnalysisPipeline`, `AnalysisReferenceGenome`, `AnalysisSample`. Datumsfelder
als Text, wie die Datenbank sie liefert; alle Anzeigefelder optional (`null`).

```json
{
  "patient_id": "…",
  "analyses": [
    {
      "analysis_id": "…",
      "created_at": "2026-11-03T10:12:00",
      "start_of_analysis": "2026-11-01T08:00:00",
      "date_of_report": "2026-11-05T00:00:00",
      "pipeline": { "name": "…", "version": "…" },
      "reference_genome": { "name": "GRCh38" },
      "samples": [
        { "sample_id": "…", "sample_type": "…", "tissue_type": "…", "tumor_cell_content": 60 }
      ],
      "has_snv_data": true
    }
  ]
}
```

- **Reihenfolge:** neueste zuerst nach `analyses.created_at` (ohne Datum ans
  Ende), bei Gleichstand nach `analysis_id`. Sortiert im Anwendungsfall, nicht
  im SQL, damit sie per Unit-Test prüfbar ist (entschieden 2026-12-10). Grund (Projektinhaber, 2026-11-26): ein erneuter Upload
  ist meist die korrigierte Fassung; die Analyse-IDs sind zufällige GUIDs.
- **Datumsfelder:** alle drei (`created_at`, `start_of_analysis`,
  `date_of_report`) werden geliefert; welches angezeigt wird, entscheidet die
  Oberfläche. Felder, die in der Datenbank leer sind, kommen als `null`.
- **Pipeline:** `pipelines.pipeline_name` und `pipelines.pipeline_version` über
  `analyses.pipeline_id`. `pipeline_metadata` wird nicht geliefert.
- **Referenzgenom:** `reference_genomes.reference_genome_name` über
  `analyses.reference_genome_id`.
- Pipeline oder Referenzgenom, die nicht gefunden werden: `null` statt eines
  Fehlers (LEFT JOIN), damit eine unvollständige Analyse trotzdem sichtbar ist.
- **Proben:** alle Proben der Analyse über
  `seq_ana_maps → sequences → samples`, ohne Duplikate, mit `sample_id`,
  `sample_type`, `tissue_type`, `tumor_cell_content`. Reihenfolge stabil
  (Vorschlag: nach `samples.sample_id`).
- **`has_snv_data`:** wahr, wenn es eine Zeile in `analysis_specific_variants`
  mit dieser `analysis_id` gibt, deren `variant_id` in `simple_variants` steht.
  Das ist dieselbe Abgrenzung von SNVs wie in `sql/snv_loaded.sql`
  (Kopienzahl-Varianten und Fusionen zählen nicht). Als `EXISTS`, nicht als
  Zählung.
- Ein Patient ohne Analysen: `200` mit leerer Liste. Ob der Patient überhaupt
  existiert, wird nicht geprüft (eine unbekannte, gültige UUID ergibt ebenfalls
  eine leere Liste).

## Fehler

Vor dem Ändern `docs/development/interfaces/error-handling.md` lesen
(R-API-3, R-ERR-1, R-ERR-2, R-ERR-4).

- **`patient_id` fehlt oder ist keine UUID:** 4xx. Kein bestehender Eintrag
  passt (`InvalidLoadRequest` meint den Body des Ladens,
  `MissingPatientIds` die Ladeliste; beide Meldungen sprechen vom Laden).
  Neuer Eintrag `InvalidPatientId` (entschieden 2026-12-10).
- **Lesen in der Datenbank schlägt fehl** (Abfrage, fehlendes SQL-Asset,
  unlesbares Ergebnis): eigener 5xx-Eintrag `AnalysisListFailed`, mit
  einer Nutzermeldung, die zur Analysenliste passt (nicht die von
  `LoadFailed` „The SNV data could not be loaded“). Entschieden vom
  Projektinhaber am 2026-12-10. Ursache in `detail`.
- **Logeintrag** beim fehlgeschlagenen Lesen (Projektinhaber, 2026-12-10):
  Fehlerstufe, mit Ursache; keine Patientendaten, kein `session_id`. Die
  Patienten-ID ist eine Datenbank-UUID und darf nach R-SEC-2 erscheinen, wenn
  sie bei der Fehlersuche hilft.
- Abbruch (R-CONC-5): Es genügt die bestehende Prüfung in
  `lib.rs::handle_endpoint` vor jeder Verarbeitung; bis zum einzigen
  Datenbankaufruf wird nur der Query-Parameter gelesen. Kein eigener
  Abbruch-Port (Projektinhaber, 2026-12-10).
- Darstellung (`display_handling`, Regel aus `TASK-051`, das
  vorher umgesetzt wird):

  | Eintrag | Status | Code | Meldung | severity | behavior |
  |---|---|---|---|---|---|
  | `InvalidPatientId` | 400 | `invalid_patient_id` | A valid patient ID is required | warning | transient |
  | `AnalysisListFailed` | 500 | `variant_filter_analysis_list_failed` | The analyses of the patient could not be read | error | dismissable |

## SQL

Eine neue Datei in `sql/` (Vorschlag: `sql/patient_analyses.sql`), flach neben
`snv_loaded.sql`. SQL nur dort, nicht im Rust-Code; Patienten-ID als gebundener
Parameter (R-API-4). Gelesen wie das Laden über `rust_embed` und
`Support::read_sql_asset`.

Form (entschieden 2026-12-10): `sql/patient_analyses.sql` liefert wie
`snv_loaded.sql` eine Spalte `payload` mit den Analysen als JSON-Array
(`FOR JSON PATH`, leer `'[]'`), Patienten-ID als `@p1`. Die Proben sortiert
das SQL nach `samples.sample_id`.

Tabellen und Spalten (aus dem Schema von MolgenDB, vom Projektinhaber gezeigt):

- `samples(id, patient_id, tissue_type, tumor_cell_content, sample_id, sample_type, …)`
- `sequences(id, sample_id, …)`, `seq_ana_maps(analysis_id, sequence_id)`
- `analyses(id, reference_genome_id, pipeline_id, file_id, date_of_report, start_of_analysis, qc, created_at, …)`
- `pipelines(id, pipeline_name, pipeline_version, pipeline_metadata, …)`
- `reference_genomes(id, reference_genome_name, …)`
- `analysis_specific_variants(id, variant_id, tool_id, analysis_id, …)`, `simple_variants(id, variant_id, …)`

## Schichten und Dateien

- `Domain/SnvLoad.rs`: Antworttypen der Analysenliste (R-LAYER-3).
- `Domain/Error.rs`: die zwei neuen Einträge mit Doc-Kommentar (wann sie gelten).
- `Application/analyses.rs` (neu): Port `PatientAnalysesSource`
  (`analyses_of(&self, user_id: &str, patient_id: Uuid) -> Result<Vec<PatientAnalysis>, VariantFilterError>`)
  und der Anwendungsfall `list_patient_analyses` (Aufruf, Sortierung,
  Logeintrag bei Fehler).
- `Adapters/Reading/Molgen.rs`: Implementierung über `execute_database_query`.
- `Adapters/Reading/Demo.rs`: Demo-Implementierung (siehe unten).
- `Api/mod.rs`: Manifest-Eintrag, Routing, Lesen des Query-Parameters,
  Abbildung der Fehler.
- `sql/patient_analyses.sql` (neu).
- Doku: `docs/development/interfaces/snv-load.md` (neuer Abschnitt
  „GET /getPatientAnalyses“), `docs/techdocs/interfaces.md`, ggf.
  `docs/development/interfaces.md` (Katalog).

## Demo-Modus

Mit `data_source.mode = "demo"` gibt es keine Datenbank. Die Demo-Quelle
liefert je Patient eine erfundene, deterministische Analyse mit
`has_snv_data: true`. Die `analysis_id` wird aus der `patient_id`
abgeleitet (`pub fn demo_analysis_id`, XOR mit einer festen Konstante), damit `TASK-050` im Demo-Modus genau diese Analyse laden
kann. Keine echten Daten (R-SEC-2).

## Randbedingungen

R-LAYER-1/-3, R-API-1/-3/-4, R-ERR-1/-2/-4, R-SEC-2, R-CONC-1/-5. Das Laden
prüft heute nicht, welche Patienten ein Nutzer sehen darf (`_user_id` in
`MolgenSnvSource` ungenutzt); die Analysenliste erbt das. In der Doku
erwähnen.

## Tests

- Unit: Anwendungsfall mit einem Fake-Port (Reihenfolge, leere Liste,
  Lesefehler → neuer 5xx-Eintrag). Abbruch als Integrationstest: 499 ohne
  Datenbankanfrage.
- Integration über den Fake-Host (`tests/helpers/fake_host.rs`): Manifest
  enthält den Endpunkt; gültiger Aufruf gibt 200; fehlender und ungültiger
  `patient_id` geben den neuen 4xx-Eintrag; Datenbankfehler gibt den neuen
  5xx-Eintrag; die Anfrage an die Datenbank nutzt die neue SQL-Datei und bindet
  die Patienten-ID als Parameter (wie `load_database_request.rs`); kein Cache
  wird berührt.
- Demo-Modus liefert eine Analyse je Patient.
- Die SQL selbst läuft in den Tests nicht gegen eine echte Datenbank; das
  bleibt eine manuelle Prüfung gegen MolgenDB (Reihenfolge, `has_snv_data`,
  Namen).

## Abnahme

Die Abschlusskriterien von `TASK-049`.
