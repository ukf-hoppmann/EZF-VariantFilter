# TASK-039 — Laufenden Ladevorgang im Sitzungsstand anzeigen

## State

- Goal/Status: Wird mit dem Endpunkt (`TASK-040`) gebaut; Ticket-Grenze und Antwortform entschieden, Plan steht zur Freigabe aus. (2026-11-27)
- Next step: Zusammen mit `TASK-040` planen und umsetzen. (2026-11-27)
- Open:
  - Keine. (2026-11-27)
- Decided:
  - `loading` wird immer gesendet (auch `false`); ein laufendes erstes Laden meldet `status: "none"` mit `loading: true` (Projektinhaber, 2026-11-27)
  - `loading` wird jetzt gebaut, nicht später (2026-11-27)
  - Ein Ladeticket bekommt eine Startzeit und gilt nach dem Sitzungs-Timer des Sitzungs-Caches (`TASK-048`) als tot; ein totes Ticket hält die Sitzung nicht mehr am Leben und wird nicht als `loading` gemeldet (2026-11-27)
- References: STORY-007 (Notizen, Spec); TASK-040; TASK-048

State confirmed after entry 2026-11-27 — Antwortform von `loading` (4e0c5a82e29e)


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

## 2026-11-27 — Antwortform von `loading`

### Discussed

- Die beiden offenen Fragen wurden dem Projektinhaber vorgelegt (Vorschlag: immer senden; erstes Laden als `none` mit `loading: true`). Der Cache speichert die Startzeit des Tickets schon; `prune` behält Sitzungen mit Ticket aber noch unbegrenzt, das ist Kriterium 2.

### Decided

- `loading` wird immer gesendet; erstes Laden: `status: "none"` mit `loading: true` (Projektinhaber).

### Open

- Keine.
