# TASK-041 — Entscheiden, wie eine Zeile der ungefilterten Tabelle ihrem Patienten zugeordnet wird

## State

- Goal/Status: Zeilenidentität unter der Annahme „eine Analyse, ein Patient“ entschieden; Reihenfolge, erstes Vorkommen und Wortlaut offen. (2026-11-25)
- Next step: Reihenfolge und „erstes Vorkommen“ entscheiden, dann den Wortlaut von R-CACHE-1 und R-CACHE-5 prüfen (mit der Annahme bleibt die Sicht bei Vorkommens-Ids). (2026-11-25)
- Open:
  - Ob die Annahme „eine Analyse, ein Patient“ in den Daten stimmt und beim Laden geprüft wird (Memo, Sprint 2026-12-01); bei einem Nein gilt wieder Zeile = Paar (2026-11-25)
  - Standardreihenfolge der Zeilen (Vorschlag: Chromosom, Startposition, Patient, Vorkommens-Id) (2026-11-25)
  - Ob nur das erste Vorkommen je Patient und Variante gelistet wird (wie bei den Lookups) oder alle Vorkommen (2026-11-25)
  - Änderung des Wortlauts von R-CACHE-1 und R-CACHE-5 (mit Zeile = Vorkommen wohl kleiner, bei `TASK-038` für die Filtersettings weiterhin nötig) (2026-11-25)
- Decided:
  - Zeile = Vorkommen; der Patient ergibt sich aus der Analyse des Vorkommens, weil angenommen wird, dass eine Analyse nur einen Patienten hat (2026-11-25)
  - Woher die ungefilterte Liste kommt: aus der `VariantMap` bei Bedarf, ohne weiteren Cache; kein Arbeitscache beim Laden (siehe `STORY-009`, Eintrag „Tabellenquelle nach Sitzungsstand“) (2026-11-25)
- References: STORY-009 (Notizen, Spec; Einträge „Arbeitscache schon beim Laden aufbauen“ und „Tabellenquelle nach Sitzungsstand“); Memo „2026-12-01: Sprint: zu klären“; NEW-data-handling-annotations

State confirmed after entry 2026-11-25 — Zeilenidentität und Quelle der Liste entschieden (Teil) (6b7305ada386)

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
