# TASK-042 — Ungefilterte Tabelle umsetzen: Quelle aus dem Sitzungsstand, Zeile je Variante

## State

- Goal/Status: Umgesetzt und geprüft (`cargo test`, 499 grün); wartet auf die Bestätigung des Projektinhabers. Zeile je Variante, Quelle `loaded`/`filtered` mit `source`, Reset über `null`, Spaltenschlüssel mit Gruppe, Doku und Tests sind fertig. (2026-11-27)
- Next step: Bestätigung durch den Projektinhaber; danach Versionssprung und Tagesbericht. (2026-11-27)
- Open:
  - Keine (2026-11-27)
- Decided:
  - Sortierregel für mehrere Werte (alphabetisch geordnet, als ein Text) mit der Freigabe des Plans angenommen (2026-11-27)
  - Zeile = SNV-Klasse, vertreten durch die kleinste `variant_id`; Spalten `variant:`, `general:`, `specific:<patient>:` (2026-11-27)
  - Zeile = eine Variante (Veränderung), nicht je Varianten-Id; mehrere Ids derselben Veränderung ergeben eine Zeile, allgemeine Werte vom ersten Vorkommen (2026-11-27)
  - Bei `filtered` gilt die Standardreihenfolge, solange keine Sortierung gewählt ist (2026-11-27)
  - Reset: `null`-Settings an `POST /filterSnvData` setzen auf `loaded` zurück; Antwort in der Form des normalen Filteraufrufs mit `source: loaded` (2026-11-27)
  - Tabellenfilter auf eine Zelle mit mehreren Werten trifft, wenn ein passender Wert genügt (2026-11-27)
  - Der Task bleibt ungeteilt; die Idee zum Zerteilen steht im Log (Eintrag 2026-11-27) und ist beim Umsetzen zu berücksichtigen (Projektinhaber, 2026-11-27)
  - Abhängigkeiten: `TASK-041`, `TASK-038`, `TASK-045`, alle erledigt (2026-11-26)
  - Umfang: Quelle aus dem Sitzungsstand mit `source` in der bestehenden Seitenantwort, Zeile je Variante, Standardreihenfolge, Spaltenschlüssel aus Gruppe, Patient und Name, Tabellensicht nach R-CACHE-5 (2026-11-26)
- References: Spec STORY-009_spec.md; TASK-041; TASK-038; TASK-045; TASK-046

State confirmed after entry 2026-11-27 — Umgesetzt, wartet auf Bestätigung (c35511e676e3)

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

## 2026-11-27 — Offene Fragen entschieden

### Discussed

- Zeilenidentität: eine Zeile je Variante (Veränderung an einer Stelle), nicht je Varianten-Id; mehrere Ids derselben Veränderung werden zu einer Zeile (allgemeine Werte vom ersten Vorkommen, wie bei den Patienten; Abweichungen meldet die bestehende Sammelwarnung).
- Reihenfolge bei `filtered`: Standardreihenfolge, solange keine Sortierung gewählt ist; das Filterergebnis gibt keine eigene Reihenfolge vor.
- Reset: `null`-Settings an `POST /filterSnvData` setzen auf `loaded` zurück; die Antwort hat dieselbe Form wie beim normalen Filteraufruf, mit `source: loaded` und allen geladenen Varianten.
- Mehrere Werte in einer allgemeinen Zelle: Ein Tabellenfilter trifft, wenn ein passender Wert genügt. Die Sortierregel ist nicht ausdrücklich bestätigt; Vorschlag: Werte alphabetisch ordnen, ganze Zelle als Text vergleichen.

### Decided

- Siehe Kopf (Projektinhaber, 2026-11-27).

### Open

- Sortierregel für Zellen mit mehreren Werten bestätigen (im Plan vorgeschlagen).

## 2026-11-27 — Umgesetzt, wartet auf Bestätigung

### Discussed

- Der Plan (vier Schritte) wurde freigegeben und in einem Zug umgesetzt: Zeile je Variante und Spaltenschlüssel, Quelle `loaded` mit `source`, Reset, Doku und Tests.
- Zeilenidentität: Eine Zeile je SNV-Klasse (Chromosom, Position, Ref, Alt); die Zeile ist die Variante mit der kleinsten `variant_id` der Klasse (`SnvLookups::rows`, `row_of`, beim Laden gebaut, R-CACHE-4). Allgemeine Annotationen kommen von dieser Variante, spezifische je Patient aus dessen erstem Vorkommen der Klasse (`row_specific_ids`).
- Spalten: `variant:<name>`, `general:<name>`, `specific:<patient uuid>:<name>`; die alten Namen ohne Gruppe sind `InvalidTableQuery`.
- Mehrere Werte in einer allgemeinen Zelle: Ein Test trifft, wenn ein Wert passt (so auch `notEqual`: es genügt ein nicht passender Wert); die Sortierung nimmt die Werte alphabetisch geordnet als einen Text; derselbe Text zweimal zählt einmal. Die Sortregel war im Plan vorgeschlagen und wurde mit der Freigabe angenommen.
- Quelle und Cache: Die Quelle folgt dem `state`; fehlt bei vorhandenen Settings das Filterergebnis, wird es aus den Settings neu gebaut. Der Schlüssel der Tabellensicht ist `loaded` oder der Fingerprint der Settings. Die Cache-Entry-Id-Liste heißt jetzt `row_ids`.
- Reset: Body `null` an `POST /filterSnvData` löscht angewendeten Filter und Filterergebnis; die Antwort hat die Form des Filteraufrufs mit `source: loaded` und dem ersten Vorkommen jeder Variante jedes Patienten. Das normale Filterergebnis nennt jetzt `source: filtered`.
- Seitenantwort: `source`, `total`, `offset`, `variant_ids` (statt `occurrence_ids`), `raw_data` (erstes Vorkommen jeder Zeile in jedem Patienten, der sie trägt).
- `FilteredResultNotFound` wird von der Tabelle nicht mehr geliefert; die Variante und ihre Übersetzung bleiben.
- Geprüft: `cargo test` 499 Tests grün. Nicht getestet: das Neubauen eines abgelaufenen Filterergebnisses über den Endpunkt (die Zeit lässt sich dort nicht verschieben), der Benchmark (läuft nur mit `--ignored`).
- Noch offen für den Abschluss: Versionssprung (Bruch des Spaltenformats und der Seitenantwort) und Tagesbericht beim Zusammenführen.

### Decided

- Siehe Kopf.

### Open

- Keine; wartet auf die Bestätigung des Projektinhabers.
