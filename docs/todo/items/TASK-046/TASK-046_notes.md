# TASK-046 — Ladefehler, wenn eine Analyse mehreren Patienten gehört

## State

- Goal/Status: Abgeschlossen; vom Projektinhaber am 2026-11-27 bestätigt. (2026-11-27)
- Next step: Keiner; `TASK-045` kann beginnen. (2026-11-27)
- Open: Nichts offen. (2026-11-27)
- Decided:
  - Option (b): Geprüft werden nur die Daten, die tatsächlich geladen werden (der Satz für den Cache); `sql/snv_loaded.sql` bleibt unverändert, es werden keine zusätzlichen Patienten geladen (Projektinhaber) (2026-11-27)
  - Name des Fehlerschlüssels: `SnvModelError::AnalysisSharedByPatients` (Projektinhaber); er erscheint wie die übrigen Modellfehler als Text in `LoadFailed` (500 `variant_filter_load_failed`, R-ERR-4: kein neuer Eintrag in `VariantFilterError`) (2026-11-27)
  - Die Prüfabfragen werden nicht auf der Prod-DB ausgeführt; die Prod-DB wird nicht angefasst (Projektinhaber) (2026-11-27)
  - `TASK-045` hängt von diesem Task ab (Abhängigkeit dort gesetzt); `TASK-042` mittelbar über `TASK-045` (2026-11-27)
  - Eine Analyse gehört genau einem Patienten; gilt als gesichert, weil Daten nur über die Upload-API kommen (2026-11-26)
  - Kommt beim Laden trotzdem eine geteilte Analyse vor, ist das ein Fehler an die UI; es werden keine Daten ausgeliefert, nichts wird still hingenommen (2026-11-26)
- References: TASK-041 (Einträge 2026-11-26); STORY-011 (Kriterium 4); MEMO-003; STORY-009; TASK-045 (gleicher Ladefehlerpfad)

State confirmed after entry 2026-11-27 — Bestätigung (e267315d8070)

## 2026-11-26 — Übernahme aus der Besprechung zu TASK-041

### Discussed

- Hintergrund: Der Patient eines Vorkommens ergibt sich nur über Analyse → `seq_ana_maps` → Sequenz → Probe → Patient. `seq_ana_maps` ist n:m; eine Analyse könnte Sequenzen mehrerer Patienten bündeln (z. B. Trio). Dann gehörte ein Vorkommen mehreren Patienten und hätte nur eine Zygosität für alle; Vererbungsfilter würden falsch rechnen.
- Prüfung (lokale AI, Upload-Repo und Dev-DB, nur lesend): Die Upload-API legt je Upload genau einen Patienten mit einer neuen Analyse an; Proben und Sequenzen werden nur unter diesem Patienten gesucht oder angelegt, `samples.sample_id`, `sequences.sequence_name` und `sequences.file_id` sind global eindeutig. Die DB erzwingt die Annahme nicht (keine Trigger, keine passenden Checks); Daten per direktem SQL könnten sie verletzen. Der echte Bestand ist nicht abgefragt; die Dev-DB ist bis auf 25 Patienten leer.
- Heute: `Dataset::try_from_raw_data` (`Domain/Dataset.rs`) baut `patients_by_analysis` und ordnet ein Vorkommen still jedem Patienten der Analyse zu. Ohne Patient gibt es schon den Fehler `AnalysisWithoutPatient` (`Domain/Error.rs`).
- Optionen: (a) nichts tun; (b) Warnung in der Lade-Antwort; (c) Ladefehler. Empfehlung und Entscheidung: (c).
- Analysen ohne Patient (Upload ohne Sequenzen, Patient per SQL gelöscht) sind für uns harmlos: Das Lade-SQL wählt Analysen nur über `seq_ana_maps` eines angefragten Patienten aus.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-11-26 — Prüfabfragen für den echten Bestand

### Discussed

- Damit die Prüfung auf Prod wiederholt werden kann, die Abfragen aus der Besprechung (T-SQL, nur lesend; auf der Dev-DB ohne Daten):

