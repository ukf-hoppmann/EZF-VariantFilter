# STORY-008 — Spec

## Was und warum

Der Ladeablauf der Oberfläche ist zweistufig und mit ihr abgestimmt:

1. Man wählt den Patienten über `PatientSearch` (gibt es schon).
2. Die Oberfläche fragt die Analysen dieses Patienten ab und zeigt je Analyse: Id, Datum, Pipeline, Referenzgenom, die zugehörigen Proben und ob genetische Daten vorliegen. Man wählt eine; gibt es nur eine, ist sie vorausgewählt.
3. `POST /loadSnvData` bekommt Patient und Analyse statt nur `patient_ids`; das Backend lädt die Varianten in den Sitzungs-Cache.
4. `GET /getSnvTable` liest aus dem Cache. Das passiert erst nach dem Laden und gehört zur UI-Story `STORY-025` (ID des UI-Backlogs, nicht dieses Backlogs); hier ändert sich daran nichts.

Die Prüfung, ob eine Analyse genetische Daten enthält, gehört in die Analysenliste (Schritt 2). Dadurch wählt niemand eine Analyse, deren Laden ins Leere läuft. Die frühere Idee einer Vorabprüfung für eine Liste von Patienten (`POST /checkSnvAvailability`) entfällt.

## Teil A: Analysen eines Patienten abfragen (neu)

Endpunkt `GET /getPatientAnalyses?patient_id=<uuid>` (entschieden 2026-12-10: GET, genau ein Patient je Aufruf), nur lesend, ändert keinen Cache.

Ein eigener Endpunkt, weil er den Join `samples → sequences → seq_ana_maps` serverseitig kapselt. Anfrage: eine Patienten-ID. Antwort `200`: Liste der Analysen, neueste zuerst nach `analyses.created_at`, bei Gleichstand nach `id` (Regel des Projektinhabers vom 2026-11-26: ein erneuter Upload ist meist die korrigierte Fassung; die Analyse-IDs sind zufällige GUIDs, eine Reihenfolge nach `id` allein hat keine Bedeutung). Je Analyse:

- `analysis_id`
- die drei Datumsfelder `created_at`, `start_of_analysis`, `date_of_report`; welches sie anzeigt, entscheidet die Oberfläche (entschieden 2026-12-10)
- Pipeline: `pipelines.pipeline_name` und `pipelines.pipeline_version` über `analyses.pipeline_id`
- Referenzgenom: `reference_genomes.reference_genome_name` über `analyses.reference_genome_id`
- die Proben der Analyse (über `seq_ana_maps → sequences → samples`): `sample_id`, `sample_type`, `tissue_type`, `tumor_cell_content` (entschieden 2026-12-10)
- `has_snv_data`: wahr, wenn die Analyse mindestens einen SNV-Datensatz hat (entschieden 2026-12-10); in SQL: es gibt eine Zeile in `analysis_specific_variants` dieser Analyse, deren `variant_id` in `simple_variants` steht, gleiche Abgrenzung wie in `sql/snv_loaded.sql`

Ein Patient ohne Analysen ergibt eine leere Liste. Eine ungültige Patienten-ID wird abgelehnt. Scheitert das Lesen in der Datenbank, antwortet der Endpunkt mit einem eigenen Eintrag des Fehler-Enums (Meldung passend zur Analysenliste, nicht die von `LoadFailed`) und schreibt einen Logeintrag ohne Patientendaten (R-SEC-2).

## Teil B: Gezielt laden

`POST /loadSnvData` nimmt `selections: [{patient_id, analysis_id}]` (Familien brauchen mehrere Patienten; der Filter arbeitet mit Index und Elternteilen). `patient_ids` wird nicht mehr akzeptiert; die Oberfläche ist der einzige Aufrufer (entschieden 2026-12-10). Fehlt die Analyse, gibt es keinen Rückfall auf eine automatische Wahl, sondern einen Fehler.

- Eine gewählte Analyse ohne SNV-Datensatz wird mit 4xx und einem eigenen Eintrag des Fehler-Enums abgelehnt. Die Oberfläche soll das verhindern; das Backend sichert den Fall ab (entschieden 2026-12-10).

