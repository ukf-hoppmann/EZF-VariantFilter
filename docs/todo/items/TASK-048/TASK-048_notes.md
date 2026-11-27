# TASK-048 — Ein Cache je Sitzung mit Teilcaches und eigenen Timern

## State

- Goal/Status: Angelegt, Ziel und Konfigurationsform der Timer entschieden; Umsetzung noch nicht besprochen. (2026-11-27)
- Next step: Zugriffsform auf die Teilcaches und den Umgang mit den alten Konfigurationsschlüsseln besprechen; dann Wortlaut der Architekturregeln zur Freigabe. (2026-11-27)
- Open:
  - Umgang mit den bisherigen Schlüsseln in Sekunden (`snv_cache.ttl_secs`, `filtered_cache.ttl_secs`) (2026-11-27)
  - Wortlaut der Architekturregeln (R-CACHE-1 bis -5, R-SEC-3) (2026-11-27)
- Decided:
  - Ein Cache je Sitzung mit Teilcaches `raw`, `filtered`, `table_view`, offen für `state` aus `TASK-038` (2026-11-26)
  - Jeder Teilcache hat einen eigenen Timer; konfigurierbar als ganze Zahl in Minuten oder `"session"` (= Sitzungs-Timer); ausgeliefert: Sitzungs-Timer 30 Minuten, alle Teilcaches `"session"` (2026-11-27)
  - Der Gesamt-Cache heißt `session`; Teilcaches `raw`, `filtered`, `table_view`, `state`; Einheit der Timer sind Minuten (2026-11-27)
  - Eine Sitzung mit laufendem Ladevorgang läuft nicht ab; ein nie geschlossenes Ticket bekommt eine Startzeit (`TASK-039`) (2026-11-26)
- References: STORY-007 (Notizen, Spec); TASK-038 (Notizen, Eintrag „Umfang entschieden“)

State confirmed after entry 2026-11-27 — Minuten und `"session"` (a150b80c6ba7)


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
