# STORY-001 – Notes: SNV-Rohdaten benutzerbezogen laden und cachen

## State

- Goal/Status: Alle Pflicht-Kinder abgeschlossen; Kriterium zur Cache-Größe an den Stand nach `TASK-034` angepasst; vom Owner bestätigt (2026-11-18).
- Next step: Keine.
- Open: None.
- Decided:
  - Das Kriterium „optional begrenzbar“ entfällt, weil der SNV-Cache kein Byte-Budget mehr hat (2026-11-18)
  - `TASK-007` (explizite Analyseauswahl) hängt direkt unter `EPIC-001`, weil sie auf die UI wartet (2026-11-18)
- References: `TASK-034`, `TASK-007`, `EPIC-001`

State confirmed after entry 2026-11-18 — Abschluss (09179b72d521)


## 2026-07-29 — Verifikation des vollständigen Standardprofils

### Discussed
Ob der Load-/Cache-Pfad (Rohdatenmodell, Cache-Generationen, Stale-Load-Schutz,
Session-Isolation, MolgenDB-Mapping, dynamische Plugin-Grenze, beide
UserApi-Featuremodi) end-to-end verifiziert ist.

### Decided
Das vollständige Standardprofil `20260729T141550484438Z_default_nogit` bestand
mit 19 von 19 Harness-Tests. Damit gilt die Story als implementiert und
verifiziert; sie wartet auf die Bestätigung des Projektinhabers.

### Open
Keine.

## 2026-09-25 — Erneute Codeprüfung

### Discussed
Ob die Implementierung im aktuellen Checkout noch dem verifizierten Stand
entspricht.

### Decided
Bestätigt: Load → Normalisierung → Dataset → Cache ist weiterhin end-to-end
vorhanden (`Application/snvloader.rs`, `Application/load.rs`,
`Domain/raw_data.rs`, `Domain/variant_map.rs`, `Application/cache.rs`).
Testdateien `tests/snv_load.rs`, `tests/snv_raw_data.rs`, `tests/snv_cache.rs`,
`tests/plugin_load.rs` sind vorhanden und wirken intakt; die genaue
Testanzahl wurde nicht erneut per `cargo test` gemessen.

Dabei wurde außerdem ein realer Bug im Abbruchpfad bei fehlender Analyse
gefunden (`Api/mod.rs::call_variant_filter_post_processing`, siehe `TASK-001`
Notes): die dort spezifizierte Aussage „fehlgeschlagene oder überholte Loads
überschreiben keinen gültigen Cache“ ist zwar durch `abort_load` weiterhin
sichergestellt, aber die Funktion läuft nach dem Abbruch fälschlich weiter
statt die `not_loaded`-Antwort zurückzugeben. Als `TASK-006` aufgenommen und
als „Required for parent: Yes“ mit `STORY-001` verknüpft.

### Open
Die Story bleibt „In progress“, bis `TASK-006` abgeschlossen ist.

## 2026-11-18 — Abschluss

### Discussed
Alle Pflicht-Kinder sind `Completed`. Das Completion-Kriterium „Cache-Größe
standardmäßig unbegrenzt und optional begrenzbar“ passte nicht mehr: `TASK-034`
hat das Byte-Budget des SNV-Caches entfernt, er wird nur noch über Idle-TTL und
Sessionzahl begrenzt. Das optionale Kind `TASK-007` (explizite
Analyseauswahl) ist nicht gebaut und wartet auf die UI; solange es unter dieser
Story hängt, kann sie nicht abgeschlossen werden.

### Decided
Das Kriterium wird auf „die Cache-Größe wird nicht begrenzt“ angepasst
(Entscheidung des Owners). `TASK-007` wird unter `EPIC-001` umgehängt. Der Owner
bestätigt die Story als `Completed`.

### Open
Keine.