- Das Backend prüft, dass die Analyse über `samples → sequences → seq_ana_maps` zum Patienten gehört.
- Leere Auswahl und doppelte Patienten werden wie heute abgelehnt (`missing_patient_ids`, `duplicate_patient_ids` oder gleichwertige Einträge des Fehler-Enums).
- Die automatische Analysewahl in `sql/snv_loaded.sql` (`TOP (1) … ORDER BY a.id`) und die Warnung `TEMPORARY_ANALYSIS_AUTO_SELECTION` entfallen; `Application/load.rs::selection_warnings()` wird angepasst.
- Der Antwortvertrag (`status`, `load_id`, `generation`, `patients` mit `analysis_id`, `variant_count`, `annotation_names`, `warnings`) und der Sitzungsstand (`STORY-007`) bleiben, soweit nicht ausdrücklich entschieden.

## Entscheidungen, die noch fehlen

- Keine. Alle Punkte sind entschieden (2026-12-10).

## SQL-Ablage

Alle SQL-Abfragen liegen zentral als eigene Dateien unter `sql/`, werden mit `rust_embed` eingebettet und über `Support::read_sql_asset` gelesen; kein SQL-Text im Rust-Code (R-API-4). Die neuen Abfragen dieser Story (Analysenliste; geändertes Laden mit Zuordnungs- und SNV-Prüfung) kommen ebenso dorthin. Jede Abfrage ist eine eigene, einzeln prüfbare Datei; vorerst flach in `sql/`, eine Ordnerstruktur erst, wenn es mehr werden (Projektinhaber, 2026-12-10).

## Heutiger Code (Fakten)

- `Api/mod.rs::load_snv_data` dekodiert `LoadRequest { patient_ids }`; `Application/load.rs::validate_request` prüft leer und Doppelte.
- `Application/load.rs` definiert den Port `SnvLoadSource`; `Adapters/Reading/Molgen.rs::MolgenSnvSource` führt `sql/snv_loaded.sql` über `execute_database_query` aus, die IDs als ein JSON-Textparameter.
- `sql/snv_loaded.sql` wählt je Patient die erste Analyse (`TOP (1) … ORDER BY a.id`) über `samples → sequences → seq_ana_maps → analyses`; das Asset liefert auch `reference_genome_id` und `pipeline_id` der Analyse.
- `docs/development/interfaces/snv-load.md` beschreibt die automatische Wahl als temporär bis `TASK-007` (dort die Verweise auf den zurückgewiesenen `TASK-007` auf diese Story umstellen, ebenso die Erwähnung in `STORY-011_spec.md`).
- Die UI-Teile der Auswahl liegen außerhalb dieses Repos; hier zählen Backend, Doku und Tests. Die explizite Auswahl wird vor dem Livegang gebaut (Projektinhaber, 2026-11-26).

## Randbedingungen

- R-LAYER-1: Port für die Analysenliste in `Application`, Implementierung in `Adapters`; neue Anfrage- und Antworttypen in `Domain/SnvLoad.rs` (R-LAYER-3).
- R-API-1: der neue Endpunkt wird nur im Manifest in `Api` deklariert.
- R-API-3, R-ERR-1, R-ERR-2, R-ERR-4: Fehler über das gemeinsame Fehler-Enum, Eingabefehler als 4xx, keine 200-Antwort mit Fehlerobjekt. Vor dem Ändern von Fehlern `docs/development/interfaces/error-handling.md` lesen.
- R-API-4: SQL nur aus `sql/`, gebundene Parameter.
- R-SEC-2: keine Patienten-IDs in Logs oder Diagnosen, außer Datenbank-UUIDs, wo sie helfen.
- R-CONC-5: Abbruch-Token vor dem Datenbankaufruf prüfen (Analysenliste wie Laden).
- R-CACHE-6 und R-SEC-3: Das Laden schreibt wie bisher nur über den Zugriff `raw` und den Sitzungsstand `state`; die Analysenliste liest und ändert keinen Cache.
- Das Laden prüft heute nicht, welche Patienten ein Nutzer sehen darf (`_user_id` wird in `MolgenSnvSource` nicht benutzt); die Analysenliste erbt das, in der Doku erwähnen.

## Betroffene Dateien (erwartet)

`Api/mod.rs`, ein neuer Port in `Application/` für die Analysenliste, `Application/load.rs`, `Adapters/Reading/Molgen.rs`, ein neues Asset in `sql/` und Änderung von `sql/snv_loaded.sql`, `Domain/SnvLoad.rs`, `docs/development/interfaces/snv-load.md`, `docs/techdocs/interfaces.md`, Tests (Fake-Host wie bei den Ladetests, funktionaler Filtertest, der `/loadSnvData` benutzt).

## Tasks

- `NEW-analysenliste`: Teil A (Analysenliste).
- `NEW-gezielt-laden`: Teil B (gezieltes Laden), nach Teil A.

## Abnahme

Die Abschlusskriterien von `STORY-008`.
