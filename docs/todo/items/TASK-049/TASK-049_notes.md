# TASK-049 — Analysen eines Patienten abfragen (`GET /getPatientAnalyses`)

## State

- Goal/Status: Angelegt aus der Planung von STORY-008; Spec vollständig, nicht begonnen. (2026-12-10)
- Next step: Umsetzungsplan aus der Spec erstellen und dem Projektinhaber vorlegen. (2026-12-10)
- Open:
  - Namen der Antworttypen (im Umsetzungsplan) (2026-12-10)
- Decided:
  - Die neuen Fehler bekommen `display_handling` nach der Vorgabe in der Spec von NEW-display-handling; die Task ist Voraussetzung (2026-12-10)
  - `GET /getPatientAnalyses?patient_id=<uuid>`, genau ein Patient je Aufruf, nur lesend (2026-12-10)
  - Felder: drei Datumsfelder, Pipeline-Name und -Version, Referenzgenom-Name, Proben (`sample_id`, `sample_type`, `tissue_type`, `tumor_cell_content`), `has_snv_data` (2026-12-10)
  - `has_snv_data` = mindestens eine Variante mit Eintrag in `simple_variants` (2026-12-10)
  - Reihenfolge neueste zuerst nach `created_at`, dann `id` (2026-12-10)
  - Eigener Fehlereintrag mit Logeintrag, wenn das Lesen fehlschlägt (2026-12-10)
  - SQL als eigene Datei flach in `sql/` (2026-12-10)
  - Demo-Modus liefert eine aus der `patient_id` abgeleitete Analyse (2026-12-10)
- References: Spec TASK-049_spec.md; Notizen und Spec von STORY-008; folgt: TASK-050

State confirmed after entry 2026-12-10 — Fehlerdarstellung geregelt (87efa9605349)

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

- Neue Task NEW-display-handling unter STORY-006 legt Schweregrad und Verhalten für alle Fehler fest und ist Voraussetzung dieses Tasks. Die Werte für die neuen Fehler stehen dort in der Spec (Projektinhaber).
