# STORY-009 — Geladene Varianten aller Patienten ohne Filter in der Tabelle anzeigen

## State

- Goal/Status: Alle Vorarbeiten und `TASK-042` sind umgesetzt; `TASK-042` wartet auf die Bestätigung des Projektinhabers. Danach sind die Abschlusskriterien der Story zu prüfen. (2026-11-27)
- Next step: Bestätigung von `TASK-042`; danach die Story gegen ihre Kriterien prüfen und auf `Awaiting confirmation` setzen. (2026-11-27)
- Open:
  - Keine (2026-11-27)
- Decided:
  - Zeile = eine Variante (Veränderung), nicht je Varianten-Id; mehrere Ids derselben Veränderung ergeben eine Zeile, allgemeine Werte vom ersten Vorkommen (2026-11-27)
  - Bei `filtered` gilt die Standardreihenfolge, solange keine Sortierung gewählt ist (2026-11-27)
  - Reset: `null`-Settings an `POST /filterSnvData` setzen auf `loaded` zurück; Antwort in der Form des normalen Filteraufrufs mit `source: loaded` (2026-11-27)
  - Tabellenfilter auf eine Zelle mit mehreren Werten trifft, wenn ein passender Wert genügt (2026-11-27)
  - `TASK-042` bleibt ungeteilt, die Idee zum Zerteilen steht in dessen Notizen; `TASK-045` hängt von `TASK-046` ab (2026-11-27)
  - Arbeitscache beim Laden mit leerem Filter aufbauen: verworfen; stattdessen Tabellenquelle nach Sitzungsstand (2026-11-25)
  - Es gibt genau zwei Quellen: `loaded` (keine Filtersettings in der Sitzung) und `filtered` (Settings vorhanden, Liste voll oder reduziert); ein `FilterSettings` ohne wirksame Einträge bekommt keine Sonderbehandlung und ist `filtered` (2026-11-25)
  - Filtersettings = null sind der Rückfall, wenn keine Settings mitgeliefert werden, und der Reset auf `loaded` (2026-11-26)
  - Kein Request-Parameter `source`; `source` ist ein Feld der bestehenden Seitenantwort, Fehler wie bei allen Endpunkten; beide Quellen antworten in derselben Form (2026-11-26)
  - Die Filtersettings liegen im Teilcache `state` des Sitzungs-Cache (`TASK-048`, `TASK-038`, beide umgesetzt); die Tabellensicht ist der Teilcache `table_view` mit eigenem Timer (2026-11-27)
  - Ohne Filtersettings kommt die Tabelle aus allen geladenen Varianten der `VariantMap`, nur in der Tabellensicht gehalten (kein weiterer Cache); mit Settings, aber ohne Filterergebnis, wird es aus den Settings neu gebaut (2026-11-25)
  - Zeile = Variante mit allgemeinen Annotationen und spezifischen je Patient; Reihenfolge Chromosom, Position, Alt, dann Ref und Varianten-Id (siehe `TASK-041`) (2026-11-26)
  - Eine Analyse gehört genau einem Patienten: gesichert; ein Verstoß ist ein Ladefehler (`TASK-046`, umgesetzt) (2026-11-26)
- References: Spec STORY-009_spec.md; TASK-041, TASK-042, TASK-038, TASK-048; TASK-045, TASK-046 (unter `STORY-011`); TASK-047; STORY-010; TASK-035; Memo „2026-12-01: Sprint: zu klären“

State confirmed after entry 2026-11-27 — TASK-042 umgesetzt (c6ab462a9506)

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

## 2026-11-25 — Tabellenquelle nach Sitzungsstand

### Discussed

