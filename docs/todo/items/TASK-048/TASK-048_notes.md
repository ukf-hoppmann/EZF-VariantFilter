# TASK-048 — Ein Cache je Sitzung mit Teilcaches und eigenen Timern

## State

- Goal/Status: Umgesetzt in sechs Abschnitten, alle 410 Tests grün; wartet auf Bestätigung des Projektinhabers. (2026-11-27)
- Next step: Projektinhaber prüft und bestätigt; danach `TASK-038` (Teilcache `state`). (2026-11-27)
- Open:
  - Keine. (2026-11-27)
- Decided:
  - Ein Cache je Sitzung mit Teilcaches `raw`, `filtered`, `table_view`, offen für `state` aus `TASK-038` (2026-11-26)
  - Jeder Teilcache hat einen eigenen Timer in Minuten oder `"session"` (= Sitzungs-Timer); ausgeliefert: Sitzungs-Timer 30 Minuten, alle Teilcaches `"session"` (2026-11-27)
  - Der Gesamt-Cache heißt `session`; Teilcaches `raw`, `filtered`, `table_view`, `state`; Einheit Minuten (2026-11-27)
  - Eine Sitzung mit laufendem Ladevorgang läuft nicht ab; ein Ladeticket bekommt eine Startzeit und gilt nach dem Sitzungs-Timer als tot (2026-11-27)
  - Alte Schlüssel in Sekunden (`snv_cache.ttl_secs`, `filtered_cache.ttl_secs`) werden nicht mehr gelesen; sie wurden noch nicht genutzt, Warnung nennt den neuen Schlüssel (2026-11-27)
  - Zugriffsform: ein Kern `SessionCache` als Fassade; die Map liegt privat, die Anwendung sieht nur drei schmale Zugänge mit den bisherigen Traits; abhängige Teilcaches werden im Kern mitgeändert (2026-11-27)
  - Wortlaut der Architekturregeln freigegeben (neue R-CACHE-6; geändert R-CACHE-3, R-SEC-3, R-CONC-4; Umbenennungen in R-CACHE-1, -2, -4, -5, R-CONC-2), Eintrag „Vorschläge“; geschrieben wird er mit der Umsetzung, weil er neue Typen und Tests nennt (2026-11-27)
  - Keine Aufteilung in Backlog-Tasks: Die Arbeit passt in eine Sitzung, die Schichten sind Abschnitte des Plans (2026-11-27)
- References: STORY-007 (Notizen, Spec); TASK-038 (Notizen, Eintrag „Umfang entschieden“)

State confirmed after entry 2026-11-27 — Umsetzung (733d889bf722)





## 2026-11-27 — Timer je Teilcache

### Discussed

- Ursprünglich: gemeinsamer Sitzungs-Timer, nur abgeleitete Teilcaches mit eigenem kürzeren Timer. Der Inhaber ändert das Ziel: Jeder Teilcache hat einen eigenen, einzeln konfigurierbaren Timer; `"default"` übernimmt den Sitzungs-Timer. Ausgeliefert wird nur der Sitzungs-Timer mit 30 Minuten.
- Folgen: Filterergebnis und Tabellenansicht leben standardmäßig 30 statt 10 Minuten. Ein Teilcache-Timer länger als der Sitzungs-Timer wirkt nicht (der Sitzungs-Timer löscht alles); das wird beim Lesen der Konfiguration gemeldet. Läuft `raw` allein ab, gehen die davon abhängigen Teilcaches mit, weil sie ohne Datensatz nichts bedeuten. Die Werte sind Minuten (bisher Sekunden), die Parser der Einstellungen müssen zusätzlich `"default"` verstehen.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-11-27 — Minuten und `"session"`

### Discussed

- Einheit: Minuten statt Sekunden gefällt dem Inhaber; der Wert `"default"` ist missverständlich. Besser: der Gesamt-Cache heißt `session`, und ein Teilcache folgt ihm mit dem Wert `"session"`. Der Wert sagt so, an wessen Timer sich der Teilcache hält.
- Folge: Die Schlüssel der Datei und der Umgebungsvariablen heißen nach den Teilcaches (`raw`, `filtered`, `table_view`, `state`) und `session`; der Parser versteht ganze positive Zahlen und `"session"`. Die bisherigen Schlüssel in Sekunden bleiben als Frage offen.

### Decided

- Einheit Minuten; Wert `"session"` statt `"default"`; Gesamt-Cache heißt `session`.

### Open

- Siehe Kopf.

