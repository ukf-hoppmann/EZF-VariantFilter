# TASK-050 — Gezielt die gewählte Analyse laden (`POST /loadSnvData` mit `selections`)

## State

- Goal/Status: Umgesetzt (§1–§7), alle Abschlusskriterien geprüft; wartet auf Bestätigung des Projektinhabers. SQL nicht gegen MolgenDB gelaufen. (2026-12-10)
- Next step: Projektinhaber prüft `sql/snv_selection_check.sql` und das geänderte `sql/snv_loaded.sql` gegen MolgenDB und bestätigt; Merge, danach Release-Entscheidung (semver, Patch). (2026-12-10)
- Open:
  - SQL gegen echte MolgenDB prüfen (Prüfabfrage und Ladeabfrage mit Paaren). (2026-12-10)
  - Release (Patch, zusammen mit TASK-049) erst nach dem Merge laut Skill semver; nicht erfolgt. (2026-12-10)
- Decided:
  - Umsetzungsplan freigegeben: Abbruch-Port, `check` am Port `SnvLoadSource`, Pflicht-`analysis_id`, Vorrang `AnalysisNotOfPatient` bei mehreren Fehlern; Einzelheiten in der Spec (2026-12-10)
  - Version: Patch, weil vor dem ersten Release; gilt auch für TASK-049 (2026-12-10)
  - Letzte Abbruchprüfung direkt vor `cache.publish` in `publish_loaded`, nach dem Aufbau von Datensatz und Nachschlagedaten (2026-12-10)
  - Anfrage `selections: [{patient_id, analysis_id}]`; `patient_ids` wird nicht mehr akzeptiert (2026-12-10)
  - Analyse, die nicht zum Patienten gehört: 400 `analysis_not_of_patient`, warning/dismissable; nichts wird veröffentlicht (2026-12-10)
  - Analyse ohne SNV-Datensatz: 400 `analysis_without_snv_data`, warning/transient; die UI soll das verhindern, das Backend sichert ab (2026-12-10)
  - Keine automatische Wahl, keine Warnung `TEMPORARY_ANALYSIS_AUTO_SELECTION`; fehlende Analyse ist ein Fehler (2026-12-10)
  - SQL bleibt in `sql/`; Prüfungen in eigener Datei `sql/snv_selection_check.sql` vor dem Laden (2026-12-10)
  - Feld `status` entfällt aus der Ladeantwort samt `not_loaded` und `NO_ANALYSIS_FOUND`; die UI wird angepasst (2026-12-10)
- References: Spec TASK-050_spec.md; Notizen und Spec von STORY-008; braucht: TASK-049

State confirmed after entry 2026-12-10 — Prüfung der Umsetzung, Abbruch verschoben, Übernahme (f53bfe6f66d0)

## 2026-12-10 — Angelegt aus der Planung von STORY-008

### Discussed

- Der Projektinhaber hat die Teilung von STORY-008 freigegeben; das Besprochene ist in Spec und Kopf übertragen. Entscheidungswege: Notizen von STORY-008.
- Bei der Übertragung ergänzt (folgen aus dem Code): Mit expliziter Auswahl entfällt der Fall „Patient ohne Analyse“ (`200`, `not_loaded`, `NO_ANALYSIS_FOUND`); er wird zum Fehler „gehört nicht zum Patienten“. Das ändert den Antwortvertrag und muss der Oberfläche bekannt sein. Für eine fremde oder unbekannte Analyse gibt es keinen passenden Eintrag; ein neuer wird im Umsetzungsplan begründet. Der Demo-Modus lädt die Analyse, die seine Analysenliste anbietet.
- Reihenfolge nach TASK-049: technisch unabhängig, aber die Oberfläche braucht die Liste, bevor sie gezielt laden kann.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-12-10 — Prüfungen im Lade-SQL, Feld `status` entfällt; neues Fehlerfeld im SDK

### Discussed

- Wo prüfen: (a) im selben Datenbankaufruf wie das Laden: eine Abfrage, die Prüfung kann nicht vom Geladenen abweichen; (b) vorher eine eigene kleine Abfrage: zwei Aufrufe, Lade-SQL einfacher. Zeitlich kaum Unterschied: die Prüfabfrage betrifft nur wenige Analysen über Indizes, das Laden der Varianten dominiert; (b) kostet einen zusätzlichen Hin- und Rückweg zur Datenbank (Millisekunden). Der Projektinhaber ist „für die einfache Query“; ob damit (a) oder (b) gemeint ist, wird nachgefragt.
- `status`: Nach der Umstellung gibt es keinen Fall `not_loaded` mehr. Optionen: Feld behalten mit immer `loaded` oder Feld entfernen. Der Projektinhaber entfernt es und passt die UI an. Damit sind `load_id` und `generation` immer gesetzt.
- Das Plugin-SDK (Vertragsversion 12, bereits in der eingebundenen Revision `ee994ac`) hat `PluginEndpointError::with_display_handling(PluginEndpointDisplayHandling { severity: info|warning|error, behavior: transient|dismissable|permanent })`, optional, nur ein Hinweis an die UI. Die Fehler dieses Tasks werden mit diesem Feld neu geplant.

### Decided

- Feld `status` entfällt samt `not_loaded` und `NO_ANALYSIS_FOUND` (Projektinhaber).

### Open

- Siehe Kopf.

## 2026-12-10 — Eigene Prüfabfrage vor dem Laden

