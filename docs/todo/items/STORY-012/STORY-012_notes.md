# STORY-012 — Datendesign der Variantentabelle: eine Zeile je Variante, gemeinsame und patientenindividuelle Annotationen

## State

- Goal/Status: `TASK-052`, `TASK-053`, `TASK-054` umgesetzt und am 2026-12-15 bestätigt; offen ist nur noch `TASK-033` (erforderlich). (2026-12-15)
- Next step: Projektinhaber nennt die abgeleiteten Felder für `TASK-033`; danach Abschlussprüfung der Story. (2026-12-15)
- Open:
  - Abgeleitete Werte (MOI-Ergebnis, Lesetiefe) in der Zeile: in `TASK-033` (2026-12-14)
- Decided:
  - Eine Zeile je Variante (2026-12-14)
  - Annotationen getrennt in gemeinsam (für alle gültig) und patientenindividuell (nur für den Patienten gültig) (2026-12-14)
  - Die Form muss AG Grid (Infinite Row Model) Filtern, Sortieren und Spaltenbildung direkt erlauben (2026-12-14)
  - Story unter `EPIC-001`; der Umbau der Endpunkte folgt als Tasks darunter (2026-12-14)
  - Werte werden typisiert ausgeliefert, wo das Backend den Typ kennt; sonst Text (2026-12-14)
  - Die Patientenrolle kennt die UI aus der Auswahl des Benutzers; sie steht nicht in der Antwort (2026-12-14)
  - `POST /filterSnvData` liefert keine Zeilen mehr, nur die Rückmeldung, dass der Filter fertig ist; Zeilen kommen nur über `GET /getSnvTable` (2026-12-14)
  - `TASK-033` von `EPIC-004` unter diese Story verschoben, Ziel auf die Zeilenform umgeschrieben (2026-12-14)
  - Zeile verschachtelt (`variant`, `general`, `specific.<patient>`) (2026-12-14)
  - Eine Spaltendefinition wird getrennt von den Zeilen mitgeschickt, mit Typ je Spalte (2026-12-14)
  - Spaltendefinition je Spalte: `path` (Liste, eindeutig), `group`, Anzeigename, Typ (`number`, `text`, `boolean`, `enum`), bei `enum` die möglichen Werte; kein eigener `key` (2026-12-14)
  - Die Tabellenabfrage benennt Spalten mit demselben `path`; die bisherigen Schlüssel mit `:` entfallen; die UI macht aus dem Pfad ihre Spalten-ID (2026-12-14)
  - Anzeigename = Name aus der DB; eine Zuordnung über die Konfiguration kommt später (2026-12-14)
  - Je Patient und individueller Annotation ein eigener Eintrag (2026-12-14)
  - Feste Reihenfolge: `variant`, dann `general` alphabetisch, dann `specific` je Patient alphabetisch; Anzeige und Reihenfolge im Grid bestimmt die UI (2026-12-14)
  - Eigener Endpunkt `GET /getSnvColumns`; jede Seite von `getSnvTable` trägt die Ladegeneration, bei Abweichung holt die UI die Spalten neu (2026-12-14)
  - Werte, die nicht zu ihrem Typ passen: als Text, Warnung beim Laden (2026-12-14)
  - Fehlende Annotation: Schlüssel fehlt in der Zeile (2026-12-14)
  - `variant_type` gehört zu den Variantenfeldern (2026-12-14)
  - `filterSnvData` liefert die Ladegeneration mit (2026-12-14)
  - Das Abfrageformat von `ezf-ui` gehört zur UI im Aufbau; `sorting.column` und `pivot` nehmen den Pfad als Liste (2026-12-14)
- References: Spec STORY-012_spec.md; TASK-052, TASK-053, TASK-054, TASK-055, TASK-033; STORY-011, STORY-009, TASK-027, TASK-041, TASK-045; docs/development/interfaces/table-view.md

State confirmed after entry 2026-12-15 — Endpunkt-Tasks bestätigt (43da46a38b28)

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

## 2026-12-14 — Entscheidung Zeilenform, Spaltendefinition, Typen

### Discussed

- Spaltenschlüssel: Vorschlag war, die Abfrageschlüssel auf Punkt-Pfade umzustellen. Der Projektinhaber will das nicht: Das Backend baut seinen Filter, wie es ihn braucht; die UI passt sich an und bildet Pfad und Abfrageschlüssel selbst ab. Damit stört auch ein Punkt in einem Annotationsnamen nicht.
- „Katalog“ war mein Wort für die Spaltendefinition; ab hier heißt es Spaltendefinition.

