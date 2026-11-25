# TASK-041 — Entscheiden, wie eine Zeile der ungefilterten Tabelle ihrem Patienten zugeordnet wird

## State

- Goal/Status: Entscheidungsaufgabe, vorbereitet, noch nicht besprochen. (2026-11-25)
- Next step: Mit dem Projektinhaber klären, ob eine von mehreren Patienten geteilte Analyse in der Praxis vorkommt, dann eine Zeilenidentität wählen. (2026-11-25)
- Open:
  - Zeile = Vorkommen oder Zeile = Paar (Patient, Vorkommen) (2026-11-25)
  - Welchen Patienten eine Zeile nennt, wenn ein Vorkommen mehreren Patienten gehört (2026-11-25)
  - Standardreihenfolge der Zeilen (Vorschlag: Chromosom, Startposition, Patient, Vorkommens-Id) (2026-11-25)
  - Ob nur das erste Vorkommen je Patient und Variante gelistet wird (wie bei den Lookups) oder alle Vorkommen (2026-11-25)
  - Änderung des Wortlauts von R-CACHE-1 und R-CACHE-5 (2026-11-25)
  - Woher die ungefilterte Tabelle ihre Id-Liste bekommt: eigene Quelle `source=loaded`, ein beim Laden veröffentlichtes ungefiltertes Filterergebnis (Idee des Projektinhabers) oder eine Id-Liste im SNV-Eintrag (empfohlen); siehe Eintrag „Wo die ungefilterte Id-Liste liegt“ (2026-11-25)
- Decided:
  - Noch nichts (2026-11-25)
- References: STORY-009 (Notizen, Spec; Eintrag „Arbeitscache schon beim Laden aufbauen“)

State confirmed after entry 2026-11-25 — Wo die ungefilterte Id-Liste liegt (d145f0d726ce)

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
