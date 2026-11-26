# TASK-042 — Ungefilterte Tabelle umsetzen: Quelle aus dem Sitzungsstand, Zeile je Variante

## State

- Goal/Status: Noch nicht begonnen; alle Entscheidungen aus `TASK-041` stehen in der Spec von `STORY-009`. Titel, Ziel und Kriterien am 2026-11-26 an die Entscheidungen angepasst. (2026-11-26)
- Next step: Abhängigkeiten klären (`TASK-038` für die Filtersettings im Sitzungsstand, `TASK-045` für allgemein/spezifisch), dann Umsetzungsplan. (2026-11-26)
- Open:
  - Abhängigkeiten zu `TASK-038` und `TASK-045` eintragen (Freigabe des Projektinhabers) (2026-11-26)
- Decided:
  - Umfang: Quelle aus dem Sitzungsstand mit `source` in der bestehenden Seitenantwort, Zeile je Variante, Standardreihenfolge, Spaltenschlüssel aus Gruppe, Patient und Name, Tabellensicht nach R-CACHE-5 (2026-11-26)
- References: Spec STORY-009_spec.md; TASK-041; TASK-038; TASK-045; TASK-046

State confirmed after entry 2026-11-26 — An die Entscheidungen aus TASK-041 angepasst (47e1e3030a36)

## 2026-11-26 — An die Entscheidungen aus TASK-041 angepasst

### Discussed

- Titel, Ziel und Kriterien nannten noch den Request-Parameter `source` und eine eingebaute Spalte `patient_id`. Beides ist überholt: Die Quelle kommt aus dem Sitzungsstand, eine Zeile ist eine Variante, Spalten werden über Gruppe, Patient und Namen angesprochen.
- Die Umsetzung braucht zwei Vorarbeiten: Die Sitzung muss ihre Filtersettings kennen (`TASK-038`), und das Laden muss Annotationen in allgemein und spezifisch einordnen (`TASK-045`). Der Ladefehler bei geteilter Analyse (`TASK-046`) ist unabhängig davon.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.