### Decided

- Zeile verschachtelt; die Spaltenschlüssel der Abfrage bleiben (`variant:`, `general:`, `specific:<patient>:`); die UI übernimmt die Abbildung. Grund: klare Zuständigkeit, Backend-Format unabhängig von AG Grid.
- Eine Spaltendefinition wird getrennt von den Zeilen mitgeschickt; ihr genauer Aufbau wird noch geklärt.
- Typen: Wo das Backend den Typ kennt, wird er mitgegeben; alles andere ist Text.

### Rejected

- Abfrageschlüssel als Punkt-Pfade: Die UI passt sich an das Backend an, nicht umgekehrt.
- Spalten aus den Zeilen ableiten: unzuverlässig im Infinite Row Model (Spalten fehlen auf einer Seite, Typ nicht erkennbar).

### Open

- Siehe Kopf.

## 2026-12-14 — Wo die Spaltendefinition herkommt

### Discussed

- Ideen des Projektinhabers: (a) eigener Endpunkt (`getColumnDefinitions` o. ä.), (b) mit jeder Antwort von `getSnvTable`, weil dort der Zeitpunkt ist, an dem sie gebraucht wird.
- Die Spalten ändern sich nur mit einem neuen Ladevorgang, nicht mit Filter, Sortierung oder Seite.
- (b) Vorteil: kein zusätzlicher Aufruf, Zeilen und Spalten immer aus demselben Bestand. Nachteile: wird bei jedem Block (alle 100 Zeilen beim Scrollen) erneut geschickt, obwohl gleich; AG Grid braucht die Spalten, bevor es die erste Seite anfragt (die Anfrage enthält bereits Filter- und Sortiermodell der Spalten), und ein Setzen der Spalten während des Ladens leert den Zeilen-Cache des Grids; vermischt wieder zwei Aufgaben.
- (a) Vorteil: einmal je Ladevorgang, klare Aufgabe (wie die Trennung Filter/Tabelle), auch nach Neuladen der Seite abrufbar. Nachteil: ein Aufruf mehr; die UI muss merken, wenn ein neuer Ladevorgang stattfand.
- Empfehlung: (a), und jede Seite von `getSnvTable` trägt die Ladegeneration; weicht sie ab, holt die UI die Spaltendefinition neu. Die Spaltendefinition wird beim Laden einmal gebaut und gehört zum `raw`-Eintrag (R-CACHE-4).

### Decided

- (a): eigener Endpunkt `GET /getSnvColumns`; `getSnvTable` liefert die Ladegeneration mit (Projektinhaber, 2026-12-14). Grund: Spalten ändern sich nur je Ladevorgang, AG Grid braucht sie vor der ersten Seite, klare Aufgabentrennung.

### Rejected

- (b) Spalten mit jeder Seite: wiederholt gleiche Daten je Block, kommt für AG Grid zu spät, vermischt Aufgaben.

## 2026-12-14 — Felder der Spaltendefinition

### Discussed

- Ladegeneration erklärt: fortlaufende Nummer je Sitzung, die bei jedem erfolgreichen Ladevorgang steigt (`generation` in `snv-load.md`); Filter und Tabellenabfragen ändern sie nicht.
- Der Projektinhaber braucht je Spalte: eindeutigen Schlüssel (könnte der Pfad in den Daten sein), Anzeigenamen, Typ, bei `enum` die möglichen Werte für den Filter. Frage, wozu `group` dient.
- `group` (und `patient_id`) im Vorschlag: für Spaltengruppen je Patient im Kopf des Grids und um den Pfad in der Zeile zu bilden. Beides lässt sich aus einem Pfad ablesen; `group` ist dann überflüssig.
- Schlüssel: Pfad als Text mit Punkten wäre bei Namen mit Punkt mehrdeutig. Vorschlag: `key` = Abfrageschlüssel des Backends (das schickt die UI beim Filtern und Sortieren zurück) und `path` als Liste (`["specific", "<patient>", "zygosity"]`) zum Lesen des Werts. Dann zerlegt die UI keine Zeichenketten.
- Anzeigename: Das Backend kennt nur `annotation_name`. Vorschlag: Anzeigename = Name aus der DB, optional überschrieben durch eine Zuordnung in der Konfiguration. Die Rolle (Index, Vater, Mutter) setzt die UI als Gruppenkopf.

### Decided

