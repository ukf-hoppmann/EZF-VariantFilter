# TASK-048 — Ein Cache je Sitzung mit Teilcaches und eigenen Timern

## State

- Goal/Status: Ziel und Konfigurationsform der Timer entschieden; Vorschläge für Zugriffsform, alte Schlüssel und Regelwortlaut liegen zur Entscheidung vor. (2026-11-27)
- Next step: Entscheidung des Inhabers zu den drei Vorschlägen; dann Aufteilung in Schritte prüfen und umsetzen. (2026-11-27)
- Open:
  - Alte Schlüssel in Sekunden (`snv_cache.ttl_secs`, `filtered_cache.ttl_secs`): Vorschlag nicht mehr lesen, Warnung mit dem neuen Schlüssel (2026-11-27)
  - Zugriffsform: Vorschlag ein Kern `SessionCache` mit drei schmalen Zugängen (`raw`, `filtered`, `table_view`), die die bisherigen Traits behalten (2026-11-27)
  - Wortlaut: Vorschlag neue Regel R-CACHE-6, geänderte R-CACHE-3, R-SEC-3, R-CONC-4, Umbenennungen in R-CACHE-1, -2, -4, -5, R-CONC-2 (Wortlaut im Eintrag „Vorschläge“) (2026-11-27)
- Decided:
  - Ein Cache je Sitzung mit Teilcaches `raw`, `filtered`, `table_view`, offen für `state` aus `TASK-038` (2026-11-26)
  - Jeder Teilcache hat einen eigenen Timer; konfigurierbar als ganze Zahl in Minuten oder `"session"` (= Sitzungs-Timer); ausgeliefert: Sitzungs-Timer 30 Minuten, alle Teilcaches `"session"` (2026-11-27)
  - Der Gesamt-Cache heißt `session`; Teilcaches `raw`, `filtered`, `table_view`, `state`; Einheit der Timer sind Minuten (2026-11-27)
  - Eine Sitzung mit laufendem Ladevorgang läuft nicht ab; ein nie geschlossenes Ticket bekommt eine Startzeit (`TASK-039`) (2026-11-26)
- References: STORY-007 (Notizen, Spec); TASK-038 (Notizen, Eintrag „Umfang entschieden“)

State confirmed after entry 2026-11-27 — Vorschläge: alte Schlüssel, Zugriffsform, Wortlaut (a654f02708f1)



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
