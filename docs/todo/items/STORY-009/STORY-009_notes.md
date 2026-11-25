# STORY-009 — Geladene Varianten aller Patienten ohne Filter in der Tabelle anzeigen

## State

- Goal/Status: Aus der Anfrage der Oberfläche vorbereitet; Code geprüft, noch nicht besprochen. (2026-11-25)
- Next step: `TASK-041` besprechen; sie bestimmt die Form von allem Weiteren. (2026-11-25)
- Open:
  - Zeilenidentität und Patient einer Zeile (siehe `TASK-041`) (2026-11-25)
  - Name und Werte des Parameters (`source=loaded|filtered` ist der Vorschlag der Oberfläche) (2026-11-25)
  - Ob der Patient je Zeile auch bei `source=filtered` geliefert wird (empfohlen: ja, rein ergänzend) (2026-11-25)
  - Umgang mit einem unbekannten `source`-Wert (2026-11-25)
- Decided:
  - Reihenfolge: offen, nicht Teil der UI-Story `STORY-026`; betrifft `STORY-025` und die spätere Visualisierung (2026-11-25)
  - `source=filtered` bleibt der Standard und behält das heutige Verhalten (2026-11-25)
- References: Spec STORY-009_spec.md; TASK-041, TASK-042; `TASK-035`

State confirmed after entry 2026-11-25 — Anfrage der Oberfläche und Codeprüfung (9065116082a7)

## 2026-11-25 — Anfrage der Oberfläche und Codeprüfung

### Discussed

- Wunsch der Oberfläche: nach dem Laden die Varianten aller geladenen Patienten sehen, bevor ein Filter lief, mit einer Spalte für den Patienten, Tabellenfilter, Sortierung und Seiten wie bei `/getSnvTable`.
- Codeprüfung: `/getSnvTable` antwortet mit 404 `filtered_result_not_found`, bis `/filterSnvData` lief; die Tabellensicht wird aus den Ids des Filterergebnisses gebaut (`build_table_view`) und je Sitzung als geordnete Vorkommens-Ids im Cache gehalten (R-CACHE-5). Eine Quelle „alles Geladene“ braucht eine eigene Id-Liste; ein Filterergebnis ist nicht beteiligt, also gelten nur die Regeln für Eigentümer und Generation (R-SEC-3, R-CACHE-3).
- Datenmodell: `VariantMap` bildet Variante → Patient → Vorkommen ab, und eine Analyse kann über ihre Sequenzen mehreren Patienten gehören. Eine Vorkommens-Id nennt also nicht immer genau einen Patienten. Die Lookups halten je Patient das erste Vorkommen jeder Variante (`carried_by`); weitere Vorkommen anderer Caller werden dort ignoriert (`STORY-004`).
- Cache: Es gibt eine Tabellensicht je Sitzung. Zwei Tabs mit verschiedenen Quellen bauen sie bei jedem Wechsel neu; bei etwa 10.000 Varianten mal bis zu sechs Patienten ist das vertretbar, aber erwähnenswert.
- Der eingebaute Spaltenname `patient_id` könnte mit einer Annotation gleichen Namens kollidieren; die Spaltenauflösung muss entscheiden, was gewinnt.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.
