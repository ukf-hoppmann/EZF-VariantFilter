# TASK-049 — Analysen eines Patienten abfragen (`GET /getPatientAnalyses`)

## State

- Goal/Status: Umgesetzt, wartet auf Bestätigung; alle Tests laufen, das SQL ist nicht gegen MolgenDB geprüft. (2026-12-10)
- Next step: Projektinhaber prüft `sql/patient_analyses.sql` manuell gegen MolgenDB und bestätigt den Task; Release nach dem Merge. Umsetzung in `claude/sweet-cori-90tmky` übernommen, Tagesbericht geschrieben. (2026-12-10)
- Open:
  - Manuelle Prüfung des SQL gegen MolgenDB (Reihenfolge, `has_snv_data`, Namen, Typ von `tumor_cell_content`) (2026-12-10)
  - Release als Patch nach dem Merge, zusammen mit TASK-050 (2026-12-10)
- Decided:
  - Umsetzungsplan freigegeben; Typen, Fehlereinträge `InvalidPatientId` und `AnalysisListFailed`, SQL-Form, Sortierung im Anwendungsfall, kein eigener Abbruch-Port (2026-12-10)
  - Die neuen Fehler bekommen `display_handling` nach der Vorgabe in der Spec von TASK-051; die Task ist Voraussetzung (2026-12-10)
  - `GET /getPatientAnalyses?patient_id=<uuid>`, genau ein Patient je Aufruf, nur lesend (2026-12-10)
  - Felder: drei Datumsfelder, Pipeline-Name und -Version, Referenzgenom-Name, Proben (`sample_id`, `sample_type`, `tissue_type`, `tumor_cell_content`), `has_snv_data` (2026-12-10)
  - `has_snv_data` = mindestens eine Variante mit Eintrag in `simple_variants` (2026-12-10)
  - Reihenfolge neueste zuerst nach `created_at`, dann `id` (2026-12-10)
  - Eigener Fehlereintrag mit Logeintrag, wenn das Lesen fehlschlägt (2026-12-10)
  - SQL als eigene Datei flach in `sql/` (2026-12-10)
  - Demo-Modus liefert eine aus der `patient_id` abgeleitete Analyse (2026-12-10)
- References: Spec TASK-049_spec.md; Notizen und Spec von STORY-008; folgt: TASK-050

State confirmed after entry 2026-12-10 — Version (eadaf2fe4ffa)

## 2026-12-10 — Angelegt aus der Planung von STORY-008

### Discussed

- Der Projektinhaber hat die Teilung von STORY-008 in zwei Tasks freigegeben und gewünscht, dass das in der Story Besprochene in die Tasks und ihre Specs übertragen wird. Die Entscheidungswege stehen in den Notizen von STORY-008 (Einträge vom 2026-12-09 und 2026-12-10).
- Bei der Übertragung ergänzt (nicht eigens besprochen, folgen aus dem Code): Der Demo-Modus (`data_source.mode = "demo"`) braucht ebenfalls eine Analysenliste, sonst bricht die Oberfläche im Demo-Betrieb; die Demo-Analyse wird aus der `patient_id` abgeleitet, damit das gezielte Laden sie findet. Ein fehlender oder ungültiger `patient_id` braucht einen 4xx-Eintrag; kein bestehender passt. Pipeline oder Referenzgenom, die fehlen, kommen als `null` statt als Fehler. Eine unbekannte, gültige Patienten-ID ergibt eine leere Liste.

### Decided

- Siehe Kopf.

### Open

- Namen der neuen Fehlereinträge und Typen im Umsetzungsplan.

## 2026-12-10 — Neues Fehlerfeld im SDK

### Discussed

- Vorgeschlagene Fehler: `invalid_patient_id` (400) und `variant_filter_analysis_list_failed` (500). Das Plugin-SDK (Vertragsversion 12, in der eingebundenen Revision `ee994ac` schon enthalten) bietet jetzt `display_handling` (`severity` info|warning|error, `behavior` transient|dismissable|permanent) als Hinweis an die UI. Der Projektinhaber will die Fehler damit neu planen, eventuell auch die Architekturregeln und den übrigen Code anpassen.

### Open

- Siehe Kopf.

## 2026-12-10 — Fehlerdarstellung geregelt

### Decided

- Neue Task TASK-051 unter STORY-006 legt Schweregrad und Verhalten für alle Fehler fest und ist Voraussetzung dieses Tasks. Die Werte für die neuen Fehler stehen dort in der Spec (Projektinhaber).

## 2026-12-10 — Umsetzungsplan freigegeben

### Discussed

- Plan in sechs Abschnitten: Typen und Fehlereinträge, Anwendungsfall und Port, Adapter (SQL, Demo), Endpunkt, Doku, Integration.
- Fehlereinträge: `InvalidPatientId` (400), weil die Meldungen von `InvalidLoadRequest` und `MissingPatientIds` vom Laden sprechen; `AnalysisListFailed` (500), weil die Meldung von `LoadFailed` falsch wäre.
- Sortierung im Anwendungsfall statt im SQL: per Unit-Test prüfbar; der Fake-Host führt kein SQL aus.
- Abbruch: `lib.rs` prüft den Token vor jeder Verarbeitung; danach folgt nur das Lesen des Parameters und der eine Datenbankaufruf. Ein eigener Abbruch-Port in `Application` wäre neue Infrastruktur für einen kurzen Aufruf.
- Datumsfelder als Text, wie geliefert; Anzeigefelder optional, damit eine unvollständige Analyse die Liste nicht abbricht.

### Decided

- Plan wie vorgelegt, ohne eigenen Abbruch-Port (Projektinhaber). Umsetzung in einer neuen Session.

## 2026-12-10 — Umgesetzt

### Discussed

- §1–§5 des Plans umgesetzt, Branch `claude/task-049-patient-analyses`; alle Abschlusskriterien 1–7 durch Tests belegt, ausgenommen die Richtigkeit des SQL.
- Abweichungen vom Plan: `Adapters` ist nach außen privat, daher gibt es keinen Unit-Test des Demo-Adapters; er wird über den Endpunkt geprüft (deterministisch, die ID ist Patienten-ID XOR Konstante: die Konstante hebt sich zwischen zwei Patienten auf). Der bestehende Test `manifest_exports_only_the_public_snv_routes` zählte 4 Endpunkte und zählt jetzt 5.
- Sortierung nach `created_at` vergleicht den Text; das passt, solange die Datenbank ISO-Zeitstempel liefert.
- Release und Tagesbericht nicht geschrieben: nach den Skills semver und daily erst nach dem Merge.

### Decided

- Siehe Kopf.

## 2026-12-10 — Prüfung der Umsetzung und Übernahme

### Discussed

- Umsetzung aus der eigenen Session geprüft: Code entspricht dem freigegebenen Plan; `cargo test` 525 grün, nachgeprüft; SQL schlüssig, aber nicht gegen MolgenDB gelaufen.
- Tagesbericht hatte zwei abgetrennte Tabellenzeilen.

### Decided

- Branch `claude/task-049-patient-analyses` in `claude/sweet-cori-90tmky` übernommen, Tagesbericht korrigiert (Projektinhaber).

### Open

- SQL gegen MolgenDB prüfen; Bestätigung durch den Projektinhaber; Release 0.15.0 nach dem Merge.

## 2026-12-10 — Version

### Decided

- Release als Patch statt Minor, zusammen mit TASK-050 (Projektinhaber; vor dem ersten Release, das Feature wird erst aufgebaut). Siehe Notizen von STORY-008.
