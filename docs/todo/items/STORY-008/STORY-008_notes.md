# STORY-008 — Analysen eines Patienten anbieten und gezielt laden

## State

- Goal/Status: Abgeschlossen, vom Projektinhaber bestätigt und archiviert; Release v0.14.1. (2026-12-10)
- Next step: Keiner; meldet der Projektinhaber Fehler im SQL gegen MolgenDB, wird nachgebessert. (2026-12-10)
- Open:
  - Keine auf Story-Ebene; Namen von Antworttypen und neuen Fehlereinträgen legt der jeweilige Umsetzungsplan fest (2026-12-10)
- Decided:
  - Release als Patch für TASK-049 und TASK-050 (2026-12-10)
  - `display_handling` der neuen Fehler nach R-ERR-5 und der Vorgabe aus TASK-051; in den Specs von TASK-049 und TASK-050 eingetragen (2026-12-10)
  - Ablauf: Patient suchen, Analysen abfragen und wählen (bei einer vorausgewählt), mit Patient und Analyse laden, danach aus dem Cache lesen (2026-12-09)
  - Die Prüfung auf genetische Daten gehört in die Analysenliste, nicht in eine Patientenliste; `POST /checkSnvAvailability` entfällt (2026-12-09)
  - `getSnvTable` bleibt unverändert; es gehört zur UI-Story `STORY-025` (2026-12-09)
  - Analysenliste nur lesend, kein Cache wird geändert (2026-11-25)
  - Analysenliste: neueste zuerst nach `created_at`, bei Gleichstand nach `id`; übernommen aus `TASK-047` (2026-12-10)
  - Eigener Endpunkt für die Analysen; kein Rückfall auf automatische Wahl, fehlende Analyse ist ein Fehler; die explizite Auswahl kommt vor dem Livegang; übernommen aus `TASK-007` (2026-12-10)
  - `has_snv_data`: wahr, wenn die Analyse mindestens einen SNV-Datensatz hat (2026-12-10)
  - Laden einer Analyse ohne SNV-Daten wird mit 4xx und eigenem Fehlereintrag abgelehnt; die UI soll das verhindern, das Backend sichert ab (2026-12-10)
  - Ladeanfrage `selections: [{patient_id, analysis_id}]`; `patient_ids` wird nicht mehr akzeptiert (2026-12-10)
  - Fehlgeschlagenes Lesen der Analysenliste: eigener Eintrag im Fehler-Enum, mit Logeintrag (2026-12-10)
  - Geteilt in TASK-049 (Analysenliste) und TASK-050 (gezieltes Laden), beide Pflicht für die Story, in dieser Reihenfolge (2026-12-10)
  - Alle drei Datumsfelder der Analyse werden geliefert; die Oberfläche wählt, welches sie zeigt (2026-12-10)
  - Anzeigefelder: Pipeline-Name und -Version aus `pipelines`, Referenzgenom-Name aus `reference_genomes`; Proben mit Nummer, Art, Gewebe, Tumoranteil (2026-12-10)
  - Analysenliste ist `GET /getPatientAnalyses?patient_id=<uuid>`, ein Patient je Aufruf (2026-12-10)
  - SQL bleibt als eigene, einzeln prüfbare Dateien flach unter `sql/` (R-API-4), nicht im Code; Unterordner erst, wenn es mehr Dateien werden (2026-12-10)
- References: Spec STORY-008_spec.md; Tasks TASK-049, TASK-050; `/loadSnvData` in `docs/development/interfaces/snv-load.md`; `TASK-007`, `TASK-047` (zurückgewiesen, ersetzt)

State confirmed after entry 2026-12-10 — Story bestätigt (37e2627a34a4)

## 2026-11-25 — Anfrage der Oberfläche und Codeprüfung

### Discussed

