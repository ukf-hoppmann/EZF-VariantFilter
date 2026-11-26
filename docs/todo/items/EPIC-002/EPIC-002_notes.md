# EPIC-002 — CNVs laden und filtern

## State

- Goal/Status: Noch nicht begonnen; ein Hinweis aus der SNV-Planung (`TASK-045`) ist vermerkt. (2026-11-26)
- Next step: Beim Start des Epics den Hinweis zu `genes` berücksichtigen. (2026-11-26)
- Open:
  - CNV-Annotation `genes` hat mehrere Werte gleichen Namens an einem Vorkommen; die SNV-Regel „zwei Werte gleichen Namens = Datenfehler“ darf dafür nicht gelten (2026-11-26)
- Decided:
  - Keine. (2026-11-26)
- References: TASK-045 (Einträge 2026-11-26); STORY-011

State confirmed after entry 2026-11-26 — Hinweis aus TASK-045: `genes` hat mehrere Werte (7e1d04fd58d4)

## 2026-11-26 — Hinweis aus TASK-045: `genes` hat mehrere Werte

### Discussed

- Analyse der lokalen AI im Upload-Repo: Bei CNVs speichert die DB die Annotation `genes` als mehrere Zeilen gleichen Namens am selben Vorkommen (ein CNV überdeckt mehrere Gene). Das ist fachlich richtig.
- Für SNVs ist in `TASK-045` entschieden: Zwei verschiedene Werte gleichen Namens an einem Vorkommen sind ein Datenfehler und führen zu einem Ladefehler ohne Daten. Würde diese Regel unverändert für CNVs gelten, scheiterte jedes CNV-Laden mit mehreren Genen.
- Folge für dieses Epic: Für CNVs braucht es eine Liste von Annotationen, die mehrere Werte haben dürfen (mindestens `genes`), oder die Regel gilt nur für SNVs.

### Decided

- Hinweis als Info in diesem Epic vermerken (Projektinhaber).

### Open

- Siehe Kopf.
