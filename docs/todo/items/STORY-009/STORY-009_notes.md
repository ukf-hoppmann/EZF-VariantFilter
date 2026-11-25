# STORY-009 — Geladene Varianten aller Patienten ohne Filter in der Tabelle anzeigen

## State

- Goal/Status: Aus der Anfrage der Oberfläche vorbereitet; Code geprüft, noch nicht besprochen. (2026-11-25)
- Next step: `TASK-041` besprechen; sie bestimmt die Form von allem Weiteren. (2026-11-25)
- Open:
  - Neuer Ansatz des Projektinhabers: Arbeitscache (Filterergebnis und Tabellensicht) schon beim Laden mit leerem Filter aufbauen, damit die Tabelle sofort existiert; Abwägung gegen die Id-Liste im SNV-Eintrag (2026-11-25)
  - Zeilenidentität und Patient einer Zeile (siehe `TASK-041`) (2026-11-25)
  - Name und Werte des Parameters (`source=loaded|filtered` ist der Vorschlag der Oberfläche) (2026-11-25)
  - Ob der Patient je Zeile auch bei `source=filtered` geliefert wird (empfohlen: ja, rein ergänzend) (2026-11-25)
  - Umgang mit einem unbekannten `source`-Wert (2026-11-25)
- Decided:
  - Reihenfolge: offen, nicht Teil der UI-Story `STORY-026`; betrifft `STORY-025` und die spätere Visualisierung (2026-11-25)
  - `source=filtered` bleibt der Standard und behält das heutige Verhalten (2026-11-25)
- References: Spec STORY-009_spec.md; TASK-041, TASK-042; `TASK-035`

State confirmed after entry 2026-11-25 — Arbeitscache schon beim Laden aufbauen (e54b07858fe9)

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

## 2026-11-25 — Arbeitscache schon beim Laden aufbauen

### Discussed

- Klärung des Ist-Zustands: Der Rohcache (`SnvRawData`, `VariantMap`, `SnvLookups`) entsteht beim Laden. Der Arbeitscache besteht aus zwei getrennten Stores: dem Filterergebnis-Cache (geordnete Vorkommens-Ids nach den Filtern) und dem Tabellensicht-Cache (Ids nach Tabellenfilter und Sortierung, aus dem Filterergebnis abgeleitet, das Filterergebnis bleibt unverändert). Beide entstehen erst nach dem ersten `POST /filterSnvData` bzw. `GET /getSnvTable`; davor antwortet `/getSnvTable` mit 404 `filtered_result_not_found`.
- Problem der Oberfläche: Die Tabelle lässt sich erst nach dem ersten Filtern anzeigen, weil die Werte vorher nicht existieren.
- Ansatz des Projektinhabers: Die Arbeitscaches beim Laden mitbauen, mit einem leeren Filter (alles überlebt), sodass sie existieren und angezeigt werden können. Das ist derselbe Gedanke wie der Eintrag „Wo die ungefilterte Id-Liste liegt“ in `TASK-041`, nun auf beide Arbeitscaches bezogen. Die Gegenargumente dort gelten weiter (Leerlauf-Ablauf nach 10 gegen 30 Minuten, zwei Caches mit getrennter Lebensdauer, `GET /getSnvState` mit `filter = null`, Zeilenidentität bleibt offen).
- Die Nachricht des Projektinhabers brach nach „Zudem brauchen wir“ ab; ein weiterer Punkt fehlt und ist zu erfragen.

### Decided

- Noch nichts.

### Open

- Welcher weitere Punkt nach „Zudem brauchen wir“ gemeint ist.
- Ob die Arbeitscaches beim Laden gebaut werden (Ansatz des Projektinhabers) oder die Id-Liste im SNV-Eintrag liegt (Empfehlung aus `TASK-041`), und wie das zum Parameter `source` passt.
