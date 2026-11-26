# TASK-042 — Ungefilterte Tabelle umsetzen: Quelle aus dem Sitzungsstand, Zeile je Variante

## State

- Goal/Status: Noch nicht begonnen; alle Entscheidungen aus `TASK-041` stehen in der Spec von `STORY-009`. Titel, Ziel und Kriterien am 2026-11-26 an die Entscheidungen angepasst. (2026-11-26)
- Next step: Warten auf `TASK-038` und `TASK-045`; dann Umsetzungsplan. (2026-11-26)
- Open:
  - Keine. (2026-11-26)
- Decided:
  - Abhängigkeiten: `TASK-041`, `TASK-038`, `TASK-045` (2026-11-26)
  - Umfang: Quelle aus dem Sitzungsstand mit `source` in der bestehenden Seitenantwort, Zeile je Variante, Standardreihenfolge, Spaltenschlüssel aus Gruppe, Patient und Name, Tabellensicht nach R-CACHE-5 (2026-11-26)
- References: Spec STORY-009_spec.md; TASK-041; TASK-038; TASK-045; TASK-046

State confirmed after entry 2026-11-26 — Abhängigkeiten gesetzt (7d1d53d2cca4)

## 2026-11-26 — An die Entscheidungen aus TASK-041 angepasst

### Discussed

- Titel, Ziel und Kriterien nannten noch den Request-Parameter `source` und eine eingebaute Spalte `patient_id`. Beides ist überholt: Die Quelle kommt aus dem Sitzungsstand, eine Zeile ist eine Variante, Spalten werden über Gruppe, Patient und Namen angesprochen.
- Die Umsetzung braucht zwei Vorarbeiten: Die Sitzung muss ihre Filtersettings kennen (`TASK-038`), und das Laden muss Annotationen in allgemein und spezifisch einordnen (`TASK-045`). Der Ladefehler bei geteilter Analyse (`TASK-046`) ist unabhängig davon.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-11-26 — Abhängigkeiten gesetzt

### Discussed

- Der Projektinhaber erlaubt, die Abhängigkeiten zu setzen, wenn sie sinnvoll sind. Gesetzt: `TASK-038` (die Quelle hängt an den Filtersettings im Sitzungsstand) und `TASK-045` (die Zeile je Variante braucht die Einordnung allgemein/spezifisch und die Lookup-Map `general_of`). `TASK-046` ist unabhängig und nicht gesetzt.

### Decided

- Abhängigkeiten: `TASK-041`, `TASK-038`, `TASK-045`.

### Open

- Keine.
