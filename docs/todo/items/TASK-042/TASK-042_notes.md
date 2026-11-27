# TASK-042 — Ungefilterte Tabelle umsetzen: Quelle aus dem Sitzungsstand, Zeile je Variante

## State

- Goal/Status: Noch nicht begonnen (im Code geprüft am 2026-11-27: `get_snv_table` verlangt weiter ein Filterergebnis, kein `source`, Engine arbeitet auf Vorkommens-Ids). `TASK-038` ist erledigt; alle Entscheidungen stehen in der Spec von `STORY-009`. (2026-11-27)
- Next step: Warten auf `TASK-045` (mittelbar `TASK-046`); dann Umsetzungsplan, dabei die Idee zum Zerteilen (Log 2026-11-27) beachten. (2026-11-27)
- Open:
  - Keine. (2026-11-27)
- Decided:
  - Der Task bleibt ungeteilt; die Idee zum Zerteilen steht im Log (Eintrag 2026-11-27) und ist beim Umsetzen zu berücksichtigen (Projektinhaber, 2026-11-27)
  - Abhängigkeiten: `TASK-041`, `TASK-038` (erledigt), `TASK-045` (2026-11-26)
  - Umfang: Quelle aus dem Sitzungsstand mit `source` in der bestehenden Seitenantwort, Zeile je Variante, Standardreihenfolge, Spaltenschlüssel aus Gruppe, Patient und Name, Tabellensicht nach R-CACHE-5 (2026-11-26)
- References: Spec STORY-009_spec.md; TASK-041; TASK-038; TASK-045; TASK-046

State confirmed after entry 2026-11-27 — Idee zum Zerteilen für die Umsetzung (9a87598ed976)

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

## 2026-11-27 — Stand geprüft

### Discussed

- `TASK-038` und `TASK-048` sind erledigt: Die Filtersettings liegen im Teilcache `state`, `clear_applied_filter` existiert, die Tabellensicht ist der Teilcache `table_view`. Blockiert ist der Task nur noch durch `TASK-045`.
- Der Umfang ist größer als eine Quelle: Zeile je Variante (bisher je Vorkommen), neues Spaltenformat, Quelle `loaded`, Reset. Details und Teilungsvorschlag in `STORY-009`.

### Decided

- Keine neuen Entscheidungen.

### Open

- Aufteilung und Abhängigkeit von `TASK-046` (siehe Kopf).

## 2026-11-27 — Idee zum Zerteilen für die Umsetzung

### Discussed

- Der Task bleibt, wie er ist. Beim Umsetzen ist zu berücksichtigen, dass er groß ist: Er ändert die Zeile der Tabelle von Vorkommen auf Variante, das Spaltenformat der Tabellenabfrage (Bruch gegenüber heute), die Quelle (`loaded`) und den Reset. Eine mögliche Teilung für den Plan:
  1. Zeile je Variante und Spaltenschlüssel (Gruppe, Patient, Name) in der Tabellen-Engine, zunächst nur mit der Quelle `filtered` (Varianten der überlebenden Vorkommen).
  2. Quelle `loaded`: `source` in der Antwort, Varianten aus der `VariantMap`, Tabellensicht gültig je Quelle (R-CACHE-5), Filterergebnis aus den Settings neu bauen, wenn es abgelaufen ist.
  3. Reset über `null`-Settings an `POST /filterSnvData` (`clear_applied_filter`).
  4. Doku und Tests mit zwei Patienten.
- Beim Umsetzen zu klären (aus `STORY-009`): Zeilenidentität (`variant_id` oder SNV-Klasse), Reihenfolge und Abbildung der Vorkommen bei `filtered`, Antwort des Resets.

### Decided

- Der Task wird nicht geteilt; die Idee steht hier (Projektinhaber).

### Open

- Zeilenidentität, Reihenfolge bei `filtered`, Antwort des Resets beim Umsetzen.
