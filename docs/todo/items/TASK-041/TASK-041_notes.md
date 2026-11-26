# TASK-041 — Entscheiden, wie eine Zeile der ungefilterten Tabelle ihrem Patienten zugeordnet wird

## State

- Goal/Status: Abgeschlossen am 2026-11-26; alle Entscheidungen in der Spec von `STORY-009`. (2026-11-26)
- Next step: Keiner; Umsetzung in `TASK-042`. (2026-11-26)
- Open:
  - Keine. (2026-11-26)
- Decided:
  - Zeile = Variante mit allgemeinen Annotationen und spezifischen je Patient; ersetzt Zeile = Vorkommen (2026-11-26)
  - Standardreihenfolge Chromosom, Position, Alt-Allel; Gleichstandsbrecher Ref-Allel, Varianten-Id (2026-11-26)
  - Spezifische Annotationen aus der Konfiguration, Rest allgemein; eigener Task `TASK-045` (2026-11-26)
  - Rohcache bleibt unverändert (2026-11-26)
  - R-CACHE-5: Tabellensicht hält Varianten-Ids der aktuellen Quelle; R-CACHE-1 bleibt (2026-11-26)
  - Je Patient und Variante zählt das erste Vorkommen, bis `STORY-004` (2026-11-26)
  - Spaltenschlüssel = Gruppe + Patienten-UUID bei `specific` + Annotationsname aus der DB; Anzeige durch die UI (2026-11-26)
  - Ladefehler für geteilte Analysen in `TASK-046` (2026-11-26)
  - Annahme „eine Analyse, ein Patient“ gesichert; geteilte Analyse beim Laden = Fehler an die UI, keine Daten (2026-11-26)
  - Die ungefilterte Liste kommt bei Bedarf aus der `VariantMap`, ohne weiteren Cache (2026-11-25)
- References: STORY-009 (Notizen, Spec; Einträge „Arbeitscache schon beim Laden aufbauen“ und „Tabellenquelle nach Sitzungsstand“); MEMO-003; TASK-007 (zufällige Analyseauswahl); STORY-011; TASK-045; TASK-046; TASK-047

State confirmed after entry 2026-11-26 — Abgeschlossen (1c4bd71a7f85)

## 2026-11-25 — Vorbereitung

### Discussed

- Option A, Zeile = Vorkommen: Die Sicht hält wie heute `Vec<Uuid>`, R-CACHE-5 bleibt; der Patient einer Zeile wird aus der Analyse des Vorkommens nachgeschlagen. Gehört eine Analyse zwei Patienten, hat die Zeile zwei Patienten: entweder erscheint sie einmal mit einer Liste, oder der Lookup wählt einen aus (verbirgt Daten).
- Option B, Zeile = Paar (Patient, Vorkommen): eine Zeile je Patient und Vorkommen, die Spalte `patient_id` ist exakt, Filter und Sortierung nach Patient sind einfach. Der Typ der Sicht wechselt von `Uuid` zu einem Paar; R-CACHE-1 und R-CACHE-5 nennen Vorkommens-Ids und brauchen eine Änderung des Wortlauts. Die gefilterte Quelle könnte einfache Ids behalten und die geladene Quelle Paare, oder beide nutzen Paare.
- Empfehlung: Option B; sie ist exakt, und der Preis ist eine breitere Id in der Sicht (zwei UUIDs), was den Gedanken „keine Datensätze im Cache“ nicht verletzt.
- Fakten für die Besprechung: Das Laden wählt eine Analyse je Patient; zwei Patienten mit einer gemeinsamen Analyse sind im Datenmodell möglich, kommen in der Praxis vielleicht nicht vor; der Projektinhaber bestätigt das.
- Ob nur das erste Vorkommen je Patient und Variante zählt: Filter-Engine und Lookups nehmen das erste Vorkommen (mehrere Caller sind `STORY-004`); die Tabelle sollte vorerst derselben Regel folgen, damit geladene und gefilterte Zeilen vergleichbar sind.

### Decided

- Nichts.

### Open

- Siehe Kopf.

## 2026-11-25 — Wo die ungefilterte Id-Liste liegt

### Discussed

