# TASK-047 — Automatische Analyseauswahl: die neueste nach `created_at`

## State

- Goal/Status: Zurückgewiesen; ersetzt durch `STORY-008`. (2026-12-10)
- Next step: Keiner; der Eintrag ist abgeschlossen. (2026-12-10)
- Open:
  - Keine. (2026-12-10)
- Decided:
  - Zurückgewiesen, ersetzt durch `STORY-008`; relevante Inhalte dorthin übertragen (2026-12-10)
- References: `STORY-008` (Notizen vom 2026-12-10, Spec)

State confirmed after entry 2026-12-10 — Zurückgewiesen, ersetzt durch STORY-008 (5d1267cbbe38)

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

## 2026-12-10 — Zurückgewiesen, ersetzt durch STORY-008

### Discussed

- `STORY-008` wurde zum zweistufigen Laden mit Analysenliste und gezieltem Laden umgebaut und deckt diesen Eintrag ab. Übertragen ist die Reihenfolge neueste zuerst nach `created_at` (Gleichstand nach `id`) für die Analysenliste; die Umstellung der automatischen Wahl entfällt.

### Decided

- Zurückgewiesen, ersetzt durch `STORY-008` (Projektinhaber, 2026-12-10).

### Open

- Keine.