- Wunsch der Oberfläche: bei jedem Treffer und jedem Chip anzeigen, ob SNV-Daten vorliegen, damit Patienten ohne Daten nicht geladen werden; heute bricht ein Patient ohne Analyse den ganzen Ladevorgang ab (`not_loaded`, `NO_ANALYSIS_FOUND`).
- Codeprüfung: Das Laden wählt je Patient die erste Analyse über `samples → sequences → seq_ana_maps → analyses` (`sql/snv_loaded.sql`); derselbe Join liefert `analysis_count`. Das Laden liest über einen Port (`SnvLoadSource`), implementiert in `Adapters/Reading/Molgen.rs`; die Prüfung braucht einen zweiten, nur lesenden Port und ein SQL-Asset (R-API-4: gebundene Parameter, SQL nur aus `sql/`). Die Validierung (leer, Doppelte) gibt es in `validate_request`.
- Bedeutung von `has_snv_data`: „Eine Analyse existiert“ entspricht genau dem, was das Laden abbrechen lässt, und ist billig. „Mindestens eine SNV-Zeile“ ist wörtlicher, braucht aber je Patient eine Zählung über die Variantentabellen; eine Analyse ohne SNVs würde dann vom Verhalten beim Laden abweichen. Empfehlung: Analyse existiert; in der Doku klar benennen.
- `analysis_count` größer als 1 heißt: Das Laden nimmt `analyses[0]` (siehe `TASK-007`).
- Das Laden prüft heute nicht, welche Patienten ein Nutzer sehen darf (`_user_id` wird in `MolgenSnvSource` nicht benutzt); die Prüfung erbt das. Einen Satz in der Doku wert.
- Fehlereintrag: Ein fehlgeschlagenes Lesen wird auf `LoadFailed` mit der Nutzermeldung „The SNV data could not be loaded“ abgebildet; für diesen Aufruf ist die Meldung falsch, daher kann R-ERR-4 einen eigenen Eintrag rechtfertigen.

### Decided

- Nichts über den Kopf hinaus.

### Open

- Siehe Kopf.

## 2026-12-09 — Umbau auf zweistufiges Laden mit Analysenauswahl

### Discussed

- Abgestimmter Ablauf mit der Oberfläche: Patient über `PatientSearch`; Analysen des Patienten (Id, Datum, Pipeline, Referenzgenom, Proben) abfragen und eine wählen, bei nur einer vorausgewählt; `loadSnvData` mit Patient und Analyse; `getSnvTable` liest danach aus dem Cache (UI-Story `STORY-025`).
- Die Prüfung, ob eine Analyse genetische Daten enthält, gehört direkt in die Analysenliste. Damit ersetzt sie die bisherige Vorabprüfung für Patientenlisten (`POST /checkSnvAvailability`) dieser Story.
- Optionen für den Zuschnitt: (a) eine neue Story neben `STORY-008` und diese verwerfen; (b) `STORY-008` umbauen. Gewählt (b), wie vom Projektinhaber angeregt: gleiche Wurzel (Oberfläche will vor dem Laden wissen, was ladbar ist), gleiche Dateien, gleicher Vertrag `/loadSnvData`; eine Story statt zwei, die sich gegenseitig blockieren. Die Teilung in Tasks (Analysenliste, geänderte Ladeanfrage) folgt bei der Umsetzungsplanung.
- Überschneidungen: `TASK-007` (EPIC-004, explizite Analyseauswahl, UI und API) ist inhaltlich in dieser Story aufgegangen; `TASK-047` (neueste Analyse automatisch wählen) wird gegenstandslos, weil die automatische Wahl entfällt. Beide sind offen und nicht begonnen.
- `has_snv_data` war bisher „Analyse existiert“ (billig). Je Analyse ist das immer wahr; sinnvoll ist daher „mindestens eine SNV-Zeile“, was eine Zählung je Analyse braucht.

### Decided

- Story umgebaut (Titel, Ziel, Abschlusskriterien, Zusammenfassung, Spec) auf Analysenliste und gezieltes Laden; Auftrag des Projektinhabers.
- Die Patientenlisten-Prüfung entfällt.

### Open

