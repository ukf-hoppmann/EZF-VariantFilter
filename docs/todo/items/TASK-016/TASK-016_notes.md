# TASK-016 — Cancellation in Laden und Filtern prüfen

## State

- Goal/Status: Offen; Klärung liegt vor (2026-11-23), Umsetzung kann geplant werden.
- Next step: Prüfstellen festlegen (Phasengrenzen, ggf. in Schleifen der Filterengine) und Umsetzungsplan vorlegen. (2026-11-23)
- Open:
  - Prüfstellen: nur Phasengrenzen oder zusätzlich in Schleifen der Filterengine (2026-11-12)
- Decided:
  - Absicht des Backends: Der Host kann jederzeit einen Cancel senden; das Plugin prüft den Merker selbst, an strategischen Stellen langer Prozesse, und bricht selbstständig und ordentlich ab (kein Überschreiben des Caches, alter Stand bleibt), Antwort: abgebrochen (2026-11-23)
  - R-CONC-5 ist endgültig MUST, die Frist 2026-11-24 entfällt (2026-11-23)
  - Nach erkanntem Abbruch wird nichts veröffentlicht; laufender Load endet mit abort_load, der vorherige Session-Stand bleibt nutzbar; Antwort 499 plugin_cancelled (2026-11-12)
  - Application erhält den Merker über einen eigenen Port (z. B. trait CancellationCheck), nicht als SDK-Typ (2026-11-12)
  - Umsetzung nur, wenn sie mit minimalem Aufwand wieder rückbaubar ist (2026-11-12)
- References: TASK-014 (Notizen 2026-11-12, Thema 3 und R-CONC-5); docs/development/architecture.md R-CONC-5; Memo new-klaerung-plugin-core.md; docs/EZF-Backend_core_rules/DOMAIN_PLUGIN_COOKBOOK.md Abschnitt 9


## 2026-11-12 — Übernahme aus TASK-014

### Discussed

- PluginCancellation ist kein Sicherheits-Token, sondern ein Abbruch-Merker, den der Host setzt (laut Cookbook bei Call-Timeout 30 s und Lifecycle-Callback-Timeout 10 s) und den das Plugin selbst mit is_cancelled() abfragen muss; der Host stoppt nichts hart.
- ProcessTracker (src/lib.rs:77), PatientMaster (src/lib.rs:89) und VariantFilter prüfen ihn nur am Anfang von handle_endpoint; einmal gestartete Aufgaben laufen bis zum Ende. Folgen ohne Prüfung während der Arbeit: belegter Host-Worker, erfolgloser Unload nach 10 s, möglicher publish nach Abbruch (inkonsistenter Cache).
- Den DB-Aufruf execute_database_query kann das Plugin nicht abbrechen; das ist Sache von Host/MolgenDB (Außengrenze, nur melden).
- Rückbaubarkeit: (a) nur Phasengrenzen (Load: vor DB, nach DB, vor publish; Filter: vor Lauf, vor Speichern) über einen Port, ein zusätzlicher Parameter durch Api -> load/filter, etwa sechs Prüfstellen, schnell ein- und ausbaubar; (b) zusätzlich in Schleifen der Filterengine, schwer rückbaubar; (c) bis zur Klärung nur Eintrittsprüfung. Gewählt: (c), danach bevorzugt (a).
- Api::handle erhält den Merker heute nicht; er muss von lib.rs durchgereicht werden.

### Decided

- Siehe State; Entscheidungen stammen aus TASK-014.

### Open

- Prüfstellen im Detail (siehe Eintrag 2026-11-23).

## 2026-11-23 — Klärung durch den Projektinhaber

### Discussed

- Der Host kann jederzeit einen Cancel senden. Das Plugin muss prüfen, ob er vorliegt, und dann selbstständig und ordentlich abbrechen: z. B. den Cache nicht überschreiben, wenn vorher abgebrochen wurde, sodass der alte Stand bestehen bleibt. Zurückgegeben wird, dass abgebrochen wurde. Bei langlaufenden Prozessen soll an strategischen Stellen geprüft werden.
- Offen bleibt aus der Memo-Frage, ob der Host DB-Abfragen selbst abbricht und ob er bei getrennter Client-Verbindung setzt; der Projektinhaber hat dazu nichts Gegenteiliges gesagt, das Plugin darf sich darauf nicht verlassen.

### Decided

- Regelmäßige Prüfung an strategischen Stellen (nicht nur Eintrittsprüfung); R-CONC-5 bleibt MUST und ist nicht mehr vorläufig (2026-11-23).

### Open

- Prüfstellen im Detail (Phasengrenzen vs. Schleifen der Filterengine).
