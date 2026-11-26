# NEW-newest-analysis — Automatische Analyseauswahl: die neueste nach `created_at`

## State

- Goal/Status: Angelegt aus der Besprechung zu `TASK-007`/`TASK-041`; Regel entschieden. Noch nicht begonnen. (2026-11-26)
- Next step: `sql/snv_loaded.sql` umstellen (`ORDER BY a.created_at DESC, a.id`), Test mit zwei Analysen eines Patienten, Doku. (2026-11-26)
- Open:
  - Keine. (2026-11-26)
- Decided:
  - Bis zur expliziten Auswahl (`TASK-007`, vor dem Livegang) wird die neueste Analyse nach `created_at` gewählt, bei Gleichstand nach `id` (2026-11-26)
  - Der Warnungstext `TemporaryAnalysisAutoSelection` bleibt unverändert; er erinnert den Projektinhaber daran, die explizite Auswahl zu bauen (2026-11-26)
- References: TASK-007 (Einträge 2026-11-26); TASK-041; MEMO-003

State confirmed after entry 2026-11-26 — Übernahme aus der Besprechung zu TASK-007 (1caff3da17d1)

## 2026-11-26 — Übernahme aus der Besprechung zu TASK-007

### Discussed

- Befund: Das Lade-SQL wählt je Patient `TOP (1) … ORDER BY a.id`. Die Analyse-IDs sind zufällige GUIDs (`NEWID()`); die Wahl ist also faktisch zufällig. Ein Patient kann mehrere Analysen haben (erneuter Upload mit anderer Analyse-Datei).
- Optionen: den Warnungstext auf „zufällig“ ändern, oder die Auswahl vorhersagbar machen. Projektinhaber: lieber nach `created_at` sortieren; der Text bleibt.
- Richtung: die neueste, weil ein erneuter Upload meist die korrigierte Fassung ist (Projektinhaber).
- Eigener Task, weil `TASK-007` auf die UI wartet.
- Nebenbefund außerhalb dieses Repos: Im Upload-Repo verknüpft `get_latest_analysis_for_patient` Analyse und Patient nicht.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.