- Alle Punkte aus dem Kopf; Empfehlungen stehen in der Spec.
- `TASK-007` und `TASK-047`: Vorschlag an den Projektinhaber, beide als durch `STORY-008` ersetzt zurückzuweisen, mit Hinweis in deren Notizen.

## 2026-12-10 — TASK-007 und TASK-047 übernommen und zurückgewiesen

### Discussed

- Der Projektinhaber will `TASK-007` und `TASK-047` als ersetzt zurückweisen, nachdem das für den neuen Zuschnitt Relevante übertragen ist.
- Aus `TASK-007` übernommen: der eigene Endpunkt für die Analysen (kapselt den Join serverseitig); die Zuordnungsprüfung der Analyse zum Patienten; der Vorschlag `selections: [{patient_id, analysis_id}]` als Form der Ladeanfrage; Fehler statt Rückfall bei fehlender Analyse; die explizite Auswahl wird vor dem Livegang gebaut. Nicht übernommen: UI-Teile (außerhalb des Repos), die Zwischenlösung mit der zufälligen Wahl und ihr Warntext, der Nebenbefund zum Upload-Repo.
- Aus `TASK-047` übernommen: die Reihenfolge neueste zuerst nach `created_at`, bei Gleichstand nach `id`, mit Begründung (erneuter Upload ist meist die korrigierte Fassung; Analyse-IDs sind zufällige GUIDs). Sie gilt jetzt für die Analysenliste statt für die automatische Wahl. Nicht übernommen: die Umstellung des Lade-SQL für die automatische Wahl, weil sie entfällt.

### Decided

- Beide Tasks sind zurückgewiesen, ersetzt durch diese Story (Projektinhaber, 2026-12-10).
- Reihenfolge der Analysenliste siehe Kopf.

### Open

- Weiter die Punkte im Kopf.

## 2026-12-10 — Planung: Entscheidungen zu den offenen Punkten

### Discussed

- Frage des Projektinhabers: Wo liegen die SQL-Abfragen? Sie liegen zentral als eigene Dateien unter `sql/` (heute `snv_loaded.sql`), werden per `rust_embed` eingebettet und über `read_sql_asset` gelesen; R-API-4 verbietet SQL-Text im Code. Gewünscht ist die Sammlung wie im EZF-Backend; dessen genaue Ablage (Unterordner, Benennung) ist in dieser Sitzung nicht einsehbar und wird nachgefragt.
- `has_snv_data`: „Analyse existiert“ ist je Analyse immer wahr, daher „mindestens ein SNV-Datensatz“.
- Analyse ohne SNV-Daten laden: Optionen Fehler, `not_loaded` mit Warnung, leerer Datensatz. Die UI soll das gar nicht zulassen; das Backend sichert mit einem Fehler ab.
- Ladeanfrage: Paarliste, weil Familien mehrere Patienten brauchen; `patient_ids` hat außer der Oberfläche keinen Aufrufer.
- Endpunkt: Der Projektinhaber fragt, warum POST statt GET. Bewertung: Der Aufruf liest nur und hat einen einzigen Parameter; GET mit Query-Parameter passt besser und ist im Manifest schon üblich (`/getSnvState`, `/getSnvTable`). Die Patienten-ID im URL ist eine Datenbank-UUID, die R-SEC-2 erlaubt. Empfehlung: `GET /getPatientAnalyses?patient_id=<uuid>`.
- Fehler beim Lesen der Analysenliste: Die Meldung von `LoadFailed` passt nicht; R-ERR-4 rechtfertigt einen eigenen Eintrag, weil der Aufrufer eine andere Meldung braucht.

### Decided

- `has_snv_data` = mindestens ein SNV-Datensatz (Projektinhaber).
- Analyse ohne SNV-Daten beim Laden ablehnen, 4xx mit eigenem Fehlereintrag (Projektinhaber: UI soll es verhindern, Backend fängt den Fall ab).
- `selections: [{patient_id, analysis_id}]`, `patient_ids` entfällt (Projektinhaber).
- Eigener Fehlereintrag für fehlgeschlagenes Lesen der Analysenliste, mit Logeintrag (Projektinhaber).
- SQL zentral als Dateien unter `sql/`, wie im EZF-Backend gesammelt (Projektinhaber).