- Idee des Projektinhabers: Beim Laden wird der Filterergebnis-Cache aus dem Roh-Cache mit allen Vorkommen gefüllt, sodass `GET /getSnvTable` einen ungefilterten Datenbestand ohne neuen `source`-Parameter zeigt.
- Dafür: `/getSnvTable` und die Tabellensicht bleiben wie sie sind; kein zweiter Weg im Handler.
- Dagegen: (1) Der Filterergebnis-Cache läuft nach 10 Minuten Leerlauf ab, der SNV-Cache nach 30, und er hat ein Byte-Budget und ein Sitzungslimit; die ungefilterte Tabelle würde mit 404 antworten, obwohl die Daten noch geladen sind. (2) Das Laden würde zwei Caches beschreiben, die nicht zusammen aktualisiert werden. (3) Ein Filterergebnis hat Einstellungen und einen Fingerprint; ein Eintrag ohne Einstellungen verwischt die Bedeutung für `GET /getSnvState` (`filter` muss `null` bleiben) und für den Schlüssel der Tabellensicht. (4) Nach einem Filterlauf ist die ungefilterte Liste weg und müsste neu gebaut werden, um zurückzugehen. (5) Die Zeilenidentität (Patient je Zeile) bleibt in jedem Fall offen.
- Variante der Idee: Die geordnete Id-Liste aller geladenen Vorkommen entsteht beim Laden und liegt im SNV-Cache-Eintrag wie die anderen Lookup-Daten (R-CACHE-4: vor `publish` gebaut, außerhalb jedes Locks, unveränderlich, fällt mit dem Eintrag weg). `source=loaded` (oder der Standard, wenn noch kein Filter lief) baut die Tabellensicht daraus. Das erreicht, was die Idee will (beim Laden aus den Rohdaten abgeleitet, keine Mehrarbeit je Anfrage), ohne die Probleme mit Lebensdauer und Konsistenz.
- Empfehlung: die Id-Liste im SNV-Eintrag; ob sie über einen ausdrücklichen `source`-Parameter oder als Rückfall geliefert wird, wenn noch kein Filter lief, ist ein eigener Punkt (ein ausdrücklicher Parameter lässt `404 filtered_result_not_found` für bestehende Aufrufer seine Bedeutung behalten).

### Decided

- Noch nichts.

### Open

- Quelle der Liste (eigene Quelle, ungefiltertes Filterergebnis, Liste im SNV-Eintrag) und Parameter gegenüber Rückfall.

## 2026-11-25 — Zeilenidentität und Quelle der Liste entschieden (Teil)

### Discussed

- Datenfrage: Eine Analyse bündelt Sequenzen über `seq_ana_maps` und könnte mehreren Patienten gehören; dann gehörte ein Vorkommen mehreren Patienten und hätte nur eine Zygosität für alle. Das Lade-SQL wählt je Patient eine Analyse. Vollständige Erklärung mit Beispiel in der Besprechung zu `STORY-009`.
- Projektinhaber: Das sollte nicht passieren; die weitere Planung geht davon aus, dass eine Analyse nur einen Patienten hat. Die Frage liegt als Memo für den Sprint 2026-12-01.
- Folge: Option A (Zeile = Vorkommen) genügt; der Patient je Zeile ist eindeutig, die Sicht bleibt bei Vorkommens-Ids. Option B (Paar) wäre nur bei einem Nein zur Annahme nötig.
- Die ungefilterte Liste kommt bei Bedarf aus der `VariantMap` und braucht keinen eigenen Cache; kein Arbeitscache beim Laden (Begründung in `STORY-009`).

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-11-26 — Annahme „eine Analyse, ein Patient“ geprüft

### Discussed

