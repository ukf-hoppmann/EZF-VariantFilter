# NEW-snv-table-rows — Spec: Tabellenseite in Zeilenform (`GET /getSnvTable`)

Stand: 2026-12-14. Grundlage: Spec und Notizen von `STORY-012`.

## Was und warum

Heute liefert `getSnvTable` in `raw_data` die Datensätze in Form der DB: Annotationen hängen je Vorkommen an `annotation_maps`, gemeinsame Annotationen sind je Patient verknüpft, und die Antwort sagt nicht, was gemeinsam und was individuell ist. Die Trennung (`SnvLookups::general_of` / `specific_of`, `TASK-045`) gibt es nur intern. Die UI soll eine Zeile je Variante bekommen, gemeinsame Annotationen einmal, individuelle je Patient, in einer Form, die AG Grid direkt nutzt. Eine bestehende UI gibt es nicht; die Änderung bricht nichts.

## Antwort

```json
{ "source": "filtered", "total": 2, "offset": 0, "generation": 3,
  "rows": [
    { "variant_id": "a3779415-…",
      "variant":  { "chromosome": "1", "start_position": 100001, "end_position": 100001,
                    "reference_allele": "A", "alt_allele": "G" },
      "general":  { "hugo_symbol": ["TESTGENE1"], "CChange": ["c.101A>G"], "is_hotspot": [false] },
      "specific": { "300bf466-…": { "zygosity": "hom", "t_alt_count": 52, "t_ref_count": 0 } } } ] }
```

- `rows` in Tabellenreihenfolge (Array); `variant_ids` und `raw_data` entfallen. `variant_id` ist die Zeilenkennung (wie heute).
- `generation`: Ladegeneration; die UI vergleicht sie mit der von `getSnvColumns` und holt bei Abweichung die Spalten neu.
- Verschachtelt: `variant`, `general`, `specific.<patient_id>` (Entscheidung 2026-12-14). Die Pfade entsprechen genau `path` der Spaltendefinition (`NEW-snv-columns`).
- `general`: je Name eine Liste. Weichen die Werte zwischen Patienten ab, die Vereinigung, wie sie Filter und Sortierung verwenden (`GENERAL_ANNOTATION_MISMATCH` beim Laden); keine Regel „erstes Vorkommen gewinnt“.
- `specific`: je Patient und Name genau ein Wert (mehr verhindert der Ladefehler `AmbiguousAnnotation`). Trägt ein Patient die Variante nicht, fehlt sein Schlüssel; seine Zellen bleiben leer.
- Werte typisiert, passend zum `type` der Spaltendefinition (`number`, `boolean`, `enum` als Text des Werts); sonst Text.
- Nicht in der Zeile: Hashes, `created_*`/`changed_*`, Proben, Sequenzen, Analysen, Vorkommen.
- Abgeleitete Felder (MOI-Ergebnis, Lesetiefe) kommen mit `TASK-033`.

## Tabellenabfrage

- Sortierung (`sorting.column`) und Filter (`filtering.columns[].pivot`) benennen eine Spalte mit ihrem `path` als Liste, z. B. `["specific", "<patient_id>", "n_alt_count"]`. Die Schlüssel mit `:` (`variant:<name>`, `general:<name>`, `specific:<patient>:<name>`) entfallen (Entscheidung 2026-12-14; verworfen: Schlüssel mit Trennzeichen, weil sie zerlegt werden müssen und bei Namen mit dem Trennzeichen brechen).
- Die UI bildet ihre Spalten-ID aus dem Pfad und schickt den Pfad aus ihrer Spaltendefinition zurück.
- Unbekannter Pfad, falsche Gruppe, fremder Patient: `InvalidTableQuery` wie heute.
- Zu klären bei der Planung: Ob das Abfrageformat von `ezf-ui` (`tablefilterquery`) eine Liste in `pivot`/`column` zulässt oder ein eigenes Feld braucht; sonst R-EXT-3.

## Randbedingungen

- Eine Seite wird per Lookup aus dem Datensatz des `raw`-Teilcaches gelesen; der `table_view`-Teilcache hält weiter nur Zeilen-Ids (R-CACHE-1, R-CACHE-4, R-CACHE-5). Kein neuer Durchlauf über den ganzen Bestand.
- Logs ohne Patienten- oder Variantendaten (R-SEC-2).

## Betroffen

- `src/Application/table_view/` (`query.rs`, `columns.rs`, `page.rs`), `src/Api/table_request.rs`, `src/Api/mod.rs`, `src/Domain/SnvFilter.rs` (Wire-Typen), `src/Domain/Annotation.rs` (Typen).
- `src/Application/filter_engine/response.rs` wird für die Tabelle nicht mehr gebraucht.
- `docs/development/interfaces/table-view.md`, `docs/techdocs/interfaces.md`; Tests unter `tests/`.
