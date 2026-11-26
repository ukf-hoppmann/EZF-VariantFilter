# NEW-shared-analysis-error — Ladefehler, wenn eine Analyse mehreren Patienten gehört

## State

- Goal/Status: Angelegt aus der Besprechung zu `TASK-041`; Verhalten entschieden (Fehler an die UI, keine Daten). Noch nicht begonnen. (2026-11-26)
- Next step: Fehlerschlüssel und Text festlegen, dann umsetzen; die Prüfung gehört in `Dataset::try_from_raw_data`, wo `patients_by_analysis` schon gebaut wird. (2026-11-26)
- Open:
  - Name des Fehlerschlüssels und HTTP-Status (Vorschlag: Datenfehler wie die übrigen Modellfehler, etwa neben `AnalysisWithoutPatient`) (2026-11-26)
- Decided:
  - Eine Analyse gehört genau einem Patienten; gilt als gesichert, weil Daten nur über die Upload-API kommen (2026-11-26)
  - Kommt beim Laden trotzdem eine geteilte Analyse vor, ist das ein Fehler an die UI; es werden keine Daten ausgeliefert, nichts wird still hingenommen (2026-11-26)
- References: TASK-041 (Einträge 2026-11-26); STORY-011 (Kriterium 4); MEMO-003; STORY-009

State confirmed after entry 2026-11-26 — Übernahme aus der Besprechung zu TASK-041 (b154af86dabc)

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