- Prüfung mit einer lokalen AI im Upload-Repo (Code) und auf der lokalen Dev-DB (`molgendb`, nur lesend). Die Dev-DB ist bis auf 25 Patienten leer; die Prüfabfragen 1–5 laufen dort ins Leere. Der echte Bestand ist nicht geprüft.
- Ergebnis Code: Über die Upload-API (`POST /analysis/upload`) entstehen keine geteilten Analysen. Ein Upload enthält genau einen Patienten mit genau einer neuen Analyse; Proben und Sequenzen werden nur unter diesem Patienten gesucht oder angelegt; `samples.sample_id`, `sequences.sequence_name` und `sequences.file_id` sind global eindeutig, fremde Proben oder Sequenzen lassen sich nicht wiederverwenden. Mehrere Proben je Analyse sind für Tumor/Normal desselben Patienten gedacht (`t_*`/`n_*`-Annotationen).
- Ergebnis Schema: Die DB erzwingt die Annahme nicht (keine Trigger, Checks nur auf Aufzählungswerte; `seq_ana_maps` ist eine freie n:m-Tabelle). Daten, die per SQL oder mit anderen Werkzeugen eingespielt werden, könnten sie verletzen. Ebenso erlaubt `annotation_maps` zwei Zygositäten an einem Vorkommen; der Upload erzeugt genau eine (Name exakt `zygosity`).
- Analysen ohne Patient sind in der DB möglich (Upload ohne Sequenzen; Patient per SQL gelöscht, `analyses` hängt an keiner Kaskade). Für uns harmlos: Das Lade-SQL wählt Analysen nur über `seq_ana_maps` eines Patienten aus, solche Analysen werden nie geladen.
- Projektinhaber: Weil die Daten über die API hereinkommen, ist die Annahme sicher.
- Heute verhält sich `Dataset::try_from_raw_data` bei einer geteilten Analyse still: Das Vorkommen wird jedem Patienten der Analyse zugeordnet. Vorschlag (Claude): diesen Fall beim Laden erkennen, die Zuordnung `patients_by_analysis` liegt dort schon vor. Optionen: (a) nichts tun; (b) Warnung in der Lade-Antwort; (c) Ladefehler. Empfehlung: (c), weil eine geteilte Analyse die Zygosität zwischen Patienten vermischt (laut `STORY-011` ein gravierender fachlicher Fehler) und der Fall über die API nicht vorkommt; der Fehler kostet nichts und macht die Annahme ausdrücklich.
- Nebenbefund zur Analyseauswahl (kleinste GUID = faktisch zufällig): in `TASK-007` notiert.

### Decided

- Die Annahme „eine Analyse, ein Patient“ gilt als gesichert, weil die Daten über die Upload-API kommen; Zeile = Vorkommen bleibt (Projektinhaber).

### Open

- Ob das Laden eine geteilte Analyse erkennt (Empfehlung: Ladefehler).

## 2026-11-26 — Reihenfolge, Zeilenstruktur, Fehler bei geteilter Analyse

### Discussed

- Reihenfolge: Der Projektinhaber fragt, ob sie relevant ist, weil die UI selbst entscheidet, wo und wie sie etwas zeigt. Antwort (Claude): Ja, solange das Backend seitenweise liefert. Die UI bekommt nur eine Seite; ohne feste Reihenfolge ist nicht bestimmt, welche Zeilen auf Seite 1 stehen, und Seite 2 könnte Zeilen doppelt liefern oder auslassen. Sortiert die UI selbst, sortiert sie nur die aktuelle Seite. Die Standardreihenfolge gilt nur, wenn die Tabellenabfrage keine Sortierung nennt; sie ist kein Anzeigethema.
- Vorschlag des Projektinhabers: eine Struktur, die nur die relevanten Daten liefert, je Variante einmal: `{Variante (chr/pos/ref/alt), {gemeinsame Annotationen (OMIM, gnomAD, OncoKB)}, {patient1: {individuelle Annotationen (Lesetiefe, Zygosität)}}, {patient2: {…}}}`. Das spart Duplikate; die gemeinsamen Annotationen könnten vom Index kommen; das vereinfacht den Lookup und hält den Cache klein, gerade bei fünf Patienten.
- Einschätzung (Claude):
  - Damit wird die Zeile eine Variante statt eines Vorkommens; das ersetzt die Entscheidung „Zeile = Vorkommen“ vom 2026-11-25. Die Tabellensicht hielte Varianten-Ids und bliebe bei reinen Ids (R-CACHE-5). Ein Tabellenfilter auf den Patienten hieße „Varianten, die Patient X trägt“.
  - Der Code weiß heute nicht, welche Annotationen gemeinsam sind. Wege: eine feste Liste von Namen in der Konfiguration, oder aus den Daten ableiten (dieselbe Annotations-Id hängt an Vorkommen mehrerer Patienten). Das Ableiten versagt bei einem einzelnen Patienten; eine Liste ist robuster.
  - „Vom Index“ reicht nicht: Ungefiltert gibt es nicht immer einen Index, und eine Variante kann nur beim Vater vorkommen. Die gemeinsamen Annotationen kämen vom ersten Patienten, der die Variante trägt.
  - Cache: Die Rohdaten halten jede Annotation schon nur einmal (das Lade-SQL liest `annotations` mit `DISTINCT` je Id). Legt die DB für OMIM und Co. einen Datensatz an und verlinkt ihn (so die Beschreibung in `STORY-011`), spart die Struktur nur in der Antwort, nicht im Cache. Legt der Upload je Analyse Kopien an, spart sie auch im Cache. Das ist mit der lokalen AI im Upload-Repo zu prüfen.
  - Die Struktur betrifft `STORY-011` (Datenhaltung) und `TASK-033` (Felder der Filterantwort) und wäre die gemeinsame Form beider Quellen.