## 2026-11-27 — Vorschläge: alte Schlüssel, Zugriffsform, Wortlaut

### Discussed

- Alte Schlüssel. Heute: `snv_cache.ttl_secs` und `filtered_cache.ttl_secs` (Sekunden, Datei und Umgebungsvariable `VARIANT_FILTER_SNV_CACHE_TTL_SECS`, `VARIANT_FILTER_FILTERED_CACHE_TTL_SECS`). Optionen: (a) nicht mehr lesen, Warnung nennt den neuen Schlüssel (Vorbild: der entfernte `snv_cache.max_bytes` wird mit „unknown key“ gemeldet); (b) automatisch in Minuten umrechnen: verwirft Rundungsfehler still (90 s wären 1,5 Minuten); (c) beide Formen lesen: zwei Wahrheiten. Empfehlung (a).
- Zugriffsform. Heute drei getrennte Stores mit je eigener Sperre, Sitzungsliste und Eigentümerprüfung. Vorschlag: ein Kern `SessionCache` (`Application/session_cache.rs`) mit einer Sperre und einer Map `session_id → SessionEntry`. Der Eintrag hält den Eigentümer, den Sitzungs-Zeitstempel, die Ladeverwaltung (Versuchszähler, Generation, aktives Ticket mit Startzeit) und je Teilcache einen Platz mit Wert und eigenem Zeitstempel. Die Anwendung sieht drei schmale Zugänge, die die bisherigen Traits behalten (`SnvCacheStore`, `FilteredResultCacheStore`, `TableViewCacheStore`): Api und Engine ändern sich kaum, Tests wechseln nur das Erzeugen. Ein gemeinsamer Aufruf zum gleichzeitigen Veröffentlichen mehrerer Teilcaches kommt mit `TASK-038` dazu. Verworfen: ein einziger breiter Trait (jede Funktion kennt alle Teilcaches) und drei Stores, die einander kennen (Eigentümer und Zeit doppelt).
- Ablauf: Jeder Zugriff räumt zuerst ab. Ein Teilcache mit Wert `"session"` läuft nie allein ab, sondern mit dem Eintrag; ein Teilcache mit Minuten läuft nach seinem eigenen Zeitstempel ab. Läuft `raw` ab, werden `filtered` und `table_view` mit gelöscht. Ein neues Laden ersetzt `raw` und löscht die anderen im selben Schritt. Ein Schreibzugriff mit einer anderen Generation als der aktuellen von `raw` wird verworfen (ein Filterlauf, der nach einem neuen Laden fertig wird). Lesen und erfolgreiches Schreiben erneuern Teilcache- und Sitzungs-Zeitstempel. Ein Ladeticket bekommt eine Startzeit und gilt nach dem Sitzungs-Timer als tot.
- Konfiguration: Abschnitte `session` (`ttl_minutes`, `max_sessions`), `raw`, `filtered`, `table_view` (je `ttl_minutes`; `filtered` und `table_view` behalten ihr `max_bytes`); Wert `"session"` oder eine ganze Zahl; Umgebungsvariablen `VARIANT_FILTER_SESSION_TTL_MINUTES`, `VARIANT_FILTER_RAW_TTL_MINUTES` usw.
- Wortlaut (Vorschlag, nicht freigegeben):
  - **R-CACHE-6 (neu):** „Session data lives in one session cache: one entry per `session_id`, with one owner (`user_id`) and the sub-caches `raw` (the loaded dataset with its lookup data), `filtered` (the filtered result) and `table_view` (the table view). Further sub-caches MAY be added. A sub-cache holds at most one value per session. The entry has one idle timer, the session timer; each sub-cache has its own idle timer, a number of minutes or `session`, which stands for the session timer. A read or a successful write refreshes the timer of its sub-cache and the session timer. When the session timer runs out the whole entry is removed, unless a load is in progress; when a sub-cache timer runs out only that sub-cache is cleared. A new load replaces `raw` and clears every other sub-cache in the same step; so does the expiry of `raw`. A load ticket older than the session timer is dead: it neither keeps the entry alive nor counts as a load in progress. A timer longer than the session timer has no effect and is reported when the settings are read. Enforced by: `tests/implementation/unit/session_cache.rs`.“
  - **R-CACHE-3 (geändert):** „A filtered result is valid only for the load generation of the `raw` dataset it was built from. If `raw` has another generation or is gone, the result counts as not found; it is never combined with another dataset. A write that carries another generation than the current `raw` is dropped. The owner check of R-SEC-3 applies to every sub-cache.“
  - **R-SEC-3 (geändert):** „Cached data is returned only when both `session_id` and `user_id` match the owner of the session entry. The check is made once, in the session cache, for every sub-cache.“
  - **R-CONC-4 (geändert):** „Session state is bounded by the session timer, the sub-cache timers and the number of sessions (`SessionCachePolicy`) and cleared in `on_session_closed` and `on_unload`; in-flight loads are not evicted. The `raw` sub-cache has deliberately no byte budget …“ (Rest unverändert).
  - **Nur Umbenennung, keine Bedeutungsänderung:** R-CACHE-1 („filtered-result cache“ → „`filtered` sub-cache“), R-CACHE-2 und R-CACHE-4 („SNV cache“ → „`raw` sub-cache“), R-CACHE-5 („table view cache“ → „`table_view` sub-cache“), R-CONC-2 (Dateipfad `Application/session_cache.rs`); die Namen der erzwingenden Tests ziehen mit.

