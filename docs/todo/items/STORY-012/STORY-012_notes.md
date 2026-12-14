# STORY-012 — Datendesign der Variantentabelle: eine Zeile je Variante, gemeinsame und patientenindividuelle Annotationen

## State

- Goal/Status: Anforderungen stehen; Typen, Patientenrolle und Aufgabenteilung der Endpunkte entschieden; `TASK-033` ist Kind dieser Story; Zeilenform und Spaltenkatalog in Klärung. (2026-12-14)
- Next step: Projektinhaber entscheidet: verschachtelte Zeile mit Pfaden als Spaltenschlüssel, und eigener Spaltenkatalog mit Typen; danach Spec festschreiben. (2026-12-14)
- Open:
  - Verschachtelte Zeile; Spaltenschlüssel der Abfrage auf Punkt-Pfade umstellen (Vorschlag) oder `colId` in der UI abbilden (2026-12-14)
  - Annotationsnamen mit Punkt: verboten, ersetzt oder abgebildet (2026-12-14)
  - Spaltenkatalog getrennt von den Zeilen mit Typen (Vorschlag); welcher Endpunkt ihn liefert (2026-12-14)
  - Woher der Typ einer Annotation kommt: heute fest im Code für wenige Namen (`annotation_kind`), sonst Text (2026-12-14)
  - Abgeleitete Werte (MOI-Ergebnis, Lesetiefe) in der Zeile: in `TASK-033` (2026-12-14)
- Decided:
  - Eine Zeile je Variante (2026-12-14)
  - Annotationen getrennt in gemeinsam (für alle gültig) und patientenindividuell (nur für den Patienten gültig) (2026-12-14)
  - Die Form muss AG Grid (Infinite Row Model) Filtern, Sortieren und Spaltenbildung direkt erlauben (2026-12-14)
  - Story unter `EPIC-001`; der Umbau der Endpunkte folgt als Tasks darunter (2026-12-14)
  - Werte werden typisiert ausgeliefert (Zahl, Text, Wahrheitswert) (2026-12-14)
  - Die Patientenrolle kennt die UI aus der Auswahl des Benutzers; sie steht nicht in der Antwort (2026-12-14)
  - `POST /filterSnvData` liefert keine Zeilen mehr, nur die Rückmeldung, dass der Filter fertig ist; Zeilen kommen nur über `GET /getSnvTable` (2026-12-14)
  - `TASK-033` von `EPIC-004` unter diese Story verschoben, Ziel auf die Zeilenform umgeschrieben (2026-12-14)
- References: Spec STORY-012_spec.md; TASK-033; STORY-011, STORY-009, TASK-027, TASK-041, TASK-045; docs/development/interfaces/table-view.md

State confirmed after entry 2026-12-14 — Verschachtelt oder flach; Spaltenkatalog (90a42df49826)

## 2026-12-14 — Anlass und Anforderungen

### Discussed

- Anlass: Eine Beispielantwort von `GET /getSnvTable` zeigt, dass `raw_data` die Annotationen je Vorkommen verknüpft (`annotation_maps`). Gemeinsame Annotationen (hugo_symbol, transcript, CChange, AAChange) stehen bei einem Trio also je Patient einmal als Verweis da; der Text steht nur einmal, weil die DB je (Name, Wert) einen Datensatz hält. Welche Annotation gemeinsam oder individuell ist, steht nicht in der Antwort.
- Die Trennung gibt es nur intern (`SnvLookups::general_of` / `specific_of`, `TASK-045`) und in der Tabellenabfrage (Spaltenschlüssel `general:<name>`, `specific:<patient>:<name>`), nicht in der ausgelieferten Form. Das war in `STORY-011` am 2026-11-25 als Wunsch des Projektinhabers genannt (Map je Variante, gemeinsam einmal, individuell je Patient); entschieden wurde damals nur die interne Sicht.
- Abweichende gemeinsame Werte: Das Backend filtert und sortiert über die Vereinigung der Werte und meldet `GENERAL_ANNOTATION_MISMATCH`; eine Regel „erstes Vorkommen gewinnt“ gibt es nicht. Die Zeilenform muss dazu passen (gemeinsamer Wert als Liste).
- Die UI wird erst gebaut; eine Änderung der Antwortform bricht nichts.
- Rolle der Endpunkte: `POST /filterSnvData` wendet den fachlichen Filter (`FilterSettings`, MOI, Stringent) an und legt das Ergebnis in der Sitzung ab; das ändert die Quelle der Tabelle (`loaded` → `filtered`, `null` setzt zurück). `GET /getSnvTable` liest Seiten der aktuellen Quelle mit dem Filter und der Sortierung von AG Grid. Beide liefern Zeilen derselben Tabelle; `raw_data` in der Filterantwort stammt aus der Zeit vor dem Tabellen-Endpunkt (`TASK-010`). Die Endpunkte werden später besprochen.

