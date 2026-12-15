# TASK-052 — Spaltendefinition der Variantentabelle (`GET /getSnvColumns`)

## State

- Goal/Status: Umgesetzt und getestet auf Branch `claude/task-052-snv-columns`; wartet auf Prüfung und Bestätigung des Projektinhabers. (2026-12-14)
- Next step: Prüfung durch den Projektinhaber; danach `TASK-053` (Zeilenform, nutzt dieselben Pfade). (2026-12-14)
- Open:
  - `variant_type` ist als Spalte definiert, die Tabellenabfrage (`Column` in `Application/table_view/query.rs`) kennt sie noch nicht; kommt mit `TASK-053` (2026-12-14)
  - Patienten ohne Variante fehlen in den `specific`-Spalten (siehe Entscheidung) (2026-12-14)
- Decided:
  - Die Definition ist ein Domain-Typ `SnvColumns` (`src/Domain/Columns.rs`), der in `SnvLookups::build` mitgebaut wird und zum `raw`-Eintrag gehört; dadurch bleiben `publish` und der Ladeweg unverändert und die Architekturregel R-CACHE-4 ist ohne neue Ausnahme erfüllt (2026-12-14)
  - Antwortform `SnvColumnsResponse` (borgt die Spalten aus dem Cache-Eintrag, keine Kopie) in `Domain/SnvLoad.rs`; die Anfrage baut nichts (2026-12-14)
  - Kein neuer Eintrag im Fehler-Enum: kein Bestand ist `SnvCacheNotFound` (404), fremder Besitzer `OwnerMismatch` (403), Abbruch wird wie bei den anderen Endpunkten vom Host vor dem Handler behandelt (2026-12-14)
  - Patienten der `specific`-Spalten sind `SnvLookups::patients()` (Patienten, die mindestens eine Variante tragen, nach Id sortiert), wie die Spec es vorgibt; ein Patient ohne Variante im Datensatz hat keine Spalten, weil er auch keine Zeilenwerte hätte (2026-12-14)
  - Zygosität-Werte stehen als Konstante `ZYGOSITY_VALUES` neben der Typzuordnung in `Domain/Annotation.rs` (2026-12-14)
  - Typen nur aus `annotation_kind`; unbekannte Annotationsnamen sind `text` (2026-12-14)
- References: Spec TASK-052_spec.md; STORY-012; TASK-053, TASK-055, TASK-033

State updated after entry 2026-12-14 — Umsetzung

## 2026-12-14 — Umsetzung

### Discussed

- Plan: (1) Domain-Typ und Aufbau aus den vorhandenen Namensmengen und Patienten der Lookups, (2) Antworttyp und Handler `get_snv_columns` mit Manifest-Eintrag, (3) Tests, (4) Doku.
- Rangfolge der Spalten wie in der Spec: `variant` (feste Reihenfolge), `general` alphabetisch, `specific` je Patient in der Reihenfolge von `SnvLookups::patients()`, je Patient alphabetisch.
- Die Spalte `variant_type` wird nur definiert; Zeilenwert und Tabellenabfrage folgen in `TASK-053`.

### Decided

- Siehe Kopf.

### Result

- Neuer Endpunkt `GET /getSnvColumns` (authentifiziert, ohne Parameter), Antwort `{ generation, columns[] }` mit `path`, `group`, `label`, `type`, bei `enum` `values`.
- Geänderte Dateien: `src/Domain/Columns.rs` (neu), `src/Domain/Lookups.rs`, `src/Domain/Annotation.rs`, `src/Domain/SnvLoad.rs`, `src/Domain/mod.rs`, `src/Api/mod.rs`; Tests `tests/implementation/unit/snv_columns.rs`, `tests/implementation/integration/snv_columns_endpoint.rs`, `plugin_lifecycle.rs` (6 Endpunkte), Helfer `fake_host.rs`; `Cargo.toml` (zwei Testziele); Doku `table-view.md`, `docs/development/interfaces.md`, `docs/techdocs/interfaces.md`, `docs/techdocs/architecture.md`, `README.md`.
- `cargo test --no-fail-fast`: 566 bestanden, 0 fehlgeschlagen; `cargo build` ohne Warnungen.
- Keine Abweichung von der Spec; keine Änderung an EZF-Backend oder Plugin-SDK nötig. Keine Versionsänderung, `TODO.md`, `archive.md`, Mindmap und andere Items unberührt.