### Decided

- Nichts.

### Open

- Siehe Kopf.

## 2026-11-27 — Entscheidungen zu Schlüsseln, Fassade und Wortlaut

### Discussed

- Die alten Schlüssel wurden noch nicht aktiv genutzt; kein Migrationsproblem.
- Zugriffsform: Der Inhaber beschreibt sie als Map `Sitzungs-ID → { raw, filtered, … }`, bei der nur Bereiche herausgegeben werden und eine Änderung an `raw` die abhängigen Teilcaches mitändert. Das ist eine Fassade: der Kern hält die Map privat, gelesen, geschrieben und geändert wird nur über ihre Zugriffe; jede Funktion kennt nur den Teil, den sie braucht. Folge: Regeln wie R-CACHE-3 (Gültigkeit je Generation, Löschen abhängiger Teile) stehen an einer Stelle und sind dort prüfbar.
- Der Wortlaut wird übernommen. Die Architekturdatei wird zusammen mit der Umsetzung geändert, weil die Regeln neue Typen (`SessionCachePolicy`) und einen neuen Test (`session_cache.rs`) nennen; vorher würde die Datei etwas fordern, das es nicht gibt.
- Aufteilung geprüft (Skill Zerlegung): ein Task, der in eine Sitzung passt (etwa 770 Zeilen in drei Cache-Dateien); die Schichten sind Abschnitte des Umsetzungsplans, keine Backlog-Tasks.

### Decided

- Siehe Kopf.

### Open

- Keine.

## 2026-11-27 — Umsetzung

### Discussed

- Umsetzungsplan mit sechs Abschnitten vom Projektinhaber freigegeben; die drei Caches wurden einer nach dem anderen durch Zugänge des neuen Kerns `Application/session_cache/` ersetzt (§1 `raw`, §2 `filtered`, §3 `table_view`), danach Konfiguration (§4), Architekturregeln und Doku (§5), Integration (§6).
- Verhalten, das sich gegenüber den alten Caches ändert: Filterergebnis und Tabellensicht haben keine eigene Sitzungsgrenze mehr, nur noch `session.max_sessions`; ein Schreibzugriff mit veralteter Generation oder ohne Sitzung wird still verworfen (vorher als „nicht gefunden“ beim Lesen); ein Schreibzugriff eines anderen Nutzers ist ein `OwnerMismatch`; ein Ladeticket älter als der Sitzungs-Timer ist tot (ein sehr langer Ladevorgang scheitert dann beim Veröffentlichen mit „Ticket unbekannt“); die Tabellensicht hat mit `table_view.max_bytes` einen eigenen Schlüssel (vorher der Wert von `filtered_cache`); Standardlaufzeit von Filterergebnis und Tabellensicht ist 30 statt 10 Minuten.
- Die Prüfung der Architekturregeln hat eine neue Probe für R-CACHE-6 (keine zweite Session-Map außerhalb des Moduls); sie wurde mit einer absichtlich falschen Zeile auf Wirksamkeit geprüft.
- Abweichung vom Plan: In §1 und §2 entstand der Code vor den neuen Tests; die vorhandenen Tests der alten Caches liefen dabei von Anfang an unverändert gegen die neuen Zugänge und bestätigten das alte Verhalten.
- Nicht geprüft: ein Ablauf mit echten Timern über die Endpunkte (die Mindesteinheit der Konfiguration ist eine Minute; die Timer sind auf Cache-Ebene mit Millisekunden getestet), und die als `ignored` markierten Benchmarks.

### Decided

- Siehe Kopf.

### Open

- Keine.
