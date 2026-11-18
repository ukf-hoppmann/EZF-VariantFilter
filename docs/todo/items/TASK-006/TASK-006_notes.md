# TASK-006 – Notes: Toten Abbruchpfad in loadSnvData korrigieren

## State

- Goal/Status: Der tote Abbruchpfad ist im Code behoben; Test für den Mehr-Patienten-Fall ergänzt, alle Tests grün; wartet auf Bestätigung.
- Next step: Bestätigung durch den Owner.
- Open: None.
- Decided:
  - Der Pfad kehrt nach der „not loaded“-Antwort sofort zurück (2026-09-23)
  - Der Bug war bereits behoben; der Backlog-Eintrag war veraltet (2026-11-18)
  - Atomarität bei mehreren Patienten per Test abgesichert (2026-11-18)
- References: `src/Application/load.rs` (`load_snvs_with`); `tests/process_tracker_redesign.rs`; TASK-005

State confirmed after entry 2026-11-18 — Prüfung und Abschluss (62bd236cc05b)


## 2026-09-23 — Fund

### Discussed
In `Plugins/VariantFilter/src/Api/mod.rs::call_variant_filter_post_processing`
wird bei mindestens einer Auswahl ohne `analysis_id` zwar
`Application::load::build_not_loaded_response(&command)` aufgerufen und das
Ergebnis in `response.duration_ms` geschrieben, aber die Funktion kehrt an
dieser Stelle nicht zurück. Die lokale Variable `response` wird anschließend
nicht mehr verwendet (Shadowing durch die spätere `let mut response =
publish_loaded(...)`-Zuweisung). Die Verarbeitung läuft stattdessen mit dem
Load-Ticket weiter, das durch `cache.abort_load(&command.ticket)` bereits
verworfen wurde.

### Decided
Der Pfad muss nach dem Bauen der „not loaded“-Antwort sofort zurückkehren,
statt weiterzulaufen.

### Open
Ob `publish_loaded` mit einem bereits abgebrochenen Ticket aktuell einen
Fehler wirft (und der API-Aufruf dadurch fälschlich als technischer Fehler
statt als fachliches `not_loaded` erscheint) oder ob es zusätzlich ein
zweites Problem in `publish_loaded`/`abort_load` gibt, ist beim Beheben zu
prüfen.

## 2026-09-25 — Übernahme in den VariantFilter-Backlog

### Discussed
Das Item lag zuvor als eigenständige Notiz in `EZF-Backend/docs/Anselm/Todo.md`
außerhalb des Claude-Harness-Backlogs. Der Fund wurde beim Erstellen dieses
Backlog-Eintrags unabhängig am 2026-09-25 in `Api/mod.rs:355-395` erneut
bestätigt (siehe auch `TASK-001`, `TASK-005` Notes/Spec).

### Decided
Übernommen als `TASK-006` unter `STORY-001` (required, da die spezifizierte
`not_loaded`-Atomarität aus `TASK-001` Teil des Story-Ziels ist), abhängig
von `TASK-005`. `STORY-001` und `TASK-005` wurden deshalb von „Awaiting
confirmation“ auf „In progress“ zurückgesetzt.

### Open
Keine neuen.

## 2026-11-18 — Prüfung und Abschluss

### Discussed
Beim erneuten Lesen zeigt sich: `load_snvs_with` in
`src/Application/load.rs` bricht bei fehlender `analysis_id` mit
`cache.abort_load` ab und kehrt per `return Ok(response)` sofort zurück;
`publish_loaded` wird in diesem Fall nicht erreicht. Der Fund vom 2026-09-23
bezog sich auf den früheren Pfad `Plugins/VariantFilter/src/Api/mod.rs`
(`call_variant_filter_post_processing`), den es nach der Umstrukturierung
nicht mehr gibt. Der vorhandene Test
`missing_analysis_returns_not_loaded_without_publishing` deckt nur einen
Patienten ohne Analyse ab. Ergänzt wurde
`missing_analysis_for_one_of_several_patients_keeps_the_previous_cache_unchanged`
(zwei Patienten, einer ohne Analyse, ein zuvor veröffentlichter Cache-Eintrag
bleibt unverändert). `cargo test` läuft vollständig grün.

### Decided
Keine Codeänderung nötig; der Task wird mit dem zusätzlichen Test auf
„Awaiting confirmation“ gesetzt. Der offene Punkt vom 2026-09-23
(`publish_loaded` mit abgebrochenem Ticket) ist gegenstandslos, weil der
Aufruf nicht mehr erreicht wird.

### Open
Keine.
