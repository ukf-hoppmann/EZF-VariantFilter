# TASK-042 — Ungefilterte Tabelle umsetzen: Quelle aus dem Sitzungsstand, Zeile je Variante

## State

- Goal/Status: Noch nicht begonnen, aber nicht mehr blockiert: `TASK-038`, `TASK-045` und `TASK-046` sind umgesetzt (geprüft gegen `origin/Development` c75a50a, 2026-11-27). Im Code: `get_snv_table` verlangt weiter ein Filterergebnis, kein `source`, die Engine arbeitet auf Vorkommens-Ids; neu da sind `general_of`, `specific_of`, `key_of` in `SnvLookups`. (2026-11-27)
- Next step: Umsetzungsplan; dabei die Idee zum Zerteilen (Log 2026-11-27) beachten und die offenen Fragen aus `STORY-009` besprechen. (2026-11-27)
- Open:
  - Offene Fragen der Story: Zeilenidentität, Reihenfolge bei `filtered`, Antwort des Resets, mehrere Werte in einer allgemeinen Zelle (siehe `STORY-009`) (2026-11-27)
- Decided:
  - Der Task bleibt ungeteilt; die Idee zum Zerteilen steht im Log (Eintrag 2026-11-27) und ist beim Umsetzen zu berücksichtigen (Projektinhaber, 2026-11-27)
  - Abhängigkeiten: `TASK-041`, `TASK-038`, `TASK-045`, alle erledigt (2026-11-26)
  - Umfang: Quelle aus dem Sitzungsstand mit `source` in der bestehenden Seitenantwort, Zeile je Variante, Standardreihenfolge, Spaltenschlüssel aus Gruppe, Patient und Name, Tabellensicht nach R-CACHE-5 (2026-11-26)
- References: Spec STORY-009_spec.md; TASK-041; TASK-038; TASK-045; TASK-046

State confirmed after entry 2026-11-27 — Stand nach TASK-045 und TASK-046 aktualisiert (6a317f0a06cf)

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

## 2026-11-27 — Stand nach TASK-045 und TASK-046 aktualisiert

### Discussed

- Seit dem letzten Stand sind `TASK-046` (Release 0.12.3), `TASK-045` (Release 0.13.0) und `STORY-011` umgesetzt und vom Projektinhaber bestätigt. Für diese Story liegt damit die ganze Datengrundlage: `SnvLookups` hat `general_of`, `specific_of` und `key_of`; die Konfiguration nennt die patientenspezifischen Namen (Muster mit `*`); ein Konfigurationsfehler trifft alle Endpunkte; die Sammelwarnung bei abweichenden allgemeinen Werten geht beim Laden an die UI; die Filter-Engine liest über die neuen Maps (`annotations_of` entfällt).
- Offen ist nur `TASK-042`. Im Code hat sich dort nichts geändert: `get_snv_table` verlangt ein Filterergebnis, kein `source`, Zeilen sind Vorkommen. Die Tabellen-Engine liest Annotationen über `annotation_ids(occurrence)`, das jetzt auf `key_of` gründet.
- Neuer Punkt aus `TASK-045`: Allgemeine Annotationen dürfen mehrere Werte gleichen Namens haben (`sequence_ontology`). Für die Tabelle ist zu klären, wie eine Zelle mit mehreren Werten filtert und sortiert.

### Decided

- Keine neuen Entscheidungen.

### Open

- Mehrere Werte in einer allgemeinen Zelle (siehe Kopf).