- Geteilte Analyse beim Laden: Projektinhaber entscheidet Option (c).

### Decided

- Kommt beim Laden eine Analyse mit mehreren Patienten vor, ist das ein Fehler, der an die UI geht; es werden keine Daten ausgeliefert, nichts wird still hingenommen (Projektinhaber).

### Open

- Ob die Zeile eine Variante mit gemeinsamen und patientenindividuellen Annotationen ist (Vorschlag des Projektinhabers); wie gemeinsame Annotationen erkannt werden (Empfehlung: Namensliste in der Konfiguration).
- Ob der Upload gemeinsame Annotationen je Analyse kopiert oder verlinkt (Prüfung mit der lokalen AI).
- Wo der Ladefehler für geteilte Analysen umgesetzt wird (eigener Task vorgeschlagen).

## 2026-11-26 — Reihenfolge, variantenzentrierte Zeile, Spaltenschlüssel

### Discussed

- Reihenfolge: nach der Variante, Chromosom, dann Position, dann Alt-Allel (Projektinhaber). Ergänzung (Claude): Für stabile Seiten braucht es am Ende einen eindeutigen Gleichstandsbrecher (Ref-Allel, dann Varianten-Id); das ändert die sichtbare Reihenfolge nicht.
- Zeilenstruktur: Die `VariantMap` soll die patientenzentrierten DB-Daten variantenzentriert abbilden: aus „Patient hat Variante X mit Annotationen XYZ“ wird „Variante X hat Annotationen XYZ und liegt bei Patient … so vor“. Eine Zeile ist eine Variante mit ihren allgemeinen Annotationen und den spezifischen je Patient.
- Einordnung: Beim Laden festlegen, was spezifisch ist; die spezifischen Namen stehen in der Konfiguration, alles andere ist allgemein. Eigener Task (`TASK-045` unter `STORY-011`).
- Cache: Der Rohcache bleibt, wie er ist; wenn je Variante nur ein Satz allgemeiner Annotationen gehalten wird, passt das. Wichtig ist nur, dass die spezifischen Annotationen je Patient getrennt bleiben.
- Hinweis (Claude): Haben zwei Patienten für eine allgemeine Annotation verschiedene Werte (etwa andere gnomAD-Version), verdeckt „ein Satz je Variante“ den Unterschied. Im neuen Task als Kriterium aufgenommen.
- Spaltenschlüssel: Der Projektinhaber fragt, ob Spalten nicht über UUIDs statt Namen angesprochen werden sollten (Name nur für die Anzeige). Faktenlage (Claude): In der DB gibt es keine Id je Spalte; `annotations.id` ist die Id eines einzelnen Werts (Name + Wert), eine Spalte ist ein `annotation_name`. Der Tabellenfilter spricht Spalten heute per Name an (`pivot`); eingebaute Spalten werden vor Annotationen geprüft, eine gleichnamige Annotation wäre unerreichbar. Mit der variantenzentrierten Zeile braucht ein Spaltenschlüssel ohnehin eine Gruppe und für spezifische Annotationen den Patienten (die Zygosität des Vaters ist eine andere Spalte als die des Index). Vorschlag: Schlüssel aus Gruppe (`variant`, `general`, `specific`), bei `specific` der Patienten-UUID, und dem Namen; der Anzeigename bleibt Sache der UI. Das beseitigt den Namenskonflikt, ohne eine eigene Spalten-UUID zu erfinden.

### Decided

- Standardreihenfolge: Chromosom, Position, Alt-Allel (Projektinhaber); Gleichstandsbrecher Ref-Allel und Varianten-Id.
- Zeile = Variante mit allgemeinen Annotationen und spezifischen je Patient; ersetzt „Zeile = Vorkommen“ vom 2026-11-25 (Projektinhaber).
- Spezifische Annotationen stehen in der Konfiguration, der Rest ist allgemein; eigener Task (Projektinhaber).
- Der Rohcache bleibt unverändert (Projektinhaber).

