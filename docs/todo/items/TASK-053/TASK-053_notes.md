# TASK-053 — Tabellenseite in Zeilenform (`GET /getSnvTable`)

## State

- Goal/Status: Umgesetzt und getestet auf Branch `claude/task-053-table-rows`; wartet auf Prüfung und Bestätigung des Projektinhabers. (2026-12-14)
- Next step: Prüfung durch den Projektinhaber; danach kann die UI auf `rows` und die Pfadlisten umgestellt werden. (2026-12-14)
- Open:
  - Keine (2026-12-14)
- Decided:
  - Eine Seite wird als `TablePageResponse { source, total, offset, generation, rows }` geschrieben; `variant_ids` und `raw_data` entfallen (2026-12-14)
  - Die Zeile wird je Seite per Lookup aus dem Datensatz gelesen (Texte geborgt); `table_view` hält weiter nur Zeilen-Ids, nichts wird je Anfrage über den ganzen Bestand gebaut (2026-12-14)
  - Zellwerte: `Domain::Cell` mit `Cell::of_annotation(name, raw)` auf Basis von `interpret_annotation_ref`, derselben Abbildung, auf der die Spaltendefinition steht; Typen werden nicht ein zweites Mal festgelegt (2026-12-14)
  - Zygosität wird in der Schreibweise der Spaltendefinition geliefert (`het`, `hom`, `loh`, `unk`), auch wenn die Daten ` HOM ` enthalten (2026-12-14)
  - `general`: je Name eine Liste, Vereinigung der Werte, nach Text geordnet, gleicher Text einmal; fehlende Annotation: Schlüssel fehlt (2026-12-14)
  - `specific`: je Patient, der die Variante trägt, ein Objekt; ein Träger ohne Wert für einen Namen hat dafür keinen Schlüssel; ein Patient ohne Variante hat keinen Eintrag (2026-12-14)
  - Passt ein Wert nicht zu seinem Typ, steht er unverändert als Text in der Zeile; `SnvLookups::build` zählt solche Werte beim Laden, `load_wide_warnings` meldet höchstens eine Warnung `ANNOTATION_VALUE_TYPE_MISMATCH` mit Anzahl und bis zu fünf Annotationsnamen, ohne Werte (R-SEC-2) (2026-12-14)
  - Tabellenabfrage: `sorting.column` und `filtering.columns[].pivot` sind `Vec<String>` (Pfad); alte Zeichenketten mit `:` scheitern schon beim Lesen der Abfrage und sind `InvalidTableQuery`; die Meldung nennt nur die Form, nie Glieder des Pfads (2026-12-14)
  - Neue Spalte `Column::VariantType` (Text) für Filter, Sortierung und Wert; Typtext wie in den Rohdaten (`somatic`, `germline`, `tumor only`, `loh`) (2026-12-14)
  - `SurvivorsView` entfernt (kein Nutzer mehr); `filter_engine/response.rs` enthält nur noch `FilterOutcome` (2026-12-14)
  - Kein neuer Eintrag im Fehler-Enum; keine Änderung an EZF-Backend oder Plugin-SDK (2026-12-14)
- References: Spec TASK-053_spec.md; STORY-012; TASK-052, TASK-054, TASK-033; docs/development/interfaces/table-view.md, snv-load.md

State confirmed after entry 2026-12-14 — Umsetzung (664c804f2880)

## 2026-12-14 — Umsetzung

### Discussed

- Plan: (1) typisierter Zellwert in `Domain::Columns` und Typzählung beim Laden samt Warnung, (2) Abfrage mit Pfadlisten und `variant_type`, (3) Seite in Zeilenform mit `generation`, (4) `SurvivorsView` und seine Tests/Hilfen entfernen, (5) Tests und Doku.
- Die Typabweichungen werden über alle Annotationsdatensätze gezählt, nicht nur über die in Zeilen sichtbaren: so gehört die Zählung zum Ladezeitpunkt (R-CACHE-4) und eine Seite muss nichts prüfen. Folge: Die Warnung kann Werte betreffen, die in keiner Zeile der Tabelle vorkommen, z. B. einer Annotation eines Vorkommens, das nicht als erstes Vorkommen gilt.
- Zeilenwerte für Zahlen sind JSON-Ganzzahlen (`i64`, wie die Interpretation), nicht Gleitkomma; Dezimalwerte in einer Zählerspalte wären Typabweichungen und kämen als Text.
- Die Zeile einer Zeilen-Id, die der Datensatz nicht kennt, hat kein `variant` und leere `general`/`specific`; so bleibt `TablePageResponse::new` ohne Fehlerpfad (vorher meldete `SurvivorsView` hier `ResponseSerializationFailed`). Der Eintrag bleibt im Enum, wird von dieser Stelle aber nicht mehr geworfen.

### Decided

- Siehe Kopf.

### Open

- Keine.

### Result

- Geändert: `src/Domain/Columns.rs` (`Cell`), `src/Domain/Lookups.rs` (`type_mismatches`), `src/Domain/SnvLoad.rs` (Warnungscode), `src/Domain/SnvFilter.rs` (Pfadlisten), `src/Domain/mod.rs`, `src/Application/load.rs`, `src/Application/table_view/{page,query,columns,mod}.rs`, `src/Application/filter_engine/{response,mod}.rs`, `src/Api/mod.rs`.
- Tests: `table_view/page.rs` neu (Trio, Vereinigung, fehlende Schlüssel, Typen, Fremd-Id), `table_view/query.rs` (Pfade, alte Schlüssel, Name mit `:`/`.`, `variant_type`), `table_view/columns.rs`, `unit/load.rs` (Warnung), `unit/snv_columns.rs` (jeder Pfad der Definition ist eine Abfragespalte), `integration/table_endpoint.rs` (Zeilenform, Zellen am Pfad der Spaltendefinition, `generation`, Ablehnung alter Schlüssel); Test und Hilfe zu `SurvivorsView` (`filter_engine/response.rs`, `helpers/trim_oracle.rs`) entfernt.
- Doku: `table-view.md`, `snv-load.md`, `filter-contract.md`, `docs/techdocs/{interfaces,architecture,configuration}.md`, `diagrams/data-flow.md`, `README.md`.
- `cargo test --no-fail-fast`: alle bestanden, keine fehlgeschlagen; `cargo build` und `cargo test --no-run` ohne Warnungen.
- Keine Abweichung von der Spec. Keine Versionsänderung; `TODO.md`, `archive.md`, Mindmap und andere Items unberührt.