```sql
-- 1. Analysen mit mehr als einem Patienten
SELECT sam.analysis_id, COUNT(DISTINCT s.patient_id) AS patient_count
FROM seq_ana_maps sam
JOIN sequences seq ON seq.id = sam.sequence_id
JOIN samples   s   ON s.id   = seq.sample_id
GROUP BY sam.analysis_id
HAVING COUNT(DISTINCT s.patient_id) > 1;

-- 2. Vorkommen an solchen Analysen
WITH shared AS (
    SELECT sam.analysis_id
    FROM seq_ana_maps sam
    JOIN sequences seq ON seq.id = sam.sequence_id
    JOIN samples   s   ON s.id   = seq.sample_id
    GROUP BY sam.analysis_id
    HAVING COUNT(DISTINCT s.patient_id) > 1
)
SELECT asv.analysis_id, COUNT(*) AS occurrences
FROM analysis_specific_variants asv
JOIN shared ON shared.analysis_id = asv.analysis_id
GROUP BY asv.analysis_id;

-- 3. Zygositäts-Einträge je Vorkommen in geteilten Analysen (korrigierte Fassung, findet auch 0)
WITH shared AS ( /* wie in 2. */
    SELECT sam.analysis_id
    FROM seq_ana_maps sam
    JOIN sequences seq ON seq.id = sam.sequence_id
    JOIN samples   s   ON s.id   = seq.sample_id
    GROUP BY sam.analysis_id
    HAVING COUNT(DISTINCT s.patient_id) > 1
)
SELECT asv.id,
       SUM(CASE WHEN ann.annotation_name = 'zygosity' THEN 1 ELSE 0 END) AS zygosity_entries
FROM analysis_specific_variants asv
JOIN shared ON shared.analysis_id = asv.analysis_id
LEFT JOIN annotation_maps am ON am.analysis_specific_variant_id = asv.id
LEFT JOIN annotations ann    ON ann.id = am.annotation_id
GROUP BY asv.id
HAVING SUM(CASE WHEN ann.annotation_name = 'zygosity' THEN 1 ELSE 0 END) <> 1;

-- 4. Analysen je Patient
SELECT s.patient_id, COUNT(DISTINCT sam.analysis_id) AS analyses
FROM samples s
JOIN sequences seq    ON seq.sample_id = s.id
JOIN seq_ana_maps sam ON sam.sequence_id = seq.id
GROUP BY s.patient_id
ORDER BY analyses DESC;

-- 5. Analysen ohne Patient
SELECT a.id FROM analyses a
WHERE NOT EXISTS (SELECT 1 FROM seq_ana_maps sam WHERE sam.analysis_id = a.id);
```

### Decided

- Keine neuen Entscheidungen.

### Open

- Abfragen auf Prod ausführen (Projektinhaber; optional, die Annahme gilt als gesichert).

## 2026-11-27 — Vollständigkeit geprüft

### Discussed

- Abgleich mit den Notizen von `TASK-041` und `STORY-009`: Alles, was dort zu geteilten Analysen entschieden wurde, steht hier (Entscheidung, Hintergrund, Prüfabfragen, Analysen ohne Patient sind harmlos). Ziel und Kriterien decken es ab; eine Spec braucht der Task nicht.
- Ergänzt im Kopf: der Hinweis, dass `TASK-045` (Datenfehler: zwei Werte gleichen Namens an einem Vorkommen) denselben Ladefehlerpfad nutzt, und der Hinweis auf R-ERR-4 für den neuen Schlüssel.
- Warum der Task vor `TASK-045` und `TASK-042` kommen sollte: Die Zeile je Variante mit `specific_of` je (Patient, Variante) ist nur eindeutig, wenn ein Vorkommen genau einem Patienten gehört.

### Decided

- Keine neuen Entscheidungen.

### Open

- Ob `TASK-045` und `TASK-042` von diesem Task abhängen sollen (Änderung der Abhängigkeiten braucht die Freigabe des Projektinhabers).

## 2026-11-27 — Abhängigkeit gesetzt

### Discussed

- Der Projektinhaber lässt `TASK-045` von diesem Task abhängen. `TASK-042` bleibt unverändert und hängt mittelbar über `TASK-045` daran.

### Decided

