# NEW-gezielt-laden — Gezielt die gewählte Analyse laden (`POST /loadSnvData` mit `selections`)

## State

- Goal/Status: Angelegt aus der Planung von STORY-008; Spec vollständig, nicht begonnen. (2026-12-10)
- Next step: Nach NEW-analysenliste Umsetzungsplan aus der Spec erstellen und vorlegen. (2026-12-10)
- Open:
  - Wo die Prüfungen „gehört zum Patienten“ und „hat SNV-Daten“ laufen (Empfehlung: im Lade-SQL) (2026-12-10)
  - Ob `status: "not_loaded"` ohne den Fall `NO_ANALYSIS_FOUND` noch gebraucht wird (2026-12-10)
  - Namen der zwei neuen Fehlereinträge (im Umsetzungsplan) (2026-12-10)
- Decided:
  - Anfrage `selections: [{patient_id, analysis_id}]`; `patient_ids` wird nicht mehr akzeptiert (2026-12-10)
  - Analyse, die nicht zum Patienten gehört: 4xx, nichts wird veröffentlicht (2026-12-10)
  - Analyse ohne SNV-Datensatz: 4xx mit eigenem Fehlereintrag; die UI soll das verhindern, das Backend sichert ab (2026-12-10)
  - Keine automatische Wahl, keine Warnung `TEMPORARY_ANALYSIS_AUTO_SELECTION`; fehlende Analyse ist ein Fehler (2026-12-10)
  - SQL bleibt in `sql/` (2026-12-10)
- References: Spec NEW-gezielt-laden_spec.md; Notizen und Spec von STORY-008; braucht: NEW-analysenliste

State confirmed after entry 2026-12-10 — Angelegt aus der Planung von STORY-008 (7f0f3d9aade5)

## 2026-12-10 — Angelegt aus der Planung von STORY-008

### Discussed

- Der Projektinhaber hat die Teilung von STORY-008 freigegeben; das Besprochene ist in Spec und Kopf übertragen. Entscheidungswege: Notizen von STORY-008.
- Bei der Übertragung ergänzt (folgen aus dem Code): Mit expliziter Auswahl entfällt der Fall „Patient ohne Analyse“ (`200`, `not_loaded`, `NO_ANALYSIS_FOUND`); er wird zum Fehler „gehört nicht zum Patienten“. Das ändert den Antwortvertrag und muss der Oberfläche bekannt sein. Für eine fremde oder unbekannte Analyse gibt es keinen passenden Eintrag; ein neuer wird im Umsetzungsplan begründet. Der Demo-Modus lädt die Analyse, die seine Analysenliste anbietet.
- Reihenfolge nach NEW-analysenliste: technisch unabhängig, aber die Oberfläche braucht die Liste, bevor sie gezielt laden kann.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.