### Open

- Spaltenschlüssel: Gruppe + Patient + Name (Vorschlag) statt reinem Namen; eigene Spalten-UUIDs nicht empfohlen.

## 2026-11-26 — Spaltenschlüssel und mehrere Werte gleichen Namens

### Discussed

- Projektinhaber: Der Patient im Schlüssel passt; über seine UUID lassen sich Zygosität von Index, Mutter und Vater unterscheiden.
- Korrektur: Der Name im Schlüssel ist der Annotationsname aus der DB; die UI legt nur fest, was angezeigt wird.
- Frage des Projektinhabers: Was passiert bei zwei Annotationen „OMIM“, und arbeitet die DB nicht mit UUIDs? Antwort: Jede Annotation ist ein eigener Datensatz mit eigener UUID; zwei OMIM-Werte an einem Vorkommen sind sicher unterscheidbar, gehören aber zur selben Spalte. Heute gewinnt still der erste nach UUID. Weiter besprochen in `TASK-045`.

### Decided

- Spaltenschlüssel = Gruppe (`variant`/`general`/`specific`) + Patienten-UUID bei `specific` + Annotationsname aus der DB; Anzeige durch die UI (Projektinhaber, Teil Patient; Rest aus dem Vorschlag, nicht widersprochen).
- Ladefehler für geteilte Analysen: eigener Task `TASK-046` unter `STORY-011` (Projektinhaber).

### Open

- Mehrere Werte gleichen Namens: siehe `TASK-045`.

## 2026-11-26 — Erstes Vorkommen; Vorschlag für die Cache-Regeln

### Discussed

- Erstes Vorkommen: Je Patient und Variante zählt vorerst nur das erste Vorkommen, wie bei Filter und Lookups, bis `STORY-004` (mehrere Caller) kommt. Projektinhaber: einverstanden.
- Wortlaut der Cache-Regeln (Vorschlag Claude, nicht entschieden): R-CACHE-1 braucht für diese Entscheidung keine Änderung; das Filterergebnis bleibt bei den überlebenden Vorkommens-Ids (die Filtersettings im Cache sind Sache von `TASK-038`). R-CACHE-5 ändert sich: Die Tabellensicht hält die geordneten Zeilen-Ids der aktuellen Quelle (Varianten-Ids; `loaded`: alle geladenen Varianten, `filtered`: die Varianten des Filterergebnisses) nach Tabellenfilter und Sortierung; gültig für Generation, Quelle (bei `filtered` zusätzlich das Filterergebnis) und Tabellenabfrage. Sonst bleibt die Regel gleich (nur Ids, eine Sicht je Sitzung).

### Decided

- Je Patient und Variante zählt das erste Vorkommen, bis `STORY-004` (Projektinhaber).

### Open

- Wortlaut von R-CACHE-5 (Vorschlag oben) freigeben; danach in die Architekturdatei schreiben.

## 2026-11-26 — R-CACHE-5 freigegeben

### Discussed

- Der Projektinhaber gibt den Vorschlag zu R-CACHE-5 frei. Die Regel ist in `docs/development/architecture.md` geschrieben: Die Tabellensicht hält die geordneten Varianten-Ids der aktuellen Quelle (`loaded` oder `filtered`); gültig für Generation, Quelle, bei `filtered` das Filterergebnis, und Tabellenabfrage. R-CACHE-1 bleibt unverändert.
- Abschlusskriterien: 1 (Zeilenidentität, Reihenfolge, Verhalten bei mehreren Patienten entschieden), 2 (R-CACHE-1/5 entschieden und geschrieben), 3 (Spec von `STORY-009` nennt das Ergebnis) sind erfüllt.

### Decided

- R-CACHE-5 neu gefasst, R-CACHE-1 unverändert (Projektinhaber).

### Open

- Keine.

## 2026-11-26 — Abgeschlossen

### Discussed

- Vor dem Abschluss geprüft, dass alle Entscheidungen in der Spec von `STORY-009` stehen und jede offene Arbeit einem Task zugeordnet ist (Tabelle in der Besprechung): Umsetzung `TASK-042`, Einordnung der Annotationen `TASK-045`, Ladefehler `TASK-046`, Analyseauswahl `TASK-047`, Filtersettings `TASK-038`, CNV-Hinweis `EPIC-002`.

### Decided

- Projektinhaber bestätigt den Abschluss.

### Open

- Keine.
