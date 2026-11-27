# TASK-040 — Endpunkt für den Sitzungsstand mit Doku und Tests bereitstellen

## State

- Goal/Status: Umgesetzt und getestet (453 Tests grün, Commit c1f290a); wartet auf die Bestätigung des Projektinhabers. (2026-11-27)
- Next step: Der Projektinhaber bestätigt `Completed`; die Oberfläche stellt von ihrem Mockup auf `/getSnvState` um. (2026-11-27)
- Open:
  - Keine. (2026-11-27)
- Decided:
  - Endpunktname `GET /getSnvState` bleibt (Projektinhaber, 2026-11-27)
  - `status: "none"`: die übrigen Felder werden weggelassen, die Antwort ist ein getaggter Typ (Projektinhaber, 2026-11-27)
  - `loading` wird immer gesendet, auch als `false` (Projektinhaber, 2026-11-27)
  - Läuft das erste Laden noch: `status: "none"` mit `loading: true` (Projektinhaber, 2026-11-27)
  - Fehlt `state` bei vorhandenem `raw` (eigener Timer abgelaufen), gilt der Stand als `none` (Vorschlag von Claude, Standard `session` macht den Fall praktisch unmöglich, 2026-11-27)
  - Plan vom Projektinhaber freigegeben und umgesetzt: ein Schnappschuss unter einer Sperre (`StateCacheStore::snapshot`), Antwort in `Application/session_state.rs`, Handler in `Api` (2026-11-27)
  - `TASK-039` (`loading`, totes Ticket) wird zusammen mit diesem Task gebaut (2026-11-27)
- References: Spec STORY-007_spec.md; STORY-007; TASK-038; TASK-039

State confirmed after entry 2026-11-27 — Umsetzung (0ce00051ae52)

## 2026-11-27 — Antwortform und Name

### Discussed

- Offene Fragen aus `STORY-007` und `TASK-039` der Reihe nach vorgelegt: Name, Felder bei `none`, `loading: false`, erstes Laden mit laufendem Ticket. Der Projektinhaber hat alle vier wie vorgeschlagen entschieden.
- `StateCache::current` liefert die Fakten samt Eigentümerprüfung und erneuert die Timer; der Endpunkt braucht außerdem eine Lesemethode für das aktive Ticket (`TASK-039`).
- Fehlt `state`, obwohl `raw` da ist, melden wir `none`. Das ist ein Vorschlag von Claude und nicht ausdrücklich entschieden.

### Decided

- Siehe Kopf.

### Open

- Keine.

## 2026-11-27 — Umsetzung

### Discussed

- Der Projektinhaber hat den Plan freigegeben. Das Verwerfen toter Tickets stand schon in `prune` (`TASK-048`), nur die Lesemethode fehlte.
- Ein Schnappschuss (`loading`, Datensatz-Eintrag, `state`) unter einer Sperre ersetzt drei einzelne Lesezugriffe: kein Leser sieht einen Datensatz ohne `state`, und `loading` passt zum selben Zeitpunkt.
- Der Fake-Host kann kein Laden offen halten und der kleinste einstellbare Timer ist eine Minute; Ablauf und `loading` sind deshalb auf Cache-Ebene mit Millisekunden getestet, der Endpunkt über den echten Lade- und Filterweg.

### Decided

- Siehe Kopf.

### Open

- Keine.
