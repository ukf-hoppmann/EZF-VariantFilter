# TASK-054 — `POST /filterSnvData` ohne Zeilen

## State

- Goal/Status: Umgesetzt auf Branch `claude/task-054-filter-no-rows`, `cargo test` grün; wartet auf Bestätigung des Projektinhabers. (2026-12-14)
- Next step: Bestätigung durch den Projektinhaber; danach `TASK-053` (Umbau von `getSnvTable`). (2026-12-14)
- Open:
  - Keine (2026-12-14)
- Decided:
  - Antwort `{ source, kept_variant_count, generation }`, `raw_data` entfällt (2026-12-14)
  - `generation` ist die Ladegeneration des Datensatzes, auf den sich das Ergebnis bezieht (2026-12-14)
  - `FilterResponseView` ersetzt durch `FilterOutcome`; `SurvivorsView` bleibt, weil `getSnvTable` es für seine Seiten nutzt (2026-12-14)
  - Beim Reset zählt `kept_variant_count` wie bisher alle geladenen Vorkommen (2026-12-14)
- References: Spec TASK-054_spec.md; STORY-012; TASK-053

State confirmed after entry 2026-12-14 — Umsetzung (0000000000)

State confirmed after entry 2026-12-14 — Umsetzung (dc83ad16879d)

## 2026-12-14 — Umsetzung

### Discussed

- Die Spec nennt `FilterResultResponse` in `src/Domain/SnvFilter.rs`. Diesen Typ gibt es dort nicht (nur als Testhelfer `tests/helpers/response_shape.rs`); in `Domain` war nichts zu ändern.
- `SurvivorsView` wird von `getSnvTable` (`table_view/page.rs`) genutzt und bleibt; `TASK-053` baut das später um.

### Decided

- Neuer Typ `FilterOutcome` in `src/Application/filter_engine/response.rs` (`source`, `kept_variant_count`, `generation`); `FilterResponseView` entfernt. `src/Api/mod.rs`: nur die beiden Antwortstellen in `filter_snv_data` geändert (klein, wegen paralleler Arbeit an TASK-052).
- Validierung, Fehlercodes, Cache-Verhalten, Reset mit `null` und Sitzungsstand unverändert; Antwort wird weiter vor dem Schreiben in die Sitzung gebaut.
- Tests: `filter_endpoint_response.rs` neu (Form der Antwort, keine Zeilen, Generation folgt einem neuen Laden); `table_endpoint.rs` liest die Zeilen jetzt über die Tabelle statt aus der Filterantwort; Test `FilterResponseView` und Testhelfer `response_shape.rs` entfernt; funktionaler Test liest die Varianten über `getSnvTable`.
- Doku angepasst: `filter-contract.md`, `table-view.md` (Source/Reset), `docs/techdocs/interfaces.md`, `architecture.md`, `diagrams/data-flow.md`.

### Open

- Keine.

### Result

- `cargo test`: 555 bestanden, 0 fehlgeschlagen, 5 ignoriert (bewusst ignorierte Benchmarks); keine Warnungen.