- Ausgangslage: Der Arbeitscache (Filterergebnis, Tabellensicht) entsteht erst nach dem ersten Filtern; die Tabelle ist vorher nicht anzeigbar. Der Projektinhaber wollte ihn deshalb schon beim Laden mit leerem Filter bauen. Die Gegenargumente (Filter-Cache läuft nach 10 gegen 30 Minuten ab, ein Filterergebnis ohne Einstellungen widerspricht `GET /getSnvState`, nach dem ersten Filtern ist die ungefilterte Liste weg) stehen in `TASK-041`.
- Gewählter Ablauf (Vorschlag des Projektinhabers): Gibt es keine Filtersettings in der Sitzung, kommt die Tabelle aus allen Vorkommen der `VariantMap`. Gibt es Settings und einen Filter-Cache, wird er genutzt; fehlt der Cache, wird er aus den Settings gebaut. Das Backend gibt mit, woher die Daten stammen. Die ungefilterte Liste braucht keinen eigenen Cache, nur die Tabellensicht hält sie.
- Das setzt voraus, dass die Sitzung ihre Filtersettings kennt (`TASK-038`). Als Nebeneffekt kann ein abgelaufener Filter-Cache automatisch neu gebaut werden.
- Reset: Es braucht einen Weg, auf ungefiltert zurückzugehen. Ein leerer `FilterSettings` (das Objekt existiert, erzeugt aber keinen Filter) soll wie ein Reset behandelt werden; die Quelle wäre laut Projektinhaber `filtered`. Voraussetzung ist ein optionaler Vererbungsmodus (`STORY-010`). Wie der leere Fall genau gekennzeichnet wird, ist noch zu klären.
- Zeilenidentität: Der Projektinhaber geht davon aus, dass eine Analyse nur einen Patienten hat. Dann ist ein Vorkommen genau einem Patienten zugeordnet, und die Zeile kann ein Vorkommen sein (`TASK-041`). Die Datenhaltungsfragen (gemeinsame gegen individuelle Annotationen) liegen in der neuen Story `STORY-011`.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-11-25 — Reset und die zwei Quellen

### Discussed

- Es gibt zwei denkbare Arten des Resets: (1) aktiver Reset, die UI schickt Filtersettings = none, die Sitzung fällt auf die `VariantMap` zurück; (2) die UI schickt Filtersettings mit nur leeren Einträgen, die Filter tun nichts, die Liste ist dieselbe, aber die Settings sind nicht none und die Quelle wäre `filtered`.
- Der Projektinhaber hält (2) für wenig sinnvoll: Ab dem ersten Filtern ist die Quelle immer `filtered`, einmal mit der vollen, einmal mit der reduzierten Liste.
- Der Vererbungsmodus ist heute Pflicht (Abhängigkeit zu `STORY-010`); damit gibt es heute keinen leeren Filter. Technisch könnte `STORY-010` später einen Filter ohne wirksame Einträge ermöglichen; er wird dann wie jeder andere `filtered`-Fall behandelt und braucht keine Sonderlogik.
- Der angefangene Satz der früheren Nachricht („Zudem brauchen wir …“) war nur ein Schreibrest und ist zu ignorieren.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-11-25 — Reset: none bleibt eingeplant

### Discussed

- Die UI schickt vermutlich nie none, sondern immer Filter. Das Backend plant trotzdem ein, dass die Filtersettings none/null sein können; das ist der Reset auf `loaded`. Die Punkte „entfällt der Parameter `source`“ und „Form des Reset-Aufrufs“ sowie die offenen Fragen aus `TASK-041` werden am nächsten Tag besprochen.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-11-26 — Quelle in der Antwort, Reset, gleiche Antwort für beide Quellen

### Discussed

