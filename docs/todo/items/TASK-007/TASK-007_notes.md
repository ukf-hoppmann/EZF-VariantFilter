# TASK-007 — Explizite Analyseauswahl in UI und API bereitstellen

## State

- Goal/Status: Nicht begonnen; wartet auf die UI. Hängt unter dem Epic `EPIC-004` (Arbeiten, die auf die UI warten).
- Next step: Mit dem Bau der UI klären, wie die Analyseauswahl übergeben wird (offene Fragen im Eintrag vom 2026-11-18).
- Open:
  - Eigener Endpunkt für die Analysen eines Patienten? (2026-11-18)
  - Form des Load-Requests (`selections` statt `patient_ids`)? (2026-11-18)
  - Fehler statt Fallback `analyses[0]`, wenn keine Analyse gewählt ist? (2026-11-18)
  - Umfang: UI-Teile in diesem Task oder in einem eigenen? (2026-11-18)
- Decided:
  - Task erst mit der UI angehen (2026-11-18)
  - Bis zur expliziten Auswahl bleibt die automatische, nimmt die neueste nach `created_at` (`NEW-newest-analysis`); der Warnungstext bleibt als Erinnerung (2026-11-26)
  - Die explizite Auswahl wird vor dem Livegang gebaut (2026-11-26)
  - Parent ist das Epic `EPIC-004` für Arbeiten nach dem Bau der UI; vorher `EPIC-001`, davor `STORY-001` (2026-11-18)
- References: `EPIC-004`, `TASK-005`, `TASK-041`, `NEW-newest-analysis`

State confirmed after entry 2026-11-26 — Neueste Analyse, eigener Task (1b3b65514cca)

## 2026-07-29 — Abgrenzung

### Discussed
Die erste SNV-Load-API erhält nur Patienten-IDs, weil die UI Analysen noch
nicht kennt. Sie wählt deshalb technisch stabil `analyses[0]` und weist
diesen Workaround einschließlich der gewählten Analyse-ID in jeder
erfolgreichen Antwort aus (`TASK-001`).

### Decided
Dieses Item ersetzt den Workaround später durch eine bewusste Auswahl: UI
ruft verfügbare Analysen eines Patienten ab, übermittelt Patient und Analyse
gemeinsam; das Backend weist Analysen zurück, die nicht über
`samples → sequences → seq_ana_maps` zum Patienten gehören.

### Open
Noch nicht begonnen.

## 2026-09-25 — Erneute Codeprüfung

### Discussed
Ob der Workaround im aktuellen Code noch aktiv ist.

### Decided
Bestätigt: `Application/load.rs::selection_warnings()` gibt weiterhin
`SnvLoadWarningCode::TemporaryAnalysisAutoSelection` aus; `LoadRequest`
(`Api/mod.rs`) enthält weiterhin nur `patient_ids: Vec<Uuid>`, keine
Analyse-Auswahl.

### Open
Keine neuen.

## 2026-11-18 — Zurückgestellt und umgehängt

### Discussed
Stand im Code: `LoadRequest` nimmt nur `patient_ids`; die erste Analyse wählt
das SQL (`sql/snv_loaded.sql`); `selection_warnings` meldet
`TemporaryAnalysisAutoSelection`. Offene Fragen für den Umbau: eigener
Endpunkt für die Analysen eines Patienten (empfohlen, kapselt
`samples → sequences → seq_ana_maps` serverseitig); Request als
`selections: [{patient_id, analysis_id}]`; fehlende Auswahl als Fehler statt
Fallback; die UI-Teile der Kriterien liegen außerhalb dieses Repos.

### Decided
Der Owner stellt den Task zurück, bis die UI gebaut wird. Er hängt künftig
direkt unter `EPIC-001` (bisher `STORY-001`), damit `STORY-001` abgeschlossen
werden kann. Optional bleibt er (`Required for parent: No`).

### Open
Die vier Fragen im State-Kopf.

## 2026-11-18 — Umhängen unter das UI-Epic

### Discussed
Der Owner will ein Epic für alles, was erst nach dem Bau der UI angegangen wird, und die bestehenden UI-abhängigen Einträge dort sammeln.

### Decided
`TASK-007` hängt unter dem neuen Epic `EPIC-004` (bisher `EPIC-001`), weiterhin optional (`Required for parent: No`). `TASK-033` zieht ebenfalls dorthin.

### Open
Die vier Fragen im State-Kopf.

## 2026-11-26 — Die automatische Auswahl ist faktisch zufällig

### Discussed

- Befund aus der Prüfung zu `TASK-041`: Das Lade-SQL wählt je Patient `TOP (1) … ORDER BY a.id`. Die Analyse-IDs sind zufällige GUIDs (`NEWID()`), also ist die gewählte Analyse weder die älteste noch die neueste, sondern faktisch zufällig. Hat ein Patient mehrere Analysen (erneuter Upload mit anderer Analyse-Datei), ist nicht vorhersagbar, welche geladen wird.
- Die Warnung `TemporaryAnalysisAutoSelection` (`Application/load.rs::selection_warnings`) existiert schon, sagt aber „automatisch analyses[0] … ausgewählt“; das klingt nach „die erste“ und verschweigt, dass die Wahl zufällig ist.
- Projektinhaber: Das ist in Ordnung, wird ohnehin mit der expliziten Auswahl nachgebessert; es soll aber ein Warnhinweis kommen, dass eine zufällige Analyse genommen wird.
- Nebenbefund außerhalb dieses Repos: Im Upload-Repo verknüpft `get_latest_analysis_for_patient` Analyse und Patient nicht und liefert die älteste Analyse über alle Patienten; `result[0][0]` würde bei leerem Ergebnis einen Fehler werfen.

### Decided

- Bis zur expliziten Auswahl bleibt die automatische Auswahl; die Warnung muss sagen, dass die Analyse zufällig gewählt wurde (Projektinhaber).

### Open

- Ob der Text der Warnung jetzt schon angepasst wird (kleine Änderung, eigener Schritt) oder erst mit diesem Task; ob die Auswahl bis dahin auf `created_at` oder `start_of_analysis` umgestellt wird, um sie wenigstens vorhersagbar zu machen.

## 2026-11-26 — Auswahl nach created_at statt nach GUID

### Discussed

- Der Warnungstext bleibt wie er ist; er dient dem Projektinhaber als Erinnerung, die explizite Auswahl vor dem Livegang zu bauen.
- Statt des Textes wird die automatische Auswahl vorhersagbar gemacht: Das Lade-SQL sortiert nach `analyses.created_at` statt nach `analyses.id`.

### Decided

- Warnungstext bleibt; die automatische Auswahl sortiert nach `created_at` (Projektinhaber).
- Die explizite Auswahl wird vor dem Livegang gebaut (Projektinhaber).

### Open

- Richtung: neueste oder älteste Analyse; Gleichstand bei gleichem `created_at` über `id` auflösen.

## 2026-11-26 — Neueste Analyse, eigener Task

### Discussed

- Projektinhaber: die neueste Analyse nach `created_at` nehmen. Die Umstellung kommt in einen eigenen kleinen Task (`NEW-newest-analysis`), weil dieser Task auf die UI wartet.

### Decided

- Automatische Auswahl = neueste nach `created_at`, Gleichstand nach `id`; umgesetzt in `NEW-newest-analysis` (Projektinhaber).

### Open

- Keine neuen.
