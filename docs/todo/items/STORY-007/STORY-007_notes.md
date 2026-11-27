# STORY-007 — Aktuellen Stand der Sitzung abfragen: Was ist geladen, welcher Filter gilt?

## State

- Goal/Status: Alle Kinder bestätigt (`TASK-038`, `TASK-039`, `TASK-040`, `TASK-048`); die Abschlusskriterien sind erfüllt, die Story wartet auf die Bestätigung. (2026-11-27)
- Next step: Der Projektinhaber bestätigt `Completed` für die Story. (2026-11-27)
- Open:
  - Keine. (2026-11-27)
- Decided:
  - Das Backend wird nur vorbereitet; der Projektinhaber bespricht jeden Eintrag vor der Umsetzung (2026-11-25)
  - Die Oberfläche baut zuerst gegen ein Mockup; das Backend zieht nach (2026-11-25)
  - Ein Cache je Sitzung (`TASK-048`) mit Teilcaches `raw`, `filtered`, `table_view`, `state`; Sitzungs-Timer 30 Minuten, jeder Teilcache hat einen eigenen Timer in Minuten oder `"session"` (2026-11-27)
  - Die angewendeten Filtereinstellungen und die Lade-Fakten liegen im Teilcache `state` (`TASK-038`), nicht im Filterergebnis; der Filter verschwindet so nicht vor den Daten (2026-11-27)
  - Ein Filterlauf baut zuerst die Antwort und veröffentlicht erst am Ende; ein fehlgeschlagener Lauf ändert den Stand nicht (2026-11-27)
  - Das Lesen des Stands erneuert die Lebensdauer; die Oberfläche fragt nur ab, solange der Datentab aktiv ist (2026-11-27)
  - `loading` wird jetzt gebaut (`TASK-039`) (2026-11-27)
  - Endpunktname `GET /getSnvState` bleibt; bei `status: "none"` fehlen die übrigen Felder; `loading` wird immer gesendet; ein laufendes erstes Laden meldet `status: "none"` mit `loading: true` (Projektinhaber, 2026-11-27)
  - Kein neuer Eintrag im gemeinsamen Fehler-Enum: ein fremder Eigentümer nutzt `OwnerMismatch` (403 `variant_filter_owner_mismatch`) (2026-11-25)
- References: Spec STORY-007_spec.md; TASK-038, TASK-039, TASK-040, TASK-048

State confirmed after entry 2026-11-27 — Kinder bestätigt, Abschlusskriterien geprüft (a6f82e01101f)


## 2026-11-25 — Anfrage der Oberfläche und Codeprüfung

### Discussed

- Die Oberfläche (ihre Story `STORY-026`, Filtermaske `STORY-025`; das sind IDs des UI-Backlogs, nicht dieses Backlogs) fragt das Backend nach dem Neuladen der Seite und jedes Mal, wenn ein Tab in den Vordergrund kommt: Was ist geladen, welcher Filter gilt? Der fachliche Stand liegt nur im Backend (UI-Regel 4).
- Codeprüfung. Vorhanden: Der SNV-Cache-Eintrag hält `load_id`, `generation`, `patient_ids`, `created_at`, das Dataset und die Lookups; Variantenzahl und Annotationsnamen lassen sich ableiten. Es fehlt: Die Analyse-ID je Patient und die Warnungen werden nur einmal in der Antwort von `/loadSnvData` zurückgegeben. Der Filterergebnis-Eintrag hält nur den Fingerprint der Einstellungen (ein serialisierter JSON-String, ein Cache-Schlüssel, kein Vertrag).
- Optionen für die angewendeten Einstellungen: (a) Einstellungen im Filterergebnis-Eintrag: einfach, die Prüfung der Generation setzt sie bei einem neuen Laden zurück, ein fehlgeschlagener Lauf veröffentlicht nichts; der Wortlaut von R-CACHE-1 muss geändert werden, weil die Regel aufzählt, was dieser Eintrag hält. (b) Einstellungen im SNV-Eintrag: verworfen, der Eintrag ist nach der Veröffentlichung unveränderlich (R-CACHE-4), der Filter ändert sich aber später. (c) den Fingerprint zurückparsen: verworfen, er ist ein Schlüssel und kein stabiler Vertrag.
- Empfehlung: (a), und in Kauf nehmen, dass der Filter nach Ablauf des Filterergebnisses als `null` gemeldet wird: `/getSnvTable` würde dann ohnehin mit 404 antworten.
- `loading` ist grundsätzlich billig: Die Sitzung hält das aktive Ladeticket schon. Risiko: Ein nie geschlossenes Ticket hält die Sitzung für immer im Zustand „lädt“, weil Sitzungen mit aktivem Ticket nicht aufgeräumt werden.
- Ein Detail von `filter_snv_data`: Das Ergebnis wird veröffentlicht, bevor die Antwort gebaut wird; scheitert der Bau, hat sich der angewendete Filter geändert, obwohl der Aufruf fehlschlug. Klein, aber der Stand würde es zeigen.

### Decided

- Einträge als Stories und Tasks angelegt; Besprechung vor der Umsetzung.

### Open

- Alle Punkte unter Open im Kopf.

## 2026-11-27 — Entscheidungen zu TASK-038 und TASK-048, die mehrere Kinder betreffen

### Discussed

- Die Frage nach den 10 Minuten des Filters ist erledigt: Die Einstellungen liegen im Teilcache `state` am Sitzungs-Timer, nicht im Filterergebnis. Der Filter verschwindet also nicht mehr vor den Daten.
- Die Caches werden zu einem Sitzungs-Cache (`TASK-048`). Die Einzelheiten stehen in den Notizen von `TASK-048` und `TASK-038`. Betroffen sind außerdem `TASK-039` (Startzeit des Tickets, Grenze = Sitzungs-Timer) und `STORY-009` (Tabellensicht als Teilcache, Filtersettings im Teilcache `state`).

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-11-27 — Antwortform und Name des Endpunkts

### Discussed

- Die offenen Punkte zur Antwort (Name, Felder bei `none`, `loading: false`, erstes Laden mit laufendem Ticket) wurden dem Projektinhaber vorgelegt. Einzelheiten in den Notizen von `TASK-040`.

### Decided

- Name bleibt `/getSnvState`; bei `none` fehlen die übrigen Felder; `loading` wird immer gesendet; erstes Laden: `status: "none"` mit `loading: true` (Projektinhaber).

### Open

- Keine.

## 2026-11-27 — Endpunkt umgesetzt

### Discussed

- `GET /getSnvState` steht mit `loading` (Commit c1f290a). Die Spec ist auf den Stand des Codes gebracht.

### Decided

- Keine neuen Entscheidungen.

### Open

- Keine.

## 2026-11-27 — Kinder bestätigt, Abschlusskriterien geprüft

### Discussed

- Der Projektinhaber hat `TASK-039` und `TASK-040` bestätigt. Prüfung der Kriterien: 1 (Endpunkt und Antwort), 2 (`filter` null bis zum ersten Filterlauf, Reset durch neues Laden, fehlgeschlagener Lauf ändert nichts), 3 (403 ohne Daten in den Details), 4 (`loading`) und 5 (Doku, Manifest, Tests, endgültiger Name) sind erfüllt; 453 Tests grün.

### Decided

- Die Story ist auf `Awaiting confirmation` gesetzt.

### Open

- Keine.