- Abhängigkeit in `TASK-045` gesetzt (Projektinhaber).

### Open

- Open from 2026-11-27 (Abhängigkeit zu diesem Task) resolved: gesetzt.

## 2026-11-27 — Keine Prüfabfragen auf Prod

### Discussed

- Der Projektinhaber will die Prod-DB nicht anfassen, auch nicht lesend. Folge: Ob im Bestand schon geteilte Analysen liegen, bleibt ungeprüft. Der Ladefehler macht eine solche Analyse dann beim Laden sichtbar.

### Decided

- Prüfabfragen auf Prod entfallen (Projektinhaber). Die Abfragen aus dem Eintrag vom 2026-11-26 bleiben als Referenz stehen.

### Open

- Open from 2026-11-26 (Prüfabfragen auf Prod) resolved: entfallen.

## 2026-11-27 — Name des Schlüssels; Lücke im Lade-SQL

### Discussed

- Name `AnalysisSharedByPatients` vom Projektinhaber bestätigt. Er ist ein Eintrag von `SnvModelError`, nicht von `VariantFilterError`; Status und Code bleiben die von `LoadFailed`, weil der Aufrufer dieselbe Antwort braucht (R-ERR-4).
- Beim Planen im Code gefunden: `sql/snv_loaded.sql` schränkt `samples`, `sequences` und `seq_ana_maps` auf (angefragter Patient, gewählte Analyse) ein. Wird nur ein Patient einer geteilten Analyse angefragt, sieht `try_from_raw_data` den zweiten nie. Optionen: (a) SQL lädt alle Patienten der gewählten Analysen (Empfehlung; bei normalen Daten identisch, nur bei geteilten Analysen mehr Zeilen, die nie veröffentlicht werden); (b) nur die Prüfung in `try_from_raw_data` (fängt nur den Fall, dass beide Patienten angefragt sind); (c) zusätzliche Abfrage für geteilte Analysen (neues Feld im Rohdaten-Typ, größerer Eingriff).

### Decided

- Name festgelegt, siehe oben.

### Open

- Lücke im Lade-SQL: Option (a), (b) oder (c).

## 2026-11-27 — Entscheidung zur Lücke im Lade-SQL

### Discussed

- Ziel der Prüfung ist nur, dass der Satz, der in den Cache kommt, widerspruchsfrei ist. Fragt eine Anfrage nur einen Patienten einer geteilten Analyse an, ist der Cache in sich stimmig; ein Konflikt entsteht erst, wenn beide Patienten im Satz stehen. Option (a) hätte Patienten nur zum Prüfen geladen.

### Decided

- Option (b): Prüfung nur in `Dataset::try_from_raw_data` auf den geladenen Daten; SQL unverändert (Projektinhaber).

### Open

- Open from 2026-11-27 (Lücke im Lade-SQL) resolved: Option (b).

## 2026-11-27 — Umsetzung

### Discussed

- Umgesetzt nach dem Plan: neuer Eintrag `AnalysisSharedByPatients { analysis_id, patient_ids }` in `SnvModelError` (als Text in `LoadFailed`, 500); Prüfung in `Dataset::try_from_raw_data` über alle Analysen der geladenen Daten, auch ohne Vorkommen; bei mehreren Treffern die kleinste Analyse-ID.
- Das Testfixture in `snv_raw_data.rs` baute selbst eine geteilte Analyse; es nutzt jetzt je Patient eine eigene. Neue Tests: Fehler mit Analyse und Patienten, geteilte Analyse ohne Vorkommen, Ladepfad ohne Cache-Eintrag (`load.rs`).
- Doku: `error-handling.md`, `snv-load.md`, `techdocs/interfaces.md`. Das SQL bleibt unverändert (Option (b)); eine geteilte Analyse fällt nur auf, wenn ihre Patienten in derselben Anfrage stehen.

### Decided

- Keine neuen Entscheidungen.

### Open

- Nichts offen.

## 2026-11-27 — Bestätigung

### Discussed

- Der Projektinhaber bestätigt den Task als abgeschlossen.

### Decided

- Task `Completed` und nach `archive.md` verschoben (Projektinhaber).

### Open

- Nichts offen.