- Projektinhaber: Die Antwort an die UI nennt die Quelle (`loaded` oder `filtered`), etwa in einer Struktur wie `{data: …, source: "loaded|filtered", error: …, info: …}`; einen Request-Parameter dafür braucht es nicht. Das entspricht dem Vorschlag vom Vortag.
- Hinweis Claude: Fehler gehen heute nicht im selben JSON wie die Daten mit, sondern als eigene Fehlerantwort mit HTTP-Status, für alle Endpunkte gleich (`STORY-006`). Vorschlag: `source` als zusätzliches Feld in die bestehende Seitenantwort (neben `total` und `offset`), Fehler wie bisher; ein neuer Umschlag `{data, source, error, info}` beträfe alle Endpunkte und wäre ein eigenes Thema.
- Filtersettings = null ist der Rückfall, wenn keine Filtersettings mitgeliefert werden; damit ist die Form des Resets geklärt.
- Gefiltert oder nicht: Die Antwort muss identisch aufgebaut sein, sie landet in derselben Tabelle der UI. Damit liefert auch `filtered` den Patienten je Zeile.
- Ein unbekannter `source`-Wert kann nicht mehr vorkommen.
- Die Abschlusskriterien 1, 3 und 4 sind entsprechend angepasst (Freigabe durch die Entscheidung des Projektinhabers).
- Vorschlag des Projektinhabers für die Zeilenstruktur (Variante mit gemeinsamen und patientenindividuellen Annotationen): besprochen in `TASK-041`.

### Decided

- Kein Request-Parameter `source`; die Antwort nennt die Quelle (Projektinhaber).
- Filtersettings = null sind der Rückfall ohne mitgelieferte Settings und der Reset auf `loaded` (Projektinhaber).
- Beide Quellen antworten in derselben Form, mit Patient je Zeile (Projektinhaber).

### Open

- Ob `source` in die bestehende Seitenantwort kommt oder ein neuer Umschlag `{data, source, error, info}` für alle Endpunkte kommt (Empfehlung: Feld in der bestehenden Antwort).

## 2026-11-26 — Antwortform homogen mit dem Rest

### Discussed

- Projektinhaber: Die Rückgabe wird gegenüber den anderen Endpunkten nicht verändert; keine neuen Wege, wo es keine braucht. Sein Beispiel-Umschlag `{data, source, error, info}` entfällt.

### Decided

- `source` kommt als zusätzliches Feld in die bestehende Seitenantwort von `GET /getSnvTable`; Fehler bleiben die bestehende Fehlerantwort (Projektinhaber).

### Open

- Keine neuen.

## 2026-11-26 — Spec bereinigt, TASK-042 angepasst

### Discussed

- Vor dem Abschluss von `TASK-041` geprüft, ob alle Entscheidungen in der Spec stehen. Die Spec enthielt noch überholte Teile (Wunschvertrag mit Parameter `source`, „Zeile = Vorkommen“, Spalte `patient_id`, unbekannter `source`-Wert unter den Randbedingungen). Sie ist neu gegliedert und nennt nur den aktuellen Stand.
- Ziel und Abschlusskriterium 2 der Story nannten eine Patientenspalte; angepasst an „Zeile je Variante“ und die Spaltenschlüssel.
- `TASK-042` (Umsetzung) nannte noch den Parameter und `patient_id`; Titel, Ziel und Kriterien angepasst. Vorgeschlagene Abhängigkeiten: `TASK-038`, `TASK-045`.
- Allgemeine Annotationen kommen vom Index, Abweichungen als Warnung (`TASK-045`).

### Decided

- Ziel und Kriterium 2 der Story an die Entscheidungen angepasst (Folge der Entscheidungen des Projektinhabers).

### Open

- Abhängigkeiten von `TASK-042` zu `TASK-038` und `TASK-045`.

## 2026-11-26 — TASK-041 abgeschlossen; Umsetzungsreihenfolge

### Discussed

- `TASK-041` ist abgeschlossen. `TASK-045` ist fertig besprochen, die Spec ist geschrieben.
- Empfohlene Umsetzungsreihenfolge (Claude, vom Projektinhaber angefordert): 1. `TASK-046` (Ladefehler geteilte Analyse) und `TASK-047` (neueste Analyse), klein und unabhängig; 2. `TASK-038` besprechen und umsetzen (Filtersettings im Sitzungsstand, Voraussetzung für `TASK-042` und `STORY-007`); 3. `TASK-045` umsetzen (Einordnung, `general_of`, `specific_of`, Pflichteintrag); 4. `TASK-042` umsetzen (Tabelle).

### Decided

- `TASK-041` abgeschlossen (Projektinhaber).

