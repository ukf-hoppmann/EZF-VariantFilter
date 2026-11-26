# TASK-038 — Sitzung merkt sich, was geladen wurde und welcher Filter gilt

## State

- Goal/Status: Besprechung läuft; Ablageort entschieden (eigener dritter Cache), Wortlaut der Architekturregel und Form der Fakten noch offen. (2026-11-26)
- Next step: Form der Lade-Fakten und Reihenfolge beim Veröffentlichen klären, Wortlaut der neuen Regel zur Freigabe vorlegen. (2026-11-26)
- Open:
  - Wortlaut der Architekturregel für den neuen Cache (R-CACHE-1 und R-CACHE-4 bleiben dann unverändert) (2026-11-26)
  - Ob der SNV-Eintrag die Fakten der Ladeantwort als ein typisierter Block oder als einzelne Felder speichert; jetzt: Form im neuen Cache (2026-11-26)
  - Ob ein Fehler nach der Veröffentlichung des Filterergebnisses, aber vor dem Bau der Antwort den angewendeten Filter unverändert lassen soll (2026-11-26)
  - Lebensdauer des neuen Caches: eigener Wert, Vorschlag 30 Minuten wie der SNV-Cache (2026-11-26)
- Decided:
  - Filtersettings werden Teil des Caches; Voraussetzung für die Tabellenquelle nach Sitzungsstand (`STORY-009`) (2026-11-25)
  - Ein Weg zurück auf ungefiltert wird mitgeplant: aktiver Reset = Filtersettings = none, danach ist die Quelle `loaded`; ein leerer `FilterSettings` wird nicht als Reset behandelt (2026-11-25)
  - Die angewendeten Einstellungen (und weitere Fakten des Stands) liegen in einem eigenen dritten Cache neben SNV- und Filterergebnis-Cache, mit Zeitstempel und Leerlauf-Lebensdauer wie der SNV-Cache; nicht im Filterergebnis-Eintrag, weil dessen kürzere Lebensdauer (10 Minuten) nicht zu Einstellungen passt (2026-11-26)
  - Die Lebensdauern der Caches sind in der Plugin-Konfiguration einstellbar; der neue Cache bekommt einen eigenen Schlüssel (2026-11-26)
- References: STORY-007 (Notizen, Spec); STORY-009 (Eintrag „Tabellenquelle nach Sitzungsstand“)

State confirmed after entry 2026-11-26 — Ablageort: eigener Cache (020699393e64)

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

## 2026-11-26 — Ablageort: eigener Cache

### Discussed

- Der Projektinhaber lehnt Option (a) (Einstellungen im Filterergebnis-Eintrag) ab: Die kürzere Lebensdauer (10 Minuten) passt nicht zu Einstellungen; der Filter würde nach Leerlauf aus dem Stand verschwinden, obwohl die Daten noch geladen sind. Stattdessen ein weiterer Cache neben den Datencaches, der auch weitere Fakten des Stands aufnehmen kann (Patienten, Analyse-IDs, Warnungen) und einen Zeitstempel wie der SNV-Cache hat.
- Folge: R-CACHE-1 (Filterergebnis hält nur die Identität) und R-CACHE-4 (SNV-Eintrag unveränderlich) bleiben unberührt; nötig ist eine neue Regel für den dritten Cache.
- Die TTLs beider Datencaches sind bereits in der Plugin-Konfiguration (`snv_cache.ttl_secs`, `filtered_cache.ttl_secs`, Datei und Umgebungsvariable, `TASK-026`); neu ist nur der Schlüssel für den neuen Cache.

### Decided

- Eigener dritter Cache für den Sitzungsstand; Lebensdauer in der Konfiguration.

### Open

- Siehe Kopf.
