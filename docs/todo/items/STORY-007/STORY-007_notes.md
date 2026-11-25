# STORY-007 — Aktuellen Stand der Sitzung abfragen: Was ist geladen, welcher Filter gilt?

## State

- Goal/Status: Aus der Anfrage der Oberfläche vorbereitet; Code geprüft, nichts umgesetzt. Wird Punkt für Punkt besprochen. (2026-11-25)
- Next step: `TASK-038` besprechen (wo die angewendeten Einstellungen liegen, R-CACHE-1), danach Endpunktname und Antwortform. (2026-11-25)
- Open:
  - Endgültiger Endpunktname (`/getSnvState` ist der Vorschlag der Oberfläche) (2026-11-25)
  - `status: "none"`: übrige Felder weglassen oder als `null` senden (2026-11-25)
  - Ob es für die Oberfläche in Ordnung ist, dass der Filter nach 10 Minuten Leerlauf (Lebensdauer des Filter-Caches) verschwindet, während die Daten (30 Minuten) geladen bleiben (2026-11-25)
  - Ob `loading` jetzt oder später gebaut wird, siehe `TASK-039` (2026-11-25)
- Decided:
  - Das Backend wird nur vorbereitet; der Projektinhaber bespricht jeden Eintrag vor der Umsetzung (2026-11-25)
  - Die Oberfläche baut zuerst gegen ein Mockup; das Backend zieht nach (2026-11-25)
  - Kein neuer Eintrag im gemeinsamen Fehler-Enum: ein fremder Eigentümer nutzt `OwnerMismatch` (403 `variant_filter_owner_mismatch`) (2026-11-25)
- References: Spec STORY-007_spec.md; TASK-038, TASK-039, TASK-040

State confirmed after entry 2026-11-25 — Anfrage der Oberfläche und Codeprüfung (de01608f8ac4)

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