### Open

- Keine neuen.

## 2026-11-27 — Sitzungs-Cache

### Discussed

- Aus `TASK-038` und `TASK-048`: Die Caches werden zu einem Sitzungs-Cache mit den Teilcaches `raw`, `filtered`, `table_view` und `state`. Die Filtersettings (Teilcache `state`) leben mit der Sitzung, das Filterergebnis hat einen eigenen Timer. Läuft das Filterergebnis ab, wird es wie geplant aus den Settings neu gebaut; die Quellen `loaded` und `filtered` und der Reset bleiben unverändert.

### Decided

- Siehe Kopf.

### Open

- Keine neuen.

## 2026-11-27 — Stand gegen den Code geprüft, Backlog bereinigt

### Discussed

- Geprüft gegen `Development` (bd2a28c): `TASK-048` und `TASK-038` sind umgesetzt (Sitzungs-Cache, `state` mit angewendetem Filter, `clear_applied_filter`); der Endpunkt für den Reset fehlt noch (gehört zu dieser Story). `TASK-046`, `TASK-045`, `TASK-047` und `TASK-042` sind nicht umgesetzt: `Dataset::try_from_raw_data` ordnet geteilte Analysen weiter still zu, es gibt weder `general_of` noch `specific_of` noch einen Konfigurationsabschnitt, `sql/snv_loaded.sql` sortiert nach `a.id`, und `get_snv_table` verlangt ein Filterergebnis (404 `filtered_result_not_found`) und kennt kein `source`. `POST /filterSnvData` nimmt keine `null`-Settings an.
- Veraltet war der Kopf: Er nannte `TASK-048` und `TASK-038` als offene Schritte und `TASK-047` in der Reihenfolge, und er enthielt überholte Entscheidungen (alle Vorkommen statt Varianten, `source=filtered` als Standard, offene Reihenfolge). Der Kopf ist bereinigt; die überholten Punkte bleiben im Log.
- `TASK-045` und `TASK-046` gehören zu `STORY-011`, nicht zu dieser Story; diese Story hängt über `TASK-042` (Abhängigkeit `TASK-045`) von ihnen ab.
- `TASK-042` ist groß: Es ändert die Zeile der Tabelle von Vorkommen auf Variante, die Spaltenschlüssel (Bruch gegenüber der heutigen Tabellenabfrage), die Quelle und den Reset. Die Dekompositionsregel spricht für eine Teilung.

### Decided

- Keine neuen Entscheidungen.

### Open

- Aufteilung von `TASK-042`, Zeilenidentität (`variant_id` oder SNV-Klasse), Reihenfolge und Abbildung bei `filtered`, Antwort des Resets, Abhängigkeit von `TASK-046` (siehe Kopf).

## 2026-11-27 — TASK-042 bleibt ungeteilt; Abhängigkeit TASK-046

### Discussed

- Der Projektinhaber lässt `TASK-042` ungeteilt; die Idee zum Zerteilen steht in dessen Notizen, damit sie beim Umsetzen berücksichtigt wird. `TASK-045` hängt jetzt von `TASK-046` ab, `TASK-042` damit mittelbar. Die zwei Lücken von `TASK-045` (Muster in der Liste, Form der Warnung) werden beim Umsetzen dort besprochen.

### Decided

- Siehe Kopf.

### Open

- Open from 2026-11-27 (Aufteilung, Abhängigkeit von `TASK-046`) resolved: siehe Kopf.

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

## 2026-11-27 — TASK-042 umgesetzt

### Discussed

- `TASK-042` ist umgesetzt (Zeile je Variante, `source`, Reset über `null`, Spaltenschlüssel, Doku, Tests) und wartet auf die Bestätigung. Einzelheiten stehen in dessen Notizen.
- Die Sortierregel für mehrere Werte in einer Zelle (alphabetisch, als ein Text) gilt mit der Freigabe des Plans.

### Decided

- Siehe Kopf und die Notizen von `TASK-042`.

### Open

- Keine.
