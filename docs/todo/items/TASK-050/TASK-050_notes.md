# TASK-050 — Gezielt die gewählte Analyse laden (`POST /loadSnvData` mit `selections`)

## State

- Goal/Status: Angelegt aus der Planung von STORY-008; Spec vollständig, nicht begonnen. (2026-12-10)
- Next step: Nach TASK-049 Umsetzungsplan aus der Spec erstellen und vorlegen. (2026-12-10)
- Open:
  - Namen und Meldungen der zwei neuen Fehlereinträge mit Begründung nach R-ERR-4 (im Umsetzungsplan); Schweregrad und Verhalten stehen fest (2026-12-10)
- Decided:
  - Die neuen Fehler bekommen `display_handling` nach der Vorgabe in der Spec von TASK-051; die Task ist Voraussetzung (2026-12-10)
  - Anfrage `selections: [{patient_id, analysis_id}]`; `patient_ids` wird nicht mehr akzeptiert (2026-12-10)
  - Analyse, die nicht zum Patienten gehört: 4xx, nichts wird veröffentlicht (2026-12-10)
  - Analyse ohne SNV-Datensatz: 4xx mit eigenem Fehlereintrag; die UI soll das verhindern, das Backend sichert ab (2026-12-10)
  - Keine automatische Wahl, keine Warnung `TEMPORARY_ANALYSIS_AUTO_SELECTION`; fehlende Analyse ist ein Fehler (2026-12-10)
  - SQL bleibt in `sql/` (2026-12-10)
  - Prüfungen „gehört zum Patienten“ und „hat SNV-Daten“ in einer eigenen, kleinen Prüfabfrage (eigene Datei in `sql/`) vor dem Laden (2026-12-10)
  - Feld `status` entfällt aus der Ladeantwort samt `not_loaded` und `NO_ANALYSIS_FOUND`; die UI wird angepasst (2026-12-10)
- References: Spec TASK-050_spec.md; Notizen und Spec von STORY-008; braucht: TASK-049

State confirmed after entry 2026-12-10 — Fehlerdarstellung übernommen (3940d6183146)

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
