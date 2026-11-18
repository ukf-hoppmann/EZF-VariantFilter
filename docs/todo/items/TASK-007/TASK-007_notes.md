# TASK-007 – Notes: Explizite Analyseauswahl in UI und API bereitstellen

## State

- Goal/Status: Nicht begonnen; wartet auf die UI. Hängt unter `EPIC-001`.
- Next step: Mit dem Bau der UI klären, wie die Analyseauswahl übergeben wird (offene Fragen im Eintrag vom 2026-11-18).
- Open:
  - Eigener Endpunkt für die Analysen eines Patienten? (2026-11-18)
  - Form des Load-Requests (`selections` statt `patient_ids`)? (2026-11-18)
  - Fehler statt Fallback `analyses[0]`, wenn keine Analyse gewählt ist? (2026-11-18)
  - Umfang: UI-Teile in diesem Task oder in einem eigenen? (2026-11-18)
- Decided:
  - Task erst mit der UI angehen (2026-11-18)
  - Neuer Parent `EPIC-001`, weil `STORY-001` abgeschlossen wird (2026-11-18)
- References: `STORY-001`, `EPIC-001`, `TASK-005`

State confirmed after entry 2026-11-18 — Zurückgestellt und umgehängt (70408b341af2)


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