### Open

- GET statt POST für die Analysenliste (Empfehlung GET).
- Ablage der SQL-Dateien nach Vorbild EZF-Backend.
- Probenfelder, Namen von Pipeline und Referenzgenom.

## 2026-12-10 — GET bestätigt; ein Patient oder Liste

### Discussed

- Der Projektinhaber bestätigt GET und fragt, ob ein Aufruf einen Patienten oder eine Liste abfragt.
- Einzeln: passt zum Ablauf (ein Patient wird gesucht, dann seine Analysen gewählt); einfacher Query-Parameter, flache Antwort, eindeutige Fehler (ungültige ID betrifft genau diesen Aufruf). Bei Familien wenige Aufrufe (2–5), parallel möglich. Später erweiterbar.
- Liste: ein Aufruf für die ganze Familie, aber im GET wiederholte oder kommagetrennte Parameter, Antwort nach Patient gruppiert, Teilfehler (eine ungültige ID unter mehreren) brauchen eine Regel; Validierung leer und doppelt wie beim Laden.
- Empfehlung: einzeln.

### Decided

- GET für die Analysenliste (Projektinhaber).

### Open

- Siehe Kopf.

## 2026-12-10 — Ein Patient je Aufruf

### Decided

- `GET /getPatientAnalyses?patient_id=<uuid>` fragt genau einen Patienten ab; Familien rufen ihn je Patient auf (Projektinhaber, Empfehlung angenommen).

## 2026-12-10 — SQL-Ablage geklärt

### Discussed

- Der Projektinhaber wollte nur sicherstellen, dass SQL getrennt vom Code liegt und jede Abfrage einzeln prüfbar ist; das ist mit `sql/` erfüllt.

### Decided

- Neue Abfragen kommen flach in `sql/`; eine Ordnerstruktur wird überlegt, wenn es mehr Dateien werden (Projektinhaber).

## 2026-12-10 — Anzeigefelder anhand des Datenbankschemas

### Discussed

- Der Projektinhaber hat das Schema von MolgenDB gezeigt: `pipelines` (`pipeline_name`, `pipeline_version`, `pipeline_metadata`) und `reference_genomes` (`reference_genome_name`) hängen über `analyses.pipeline_id` bzw. `analyses.reference_genome_id` an der Analyse. Die Namen sind also direkt per Join lesbar.
- SNV-Daten einer Analyse: `analysis_specific_variants` (je Analyse) verweist auf `variants`; SNVs sind die Einträge mit Zeile in `simple_variants` (daneben `copy_number_variants`, `fusions`). `has_snv_data` prüft daher das Vorhandensein einer solchen Zeile, wie das Laden in `sql/snv_loaded.sql` abgrenzt.
- `analyses` hat drei Datumsfelder: `created_at`, `start_of_analysis`, `date_of_report`. Die Reihenfolge der Liste ist nach `created_at` entschieden; welches Datum angezeigt wird, ist offen.

### Decided

- Anzeigefelder wie vorgeschlagen (Projektinhaber: „passen erst mal so“), Namen aus `pipelines` und `reference_genomes`.

### Open

- Angezeigtes Datum.

## 2026-12-10 — Datum

### Decided

- Die Analysenliste liefert `created_at`, `start_of_analysis` und `date_of_report`; die Oberfläche entscheidet die Anzeige (Projektinhaber, Empfehlung angenommen: kostet nichts, Backend muss später nicht geändert werden).

## 2026-12-10 — Teilung in zwei Tasks

### Discussed

- Beide Teile zusammen passen nicht in eine Sitzung; jeder Teil ist für sich lieferbar und prüfbar.

### Decided

- Tasks angelegt (Projektinhaber): `TASK-049` (Analysenliste, zuerst) und `TASK-050` (gezieltes Laden, danach). Beide `Required for parent: Yes`; jeder hat eine Spec mit dem hier Besprochenen. Die Story-Spec bleibt die Übersicht.

