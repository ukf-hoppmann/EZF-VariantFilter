# TASK-038 — Sitzung merkt sich, was geladen wurde und welcher Filter gilt

## State

- Goal/Status: Wartet auf `TASK-048` (Sitzungs-Cache mit Teilcaches); danach kommt der Teilcache `state` dazu. (2026-11-26)
- Next step: `TASK-048` besprechen und umsetzen; dann `state` mit Patienten, Analyse-IDs, Warnungen und angewendetem Filter ergänzen. (2026-11-26)
- Open:
  - Wortlaut der Architekturregeln für den Sitzungs-Cache und den Teilcache `state`; die Regeln R-CACHE-1 bis -5 und R-SEC-3 ändert `TASK-048` (2026-11-26)
- Decided:
  - Filtersettings werden Teil des Caches; Voraussetzung für die Tabellenquelle nach Sitzungsstand (`STORY-009`) (2026-11-25)
  - Ein Weg zurück auf ungefiltert wird mitgeplant: aktiver Reset = Filtersettings = none, danach ist die Quelle `loaded`; ein leerer `FilterSettings` wird nicht als Reset behandelt (2026-11-25)
  - Die angewendeten Einstellungen liegen nicht im Filterergebnis-Eintrag, weil dessen kürzere Lebensdauer nicht zu Einstellungen passt (2026-11-26)
  - Zielbild des Inhabers: eine Map `Sitzungs-ID → { Rohdaten, gefiltert, weitere Fakten }`; ein gemeinsamer Sitzungs-Timer löscht bei Ablauf den ganzen Eintrag; Teilcaches (z. B. Filter) können eigene, kürzere Timer haben und werden dann einzeln gelöscht. Standard des Sitzungs-Timers: 30 Minuten (2026-11-26)
  - `state` ist ein Teilcache des Sitzungs-Cache-Kerns und wird nur über dessen Fassade gelesen und geschrieben; Filterergebnis und Stand werden über einen gemeinsamen Aufruf veröffentlicht (Spec `TASK-048`) (2026-11-27)
  - Lebensdauern sind in der Plugin-Konfiguration einstellbar (2026-11-26)
  - Lade-Fakten (Patienten, Analyse-IDs, Warnungen) als ein typisierter Block mit denselben Typen wie die Ladeantwort (2026-11-26)
  - Ein Filterlauf baut zuerst die Antwort und veröffentlicht erst am Ende; ein fehlgeschlagener Lauf ändert nichts (2026-11-26)
  - Das Lesen des Stands erneuert die Lebensdauer; die Oberfläche fragt nur ab, solange der Datentab aktiv ist (2026-11-26)
  - Der Sitzungs-Cache wird zuerst als eigener Task `TASK-048` gebaut; `TASK-038` hängt von ihm ab und ergänzt den Teilcache `state` (2026-11-26)
  - Teilcaches: `raw`, `filtered`, `table_view`, `state`; `raw` hängt nur am Sitzungs-Timer, `filtered` und `table_view` haben kürzere eigene Timer; eine Sitzung mit laufendem Ladevorgang läuft nicht ab, ein nie geschlossenes Ticket bekommt eine Startzeit (2026-11-26)
- References: STORY-007 (Notizen, Spec); STORY-009 (Eintrag „Tabellenquelle nach Sitzungsstand“); TASK-048

State confirmed after entry 2026-11-26 — Umfang entschieden (b061dd03ac41)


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

## 2026-11-26 — Sitzungs-Cache, Entscheidungen zu Form, Reihenfolge und Lebensdauer

### Discussed

- Form der Lade-Fakten: ein typisierter Block mit den Typen aus `Domain/SnvLoad.rs`; Antwort beim Laden und Sitzungsstand entstehen aus denselben Daten. `variant_count` und `annotation_names` werden aus dem Dataset abgeleitet.
- Reihenfolge im Filterlauf: erst Antwort bauen, dann veröffentlichen; so ändert ein fehlgeschlagener Lauf nichts.
- Lesen und Lebensdauer: Der Inhaber will, dass das Lesen des Stands die Lebensdauer erneuert, solange gearbeitet wird; ist der Datentab nicht aktiv, soll nichts erneuert werden. Das Backend kennt den Tab nicht: die Oberfläche fragt nur ab, solange der Datentab aktiv ist.
- Zielbild des Inhabers: ein Cache je Sitzung mit Teilcaches und gemeinsamem Sitzungs-Timer. Folgen: heute sind SNV-, Filterergebnis- und Tabellenansicht-Cache drei getrennte Caches mit eigenen Lebensdauern, Sitzungsgrenzen und Sperren; ein Sitzungs-Cache würde sie vereinen. Vorteile: Zuordnung zur Sitzung ist klar, ein neues Laden löscht abhängige Teilcaches in einem Schritt, Filterergebnis und Stand lassen sich unter einer Sperre gemeinsam veröffentlichen. Aufwand: berührt R-CACHE-1 bis -5 und R-SEC-3, die Konfiguration und die Tests der drei Caches.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-11-26 — Umfang entschieden

### Discussed

- Fünf Punkte zum Sitzungs-Cache vorgelegt: Reihenfolge, Tabellenansicht-Cache als vierter Teilcache, Rohdaten ohne eigenen Timer, Name `state`, laufendes Laden.

### Decided

- Alle fünf Punkte wie empfohlen angenommen; der Umbau läuft als eigener Task `TASK-048` unter `STORY-007`, `TASK-038` hängt davon ab.

### Open

- Siehe Kopf.
