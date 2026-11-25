# TASK-039 — Laufenden Ladevorgang im Sitzungsstand anzeigen

## State

- Goal/Status: Vorbereitet, optional („wenn ohne großen Aufwand“), noch nicht besprochen. (2026-11-25)
- Next step: Entscheiden, wie ein nie beendetes Ticket behandelt wird, dann ob es mit dem Endpunkt oder später gebaut wird. (2026-11-25)
- Open:
  - Umgang mit einem nie beendeten Ticket (Begrenzung nach Alter, oder Startzeit melden und die Oberfläche entscheiden lassen) (2026-11-25)
  - Ob `loading: false` gesendet wird, wenn nichts läuft (2026-11-25)
  - Ob ein laufender Ladevorgang ohne geladenen Eintrag `status: "none"` mit `loading: true` meldet (2026-11-25)
- Decided:
  - Noch nichts (2026-11-25)
- References: STORY-007 (Notizen, Spec)

State confirmed after entry 2026-11-25 — Vorbereitung (5ca6870de1fb)

## 2026-11-25 — Vorbereitung

### Discussed

- `SessionState.active_ticket` hält den laufenden Ladevorgang bereits; `begin_load` setzt es, `publish` und `abort_load` löschen es. Der Cache hat keine Lesemethode dafür.
- `prune_expired` behält jede Sitzung mit aktivem Ticket. Ein Ticket, das eine verlorene Anfrage zurückgelassen hat, würde die Sitzung also für immer am Leben und „lädt“ halten. R-CONC-5 (Abbruch endet mit `abort_load`) deckt den normalen Abbruch ab, nicht einen Absturz.
- Optionen: dem Ticket eine Startzeit geben und `loading` nach einer Grenze nicht mehr melden; oder `loading_since` melden und die Oberfläche entscheiden lassen. Ein neuer Ladevorgang ersetzt ein altes Ticket ohnehin (`begin_load` überschreibt es).

### Decided

- Nichts.

### Open

- Siehe Kopf.
