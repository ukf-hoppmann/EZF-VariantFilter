# TASK-039 — Laufenden Ladevorgang im Sitzungsstand anzeigen

## State

- Goal/Status: Wird jetzt mit dem Endpunkt gebaut (Entscheidung 2026-11-27); Ticket-Grenze festgelegt, Rest noch nicht besprochen. (2026-11-27)
- Next step: Entscheiden, wie ein nie beendetes Ticket behandelt wird, dann ob es mit dem Endpunkt oder später gebaut wird. (2026-11-25)
- Open:
  - Ob `loading: false` gesendet wird, wenn nichts läuft (2026-11-25)
  - Ob ein laufender Ladevorgang ohne geladenen Eintrag `status: "none"` mit `loading: true` meldet (2026-11-25)
- Decided:
  - `loading` wird jetzt gebaut, nicht später (2026-11-27)
  - Ein Ladeticket bekommt eine Startzeit und gilt nach dem Sitzungs-Timer des Sitzungs-Caches (`TASK-048`) als tot; ein totes Ticket hält die Sitzung nicht mehr am Leben und wird nicht als `loading` gemeldet (2026-11-27)
- References: STORY-007 (Notizen, Spec); TASK-048

State confirmed after entry 2026-11-27 — Entscheidungen aus TASK-048 (94b695cb3d17)


## 2026-11-25 — Vorbereitung

### Discussed

- `SessionState.active_ticket` hält den laufenden Ladevorgang bereits; `begin_load` setzt es, `publish` und `abort_load` löschen es. Der Cache hat keine Lesemethode dafür.
- `prune_expired` behält jede Sitzung mit aktivem Ticket. Ein Ticket, das eine verlorene Anfrage zurückgelassen hat, würde die Sitzung also für immer am Leben und „lädt“ halten. R-CONC-5 (Abbruch endet mit `abort_load`) deckt den normalen Abbruch ab, nicht einen Absturz.
- Optionen: dem Ticket eine Startzeit geben und `loading` nach einer Grenze nicht mehr melden; oder `loading_since` melden und die Oberfläche entscheiden lassen. Ein neuer Ladevorgang ersetzt ein altes Ticket ohnehin (`begin_load` überschreibt es).

### Decided

- Nichts.

### Open

- Siehe Kopf.

## 2026-11-27 — Entscheidungen aus TASK-048

### Discussed

- Der Inhaber will `loading` jetzt. Eine Sitzung mit laufendem Ladevorgang läuft im Sitzungs-Cache (`TASK-048`) nicht ab; damit ein nie geschlossenes Ticket das nicht für immer erzwingt, bekommt es eine Startzeit und gilt nach dem Sitzungs-Timer als tot (kein neuer Konfigurationswert).

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.
