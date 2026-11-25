# TASK-038 — Sitzung merkt sich, was geladen wurde und welcher Filter gilt

## State

- Goal/Status: Vorbereitet, noch nicht besprochen. (2026-11-25)
- Next step: Entscheiden, wo die angewendeten Einstellungen liegen, und die Änderung des Wortlauts von R-CACHE-1 freigeben. (2026-11-25)
- Open:
  - Einstellungen im Filterergebnis-Eintrag (empfohlen) und Wortlaut von R-CACHE-1 (2026-11-25)
  - Ob der SNV-Eintrag die Fakten der Ladeantwort als ein typisierter Block oder als einzelne Felder speichert (2026-11-25)
  - Ob ein Fehler nach der Veröffentlichung des Filterergebnisses, aber vor dem Bau der Antwort den angewendeten Filter unverändert lassen soll (2026-11-25)
- Decided:
  - Filtersettings werden Teil des Caches; Voraussetzung für die Tabellenquelle nach Sitzungsstand (`STORY-009`); wo genau (Empfehlung: Filterergebnis-Eintrag) ist noch offen (2026-11-25)
  - Ein Weg zurück auf ungefiltert wird mitgeplant: aktiver Reset = Filtersettings = none, danach ist die Quelle `loaded` (die UI schickt in der Praxis wohl immer Filter, none ist trotzdem eingeplant); ein leerer `FilterSettings` wird nicht als Reset behandelt (2026-11-25)
- References: STORY-007 (Notizen, Spec); STORY-009 (Eintrag „Tabellenquelle nach Sitzungsstand“)

State confirmed after entry 2026-11-25 — Reset präzisiert (ac8a747153fe)

## 2026-11-25 — Vorbereitung

### Discussed

- Die Optionen für die Einstellungen und ihre Gründe stehen in den Notizen von `STORY-007` (Einstellungen im Filterergebnis-Eintrag empfohlen; SNV-Eintrag wegen R-CACHE-4 verworfen; Fingerprint zurückparsen verworfen).
- R-CACHE-1 sagt, der Filterergebnis-Cache halte „nur die Identität eines Filterergebnisses“, und nennt Ids, Anzahl, Generation, Fingerprint, Eigentümer. Einstellungen sind keine Datensätze, aber die Aufzählung ist verbindlich; der Wortlaut ändert sich daher nur mit Freigabe des Projektinhabers. Fakten zum Laden (Patienten, Analyse-IDs, Warnungen) sind klein und gehören zum Eintrag des Datasets; R-CACHE-4 erlaubt dort Lookup-Daten, und diese Fakten entstehen vor `publish`, außerhalb jedes Locks.
- Die Lebensdauer von 10 Minuten beim Filter-Cache gegenüber 30 Minuten beim SNV-Cache ist der Preis von Option (a).
- Heute veröffentlicht `filter_snv_data` das Ergebnis, bevor die Antwort gebaut wird (`FilterResponseView::new`); scheitert der Bau danach, bleibt der neue Filter angewendet.

### Decided

- Nichts.

### Open

- Siehe Kopf.

## 2026-11-25 — Anforderung aus STORY-009

### Discussed

- Die Tabellenquelle von `STORY-009` hängt von den gemerkten Filtersettings ab: ohne Settings alle Vorkommen, mit Settings der Filter-Cache, bei fehlendem Cache wird er aus den Settings neu gebaut (das fängt auch den Ablauf nach 10 Minuten Leerlauf ab).
- Der Projektinhaber hat entschieden: Die Filtersettings werden Teil des Caches. Zusätzlich braucht es einen Reset auf ungefiltert; ein leerer `FilterSettings` (existiert, erzeugt keinen Filter) soll wie ein Reset behandelt werden. Der leere Fall setzt einen optionalen Vererbungsmodus voraus (`STORY-010`).

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-11-25 — Reset präzisiert

### Discussed

- Der Eintrag „Anforderung aus STORY-009“ nannte einen leeren `FilterSettings` als Reset. Das gilt nicht mehr: Der Reset ist Filtersettings = none (Quelle danach `loaded`); ein `FilterSettings` ohne wirksame Einträge bekommt keine Sonderbehandlung und bleibt `filtered`. Begründung und Verlauf in `STORY-009`, Eintrag „Reset und die zwei Quellen“.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.