### Decided

- Variante (b): eine eigene, kleine Prüfabfrage vor dem Laden (Projektinhaber). Grund: jede Abfrage hat einen kleineren Auftrag und bleibt einfacher; zeitlich kaum ein Unterschied. Verworfen: Prüfung im Lade-SQL (eine Abfrage weniger, aber das Lade-SQL wird länger).

## 2026-12-10 — Fehlerdarstellung geregelt

### Decided

- Neue Task TASK-051 unter STORY-006 legt Schweregrad und Verhalten für alle Fehler fest und ist Voraussetzung dieses Tasks. Die Werte für die neuen Fehler stehen dort in der Spec (Projektinhaber).

## 2026-12-10 — Fehlerdarstellung übernommen

### Discussed

- TASK-051 ist abgeschlossen. Die Tabelle „Fehlerdarstellung“ in der Spec entspricht der Vorgabe dort (Analyse gehört nicht zum Patienten: warning/dismissable; Analyse ohne SNV-Daten: warning/transient); R-ERR-5 erlaubt `warning` mit `dismissable`.

### Decided

- Die Neuplanung der Fehler ist damit erledigt; offen bleiben nur Namen und Meldungen für den Umsetzungsplan.

## 2026-12-10 — Umsetzungsplan freigegeben

### Discussed

- Plan in sieben Abschnitten: Abbruch-Port, gewählte Analysen laden, Antwort ohne `status`, Fehlereinträge, Prüfabfrage, Doku, Integration.
- Abbruch: anders als bei TASK-049 ein eigener Port, weil das Laden lang ist und zwei Datenbankaufrufe hat; heute prüft nur `lib.rs` am Anfang.
- Mehrere fehlerhafte Paare: eine fremde Analyse wiegt schwerer (falscher Zustand der UI) als eine ohne SNV-Daten.
- Version: Die Ladeanfrage ändert sich inkompatibel; empfohlen war Minor.

### Decided

- Plan wie vorgelegt (Projektinhaber). Version abweichend als Patch: vor dem Release, das Feature wird erst aufgebaut, es bricht nichts.
- Umsetzung in einer neuen Session.

## 2026-12-10 — Umsetzung abgeschlossen

### Discussed

- §2 und §3 wurden in einem Schritt umgesetzt: `AnalysisSelection.analysis_id: Uuid` lässt sich nicht ohne den Wegfall des Not-loaded-Zweigs kompilieren; Reihenfolge und Inhalt des Plans sind sonst eingehalten (Commits je Abschnitt, §2+§3 gemeinsam).
- `tests/implementation/integration/demo_data_source.rs` war in `Cargo.toml` nicht registriert und lief bisher nie; jetzt registriert (`demo_data_source`), die Tests an die neue Anfrage angepasst, ein Test „angebotene Analyse wird geladen“ ergänzt.
- Der Fake-Host erkennt die Prüfabfrage am SQL-Text; `load_patients` nimmt die Analyse je Patient aus den `selections` des gesetzten Payloads (sonst die Fixture-Analyse), so bleiben die Familientests unverändert.
- Der Checkout der Session war losgelöst (detached HEAD von `claude/sweet-cori-90tmky`); der Branch `claude/task-050-selected-analysis-load` wurde auf dem Stand der Commits angelegt.

### Decided

- Prüfung der Abschlusskriterien: 1 (Form, `patient_ids` → 400 `invalid_snv_request`): `load_endpoint_errors.rs`. 2 (genau die gewählten Analysen, Antwort und Zustand): `load.rs`, `state_endpoint.rs`, `demo_data_source.rs`. 3 und 4 (4xx, nichts veröffentlicht, vorheriger Datensatz bleibt): `selection_check_endpoint.rs`, `load.rs`. 5 (leer/doppelt): `load.rs`, `load_endpoint_errors.rs`. 6 (Auto-Wahl, Warnungen, `status` weg): `load.rs`, `state_endpoint.rs`, `snv_loader.rs`. 7 (Demo): `demo_data_source.rs`. 8 (Doku, Manifest, Tests): `cargo test` 554 bestanden, 0 fehlgeschlagen; funktionaler Filtertest grün.
- Nicht geprüft: SQL gegen MolgenDB.

## 2026-12-10 — Prüfung der Umsetzung, Abbruch verschoben, Übernahme

### Discussed

- Umsetzung aus der eigenen Session geprüft: entspricht dem Plan; `cargo test` 554 grün nachgeprüft, Build ohne Warnungen.
- Die GUID-Schreibweise (SQL Server liefert Großbuchstaben) ist unkritisch: Prüfergebnisse und Paare werden als `Uuid`-Werte verglichen.
- Lücke: Die letzte Abbruchprüfung lag direkt nach dem Lesen; Normalisieren, Datensatz- und Nachschlagedatenaufbau liefen danach ohne Prüfung, ein Abbruch dort hätte trotzdem veröffentlicht.

### Decided

- Branch `claude/task-050-selected-analysis-load` in `claude/sweet-cori-90tmky` übernommen (Projektinhaber).
- Abbruchprüfung zusätzlich in `publish_loaded` direkt vor `cache.publish`; die Prüfung nach dem Lesen bleibt. Test `a_cancellation_while_the_dataset_is_built_publishes_nothing`; 555 Tests grün.
- Version: Patch für TASK-049 und TASK-050 zusammen (Projektinhaber).