### Open

- Keine auf Story-Ebene.

## 2026-12-10 — Neues Fehlerfeld im SDK betrifft alle Fehler

### Discussed

- Der Core hat `PluginEndpointError` um das optionale `display_handling` erweitert (SDK-Vertrag 12; `with_display_handling`, `severity` info|warning|error, `behavior` transient|dismissable|permanent; fehlt das Feld, gilt die Standarddarstellung der UI). Die eingebundene SDK-Revision `ee994ac` ist der aktuelle Stand von `main` und `Development` des SDK und enthält es bereits; kein Versionssprung nötig. Gefunden in `EZF-Backend` (Branch `Development`) `docs/REST_API_ARCHITECTURE.md` und `docs/DOMAIN_PLUGIN_COOKBOOK.md`, Code in `EZF-Plugin-SDK` `PluginContracts/src/ApiContract.rs`.
- Das betrifft nicht nur die neuen Fehler dieser Story, sondern die eine Abbildung `Api::error_response` (R-ERR-1) für alle Einträge. Der Projektinhaber will den Fehler neu planen und eventuell die Architekturregeln und den übrigen Code anpassen.

### Open

- Siehe Kopf.

## 2026-12-10 — Prüfung vor der Umsetzung

### Discussed

- Der Projektinhaber will mit der Story weitermachen und fragt, ob alles geklärt ist.
- TASK-051 ist abgeschlossen; R-ERR-5 steht in der Architektur. Die Werte für Schweregrad und Verhalten der vier neuen Fehler stimmen in den Specs von TASK-049 und TASK-050 mit der Vorgabe aus TASK-051 überein. Damit ist der letzte offene Punkt der Story erledigt.
- Noch offen, aber Sache des Umsetzungsplans: Namen der Antworttypen und der neuen Fehlereinträge (Begründung nach R-ERR-4).

### Decided

- Nichts Neues; der Kopf ist nachgezogen.

## 2026-12-10 — Umsetzung beider Tasks übernommen; Version

### Discussed

- TASK-049 und TASK-050 sind umgesetzt, geprüft und in `claude/sweet-cori-90tmky` übernommen; beide warten auf Bestätigung. Offen ist die Prüfung der drei SQL-Dateien gegen MolgenDB.
- Version: Vorgeschlagen war Minor (neuer Endpunkt, inkompatible Ladeanfrage).

### Decided

- Release als Patch für beide Tasks (Projektinhaber: vor dem ersten Release, das Feature wird erst aufgebaut, es bricht nichts).

## 2026-12-10 — Tasks bestätigt; Abschlusskriterien der Story geprüft

### Discussed

- Der Projektinhaber kann das SQL erst mit der UI prüfen; er bestätigt TASK-049 und TASK-050 vorab und meldet sich bei Fehlern.
- Abschlusskriterien: 1. `GET /getPatientAnalyses` mit fester Reihenfolge und allen Feldern (TASK-049). 2. `has_snv_data` entschieden, dokumentiert, gleiche Regel wie die Ladeprüfung; nur lesend. 3. Leere Liste, ungültige ID → 400. 4. `selections` lädt genau die gewählten Analysen (TASK-050). 5. Fremde Analyse, leere Auswahl, doppelte Patienten → 4xx mit Einträgen des Fehler-Enums. 6. Auto-Wahl und Warnung entfernt; Analyse ohne SNV → 400; Antwortvertrag geändert (ohne `status`) und dokumentiert. 7. `patient_ids` wird nicht mehr akzeptiert. 8. Doku, Manifest, Tests (Fake-Host, funktionaler Filtertest) aktualisiert; 555 Tests grün. Alle erfüllt; das SQL ist nicht gegen MolgenDB gelaufen.

### Decided

- TASK-049 und TASK-050 abgeschlossen (Projektinhaber). Story auf „Awaiting confirmation“.

## 2026-12-10 — Story bestätigt

### Decided

- Vom Projektinhaber bestätigt und archiviert.