- Typ `enum` mit möglichen Werten (zuerst für die Zygosität).
- Je Patient und individueller Annotation ein eigener Eintrag.
- Reihenfolge wie vorgeschlagen.
- Felder je Spalte: Schlüssel, Anzeigename, Typ, bei `enum` die Werte.

### Open

- Siehe Kopf.

## 2026-12-14 — Pfad statt Schlüssel, Gruppe, Anzeigename

### Discussed

- Der Schlüssel wäre nur der Pfad mit Trennzeichen. Der Projektinhaber schlägt vor, nur den Pfad zu liefern: Die UI macht daraus ihre Spalten-ID und schickt dem Backend beim Filtern und Sortieren den Pfad zurück. So wird nie ein Schlüssel zerlegt, und ein Name wie `blubber:blub` bleibt unbeschadet, weil der Pfad schon getrennt ist.
- Das ersetzt die Entscheidung vom selben Tag, dass das Backend seine Abfrageschlüssel (`general:<name>`, `specific:<patient>:<name>`) behält: Die Tabellenabfrage (`pivot` in `table-view.md`) nimmt künftig den Pfad.

### Decided

- `group` bleibt in der Spaltendefinition (Spaltengruppen im Kopf des Grids).
- Nur `path` als Liste, kein `key`; die Tabellenabfrage benennt Spalten mit demselben Pfad.
- Anzeigename = `annotation_name` aus der DB; eine Zuordnung über die Konfiguration folgt später.

### Rejected

- `key` neben `path`: doppelt; ein Schlüssel mit Trennzeichen müsste zerlegt werden und bricht bei Namen mit dem Trennzeichen.
- Abfrageschlüssel mit `:` beibehalten: aus demselben Grund.

## 2026-12-14 — Tasks angelegt

### Decided

- Vier Tasks unter dieser Story (Projektinhaber): `TASK-052` (`GET /getSnvColumns`), `TASK-053` (Zeilenform, Ladegeneration und Pfade in `GET /getSnvTable`, hängt von `TASK-052` ab), `TASK-054` (`POST /filterSnvData` ohne Zeilen), `TASK-055` (Anzeigenamen über die Konfiguration, nicht erforderlich).
- Das Besprochene steht in den Specs der Tasks und in der Spec von `TASK-033`; die Spec dieser Story bleibt die Übersicht des Datendesigns.

### Open

- Bei der Planung von `TASK-053`: ob das Abfrageformat von `ezf-ui` eine Liste als Spaltenname zulässt.
- Vorschlag in `TASK-054`: Ladegeneration auch in der Filterantwort.

## 2026-12-14 — Offene Punkte vor der Umsetzung

### Decided

- Werte außerhalb ihres Typs (z. B. Zygosität `wt`): unverändert als Text, mit Warnung beim Laden. Verworfen: auf `unk` abbilden (verfälscht), Ladevorgang abbrechen (zu hart).
- Fehlende Annotation: Schlüssel fehlt in der Zeile. Verworfen: `null` (größer, für AG Grid gleich).
- `variant_type` (aus `simple_variants`) kommt zu den Variantenfeldern.
- `filterSnvData` liefert die Ladegeneration mit.
- Specs von `TASK-052`, `TASK-053`, `TASK-054` angepasst.

### Open

- Wer das Abfrageformat von `ezf-ui` festlegt; einfacher erklärt an den Projektinhaber.
- Abgeleitete Felder (`TASK-033`): wartet.

## 2026-12-14 — Abfrageformat von ezf-ui

### Decided

- `ezf-ui` ist die UI im Aufbau; ihr Abfrageformat darf geändert werden. `sorting.column` und `filtering.columns[].pivot` nehmen den Pfad als Liste. Verworfen: zusätzliches Feld neben `pivot` (nur nötig, wenn andere Nutzer das Format teilen).
- Punkt 6 der vorigen Fragen war ein Versehen; `TASK-033` bleibt unverändert offen.

## 2026-12-15 — Endpunkt-Tasks bestätigt

### Decided

- `TASK-052` (`GET /getSnvColumns`), `TASK-053` (Zeilenform in `GET /getSnvTable`) und `TASK-054` (`POST /filterSnvData` ohne Zeilen) vom Projektinhaber bestätigt und archiviert. Ausgeliefert als Patch v0.14.2.
- Der ungenutzte Fehlereintrag `ResponseSerializationFailed` wurde entfernt (Projektinhaber, 2026-12-14).

### Open

- `TASK-033` ist erforderlich und offen; die Story kann erst danach abgeschlossen werden.
