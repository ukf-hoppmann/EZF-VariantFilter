# TASK-038 — Sitzung merkt sich, was geladen wurde und welcher Filter gilt

## State

- Goal/Status: Implemented and verified (438 tests pass); awaiting the owner's confirmation. (2026-11-27)
- Next step: The owner confirms `Completed`; `TASK-040` then reads `state`. (2026-11-27)
- Open:
  - Keine. (2026-11-27)
- Decided:
  - Implementation details without visible effect (Claude's choice): a filter write that finds no `state` (own timer expired alone) still writes the result and skips the applied filter; the reset leaves the filtered result alone (2026-11-27)
  - Wortlaut der Ergänzung von R-CACHE-6 für `state` und Schlüssel `state.ttl_minutes` (Standard `session`) freigegeben; geschrieben wird er mit der Umsetzung (Projektinhaber, 2026-11-27)
  - Felder von `state`: Patienten, Warnungen und Filter gespeichert; `load_id`, `generation`, `loaded_at` aus `raw`; `variant_count`, `annotation_names` abgeleitet (Projektinhaber, 2026-11-27)
  - Umsetzungsdetail ohne sichtbare Wirkung (Wahl von Claude, der Inhaber muss nichts entscheiden): `publish` nimmt die Lade-Fakten mit, damit `raw` und `state` unter einer Sperre entstehen; Filterergebnis und Filter schreibt eine Methode am Zugang `filtered` (2026-11-27)
  - Ziel und Abschlusskriterien an den Teilcache `state` angepasst; Wortlaut-Entscheidung zu R-CACHE-1 entfällt, weil `state` ein eigener Teilcache ist (2026-11-27)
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
- References: Spec TASK-038_spec.md; STORY-007 (Notizen, Spec); STORY-009 (Eintrag „Tabellenquelle nach Sitzungsstand“); TASK-048 (Notizen, Spec)

State confirmed after entry 2026-11-27 — Implementation (fe067d5dd205)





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

## 2026-11-27 — Ziel und Abschlusskriterien angepasst

### Discussed

- Die alten Kriterien nannten die Einstellungen im Filterergebnis und eine Änderung von R-CACHE-1. Beides ist durch die Entscheidungen vom 26.11. überholt (eigener Teilcache `state`). Der Projektinhaber hat die Anpassung beauftragt.
- Bereits entschieden (Kopf, Spec von `STORY-007`): `state` hält Lade-Fakten und angewendeten Filter und lebt mit der Sitzung; Filterlauf baut erst die Antwort, veröffentlicht am Ende; gemeinsamer Aufruf für Filterergebnis und Stand. Nicht entschieden: der Wortlaut der Ergänzung für `state` in R-CACHE-6 (die freigegebene Fassung nennt nur „weitere Teilcaches dürfen ergänzt werden“) und die Form der Aufrufe.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-11-27 — Felder, Veröffentlichen beim Laden und Filtern

### Discussed

- Felder von `state`: vom Inhaber bestätigt (Kopf).
- Gemeinsamer Aufruf beim Filtern und Veröffentlichen beim Laden: Die Entscheidung dahinter ist schon getroffen (Filterlauf baut zuerst die Antwort, schreibt Filterergebnis und Stand gemeinsam; `STORY-007`, Spec, und Kopf). Was bleibt, ist die Form des Aufrufs. Auswirkung für den Inhaber: keine sichtbare; es entscheidet nur, ob jemals ein Zwischenzustand zu sehen ist (neues Ergebnis mit alten Einstellungen, oder Daten ohne Patienten). Alternativen: (a) zwei getrennte Aufrufe nacheinander: einfacher, aber ein Fenster mit Zwischenzustand, und ein Fehler zwischen beiden lässt Ergebnis und Einstellungen auseinanderlaufen; (b) Einstellungen im Filterergebnis: schon verworfen (kürzere Lebensdauer). Gewählt: ein gemeinsamer Aufruf; Kosten: `publish` bekommt einen Parameter, etwa 20 Teststellen ändern sich.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-11-27 — Wortlaut freigegeben

### Discussed

- Der Entwurf der Ergänzung von R-CACHE-6 aus der Spec wurde vom Inhaber angenommen.

### Decided

- Siehe Kopf.

### Open

- Keine.


## 2026-11-27 — Implementation

### Discussed

- Done in four commits (load, filter run, timer, architecture and docs) on `Development`; `state` is created with `raw` in `publish` (new parameter `LoadFacts`), written with the result by `FilteredResultCacheStore::publish_with_applied`, reset by `StateCacheStore::clear_applied_filter`, timed by `state.ttl_minutes`, and cleared with `raw`. R-CACHE-6 got the approved wording.
- Deviations and small choices: (1) `filter_snv_data` builds the response first and moves the id list into the entry (no clone). (2) The filtered cache's `publish_with_applied` drops the applied filter, not the result, when the session has no `state` any more (possible only with an own state timer that ran out alone). (3) The reset leaves the filtered result in place; it is the table source (STORY-009) that must read `filter = none` as `loaded`. (4) `state` reports a poisoned lock as `SnvCacheFailed`; no new error entry. (5) The notes head is written in English now because `docs.language` is `en`; the older lines stay as they were.
- Not tested: the failure path of a filter run at the endpoint (a failed response build changes nothing) — the response build cannot be made to fail from outside, so only the cache-level guarantees (owner, generation, budget errors change neither) are tested; the state through the plugin endpoints is not possible before `TASK-040`; the benchmarks marked `ignored` were not run. `cargo clippy --all-targets` reports warnings only in files this task did not touch.

### Decided

- See the head.

### Open

- None.
