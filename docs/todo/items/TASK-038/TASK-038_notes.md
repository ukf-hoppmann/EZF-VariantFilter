# TASK-038 — Sitzung merkt sich, was geladen wurde und welcher Filter gilt

## State

- Goal/Status: Vorbereitet, noch nicht besprochen. (2026-11-25)
- Next step: Entscheiden, wo die angewendeten Einstellungen liegen, und die Änderung des Wortlauts von R-CACHE-1 freigeben. (2026-11-25)
- Open:
  - Einstellungen im Filterergebnis-Eintrag (empfohlen) und Wortlaut von R-CACHE-1 (2026-11-25)
  - Ob der SNV-Eintrag die Fakten der Ladeantwort als ein typisierter Block oder als einzelne Felder speichert (2026-11-25)
  - Ob ein Fehler nach der Veröffentlichung des Filterergebnisses, aber vor dem Bau der Antwort den angewendeten Filter unverändert lassen soll (2026-11-25)
- Decided:
  - Noch nichts (2026-11-25)
- References: STORY-007 (Notizen, Spec)

State confirmed after entry 2026-11-25 — Vorbereitung (370b656424a3)

## 2026-11-25 — Vorbereitung

### Discussed

- Die Optionen für die Einstellungen und ihre Gründe stehen in den Notizen von `STORY-007` (Einstellungen im Filterergebnis-Eintrag empfohlen; SNV-Eintrag wegen R-CACHE-4 verworfen; Fingerprint zurückparsen verworfen).
- R-CACHE-1 sagt, der Filterergebnis-Cache halte „nur die Identität eines Filterergebnisses“, und nennt Ids, Anzahl, Generation, Fingerprint, Eigentümer. Einstellungen sind keine Datensätze, aber die Aufzählung ist verbindlich; der Wortlaut ändert sich daher nur mit Freigabe des Projektinhabers. Fakten zum Laden (Patienten, Analyse-IDs, Warnungen) sind klein und gehören zum Eintrag des Datasets; R-CACHE-4 erlaubt dort Lookup-Daten, und diese Fakten entstehen vor `publish`, außerhalb jedes Locks.
- Die Lebensdauer von 10 Minuten beim Filter-Cache gegenüber 30 Minuten beim SNV-Cache ist der Preis von Option (a).
- Heute veröffentlicht `filter_snv_data` das Ergebnis, bevor die Antwort gebaut wird (`FilterResponseView::new`); scheitert der Bau danach, bleibt der neue Filter angewendet.

### Decided

- Nichts.

### Open

- Siehe Kopf.