### Decided

- Anforderungen des Projektinhabers: eine Zeile je Variante; gemeinsame und individuelle Annotationen getrennt; AG-Grid-tauglich (filterbar, sortierbar); Grundlage der Darstellung.
- Eigene Story unter `EPIC-001`; Endpunkte als Tasks darunter.

### Open

- Siehe Kopf.

## 2026-12-14 — Aufgabenteilung der Endpunkte, Typen, Rolle

### Discussed

- Aufgabenteilung: `filterSnvData` wendet den Filter an und ändert die Quelle der Tabelle; `getSnvTable` liest Seiten. Zeilen in beiden Antworten vermischen die Aufgaben.
- Spaltenkatalog: Der Projektinhaber ging davon aus, dass die Spalten mit den Daten kommen. Die Zeilen tragen nur Werte; welche Spalten es gibt (auch solche ohne Wert auf der aktuellen Seite), mit welchem Typ und zu welchem Patienten, braucht AG Grid vor der ersten Seite. Erklärung an den Projektinhaber gegeben; Entscheidung offen.
- Abgeleitete Werte: `TASK-033` (unter `EPIC-004`) behandelt die Felder je Zeile, die die UI zusätzlich braucht; Vorschlag, ihn unter diese Story zu ziehen, nach dem Sync.

### Decided

- `filterSnvData` liefert nur die Rückmeldung (Quelle, Anzahl), keine Zeilen; Zeilen nur über `getSnvTable`. Grund: klare Aufgabenteilung.
- Werte typisiert (Zahl, Text, Wahrheitswert): passender AG-Grid-Filter und richtige Sortierung.
- Patientenrolle nicht in der Antwort: Die UI kennt sie aus der Auswahl des Benutzers.

### Open

- Siehe Kopf.

## 2026-12-14 — Verschachtelt oder flach; Spaltenkatalog

### Discussed

- Korrektur einer früheren Aussage: AG Grid liest verschachtelte Felder selbst über Punkt-Pfade (`field: "specific.<patient>.zygosity"`); Bindestriche in UUIDs stören nicht. Ein `valueGetter` ist nicht nötig. Der Unterschied zur flachen Form ist nur die `colId`: Sie ist per Vorgabe der Pfad, das Backend erwartet heute `specific:<patient>:zygosity`.
- Verschachtelt, Vorteile: passt zum Fachmodell (gemeinsam einmal, individuell je Patient), lesbar, kleiner (Patienten-Id nicht in jedem Schlüssel). Nachteil: Pfad und Abfrageschlüssel müssen gleich sein oder abgebildet werden; ein Annotationsname mit Punkt würde als Pfad zerlegt.
- Flach, Vorteil: Feldname = `colId` = Abfrageschlüssel ohne Weiteres. Nachteil: lange Schlüssel, Gruppierung nur über Präfix, weniger nah am Fachmodell.
- Empfehlung: verschachtelt, und das Backend nimmt die Pfade selbst als Spaltenschlüssel (`variant.chromosome`, `general.hugo_symbol`, `specific.<patient>.zygosity`). Dann ist auch keine Abbildungsfunktion nötig. Voraussetzung: Annotationsnamen enthalten keinen Punkt, oder die UI setzt `colId` aus dem Katalog.
- Spalten aus den Daten ableiten: unzuverlässig. Eine Seite enthält nicht jede Spalte (seltene Annotationen, Patienten ohne Variante auf der Seite); im Infinite Row Model kämen Spalten beim Scrollen dazu, und nach einer nie gesehenen Spalte kann man nicht filtern. Der Typ ist aus einzelnen Werten nicht sicher erkennbar (leer, „52“).
- Empfehlung: eigener Spaltenkatalog, getrennt von den Zeilen, einmal je Ladevorgang: Pfad, Gruppe, Name, Patient, Typ, ob Liste. Das Backend kennt Typen heute nur für wenige Namen fest im Code (`annotation_kind`: zygosity, Read-Zähler, `is_*`), alle übrigen sind Text.

### Decided

- `TASK-033` unter diese Story verschoben (Projektinhaber, 2026-12-14).

### Open

- Siehe Kopf.
