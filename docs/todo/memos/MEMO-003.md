# MEMO-003
Uid: 947bbc3f-b8e6-47d5-9c55-6ea307bb7b77
Summary: 2026-12-01: Sprint: zu klären – Kann eine Analyse mehreren Patienten gehören?
Status: done
Topic:
Review: 2026-12-01T08:00:00Z
Mode: any
Created: 2026-11-25T15:36:32.065392Z
Updated: 2026-11-25T15:36:32.065392Z
Archived: false
Deleted:
Links:
- reference VariantFilter:STORY-009
- reference VariantFilter:STORY-011
- reference VariantFilter:TASK-041
- reference VariantFilter:TASK-007
- reference VariantFilter:TASK-046

## Die Frage

Kann eine Analyse in der MolgenDB zu mehr als einem Patienten gehören, zum Beispiel eine gemeinsame Trio-Analyse von Kind, Mutter und Vater?

## Warum das wichtig ist

Ein **Vorkommen** ist eine Variante in einer Analyse; Annotationen (auch Zygosität und Lesetiefe) hängen am Vorkommen. Der Patient eines Vorkommens ergibt sich aus Analyse → Sequenz → Sample → Patient (`seq_ana_maps`).

- **Eine Analyse, ein Patient (angenommen):** Jedes Vorkommen gehört zu genau einem Patienten. Die Zygosität ist eindeutig, die Spalte `patient_id` der ungefilterten Tabelle ist eindeutig, und eine Tabellenzeile kann einfach ein Vorkommen sein.
- **Eine Analyse, mehrere Patienten:** Dasselbe Vorkommen gehört dann zu allen Patienten. Es hat nur eine Zygosität und eine Lesetiefe für alle, die individuellen Werte der Patienten ließen sich nicht trennen. Die Tabelle bräuchte eine Zeile je Patient und Vorkommen.

Das Datenmodell erlaubt den zweiten Fall (die `VariantMap` ordnet ein Vorkommen jedem Patienten der Analyse zu). Das Lade-SQL wählt je Patient genau eine Analyse (`TOP (1) … ORDER BY a.id`); teilen sich zwei Patienten die gewählte Analyse, entsteht der zweite Fall.

## Stand

Die weitere Planung nimmt an: **eine Analyse hat genau einen Patienten.** Zu klären ist, ob das in den Daten stimmt und ob das Laden es prüfen soll (Fehler, wenn nicht).

Betroffen: `STORY-009` und `TASK-041` (Zeilenidentität der ungefilterten Tabelle), die Story zur Datenhaltung der Annotationen.

## Ergebnis (2026-11-26)

Geprüft am Code des Upload-Repos und an der lokalen Dev-DB (dort fast keine Daten; der echte Bestand ist nicht abgefragt). Die Upload-API kann keine Analyse mit mehreren Patienten anlegen; die Datenbank erzwingt es nicht. Weil die Daten über die API hereinkommen, gilt die Annahme als gesichert (Entscheidung des Projektinhabers, Details in `TASK-041`).

Noch offen für den Sprint: ob das Laden eine geteilte Analyse trotzdem erkennt (Empfehlung: Ladefehler). Nebenbefund: Die automatische Analyseauswahl ist faktisch zufällig (`TASK-007`).

Erledigt (2026-11-26): Die Ladeprüfung ist entschieden (Ladefehler ohne Daten) und liegt in `TASK-046`.
