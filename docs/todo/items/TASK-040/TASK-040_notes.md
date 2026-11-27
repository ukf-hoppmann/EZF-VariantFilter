# TASK-040 — Endpunkt für den Sitzungsstand mit Doku und Tests bereitstellen

## State

- Goal/Status: Antwortform und Name entschieden; Umsetzungsplan steht zur Freigabe aus. (2026-11-27)
- Next step: Plan mit `TASK-039` zusammen vorlegen, nach der Freigabe umsetzen. (2026-11-27)
- Open:
  - Keine. (2026-11-27)
- Decided:
  - Endpunktname `GET /getSnvState` bleibt (Projektinhaber, 2026-11-27)
  - `status: "none"`: die übrigen Felder werden weggelassen, die Antwort ist ein getaggter Typ (Projektinhaber, 2026-11-27)
  - `loading` wird immer gesendet, auch als `false` (Projektinhaber, 2026-11-27)
  - Läuft das erste Laden noch: `status: "none"` mit `loading: true` (Projektinhaber, 2026-11-27)
  - Fehlt `state` bei vorhandenem `raw` (eigener Timer abgelaufen), gilt der Stand als `none` (Vorschlag von Claude, Standard `session` macht den Fall praktisch unmöglich, 2026-11-27)
  - `TASK-039` (`loading`, totes Ticket) wird zusammen mit diesem Task gebaut (2026-11-27)
- References: Spec STORY-007_spec.md; STORY-007; TASK-038; TASK-039

State confirmed after entry 2026-11-27 — Antwortform und Name (d246a0516274)

## 2026-11-27 — Antwortform und Name

### Discussed

- Offene Fragen aus `STORY-007` und `TASK-039` der Reihe nach vorgelegt: Name, Felder bei `none`, `loading: false`, erstes Laden mit laufendem Ticket. Der Projektinhaber hat alle vier wie vorgeschlagen entschieden.
- `StateCache::current` liefert die Fakten samt Eigentümerprüfung und erneuert die Timer; der Endpunkt braucht außerdem eine Lesemethode für das aktive Ticket (`TASK-039`).
- Fehlt `state`, obwohl `raw` da ist, melden wir `none`. Das ist ein Vorschlag von Claude und nicht ausdrücklich entschieden.

### Decided

- Siehe Kopf.

### Open

- Keine.
