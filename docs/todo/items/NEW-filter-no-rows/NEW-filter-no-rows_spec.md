# NEW-filter-no-rows — Spec: `POST /filterSnvData` ohne Zeilen

Stand: 2026-12-14. Grundlage: Notizen von `STORY-012`.

## Was und warum

Die beiden Endpunkte haben verschiedene Aufgaben: `POST /filterSnvData` ist eine Aktion. Er wendet den fachlichen Filter an (`FilterSettings`: MOI, Stringent, Genliste …), legt das Ergebnis in der Sitzung ab und macht die Quelle der Tabelle zu `filtered`; mit `null` setzt er zurück (`loaded`). `GET /getSnvTable` liest Seiten der aktuellen Quelle. Heute schickt `filterSnvData` zusätzlich alle überlebenden Varianten als `raw_data`; das stammt aus der Zeit vor dem Tabellen-Endpunkt (`TASK-010`). Der Projektinhaber hat am 2026-12-14 entschieden: `filterSnvData` meldet nur, dass der Filter fertig ist; Zeilen kommen allein über `getSnvTable`. Grund: klare Aufgabenteilung, nur eine Stelle für die Zeilenform.

## Antwort

```json
{ "source": "filtered", "kept_variant_count": 1234, "generation": 3 }
```

- `source`: `filtered`, nach dem Reset `loaded`.
- `kept_variant_count`: wie heute.
- `generation`: Ladegeneration des Datensatzes, auf den sich das Ergebnis bezieht (Vorschlag; damit die UI erkennt, ob ihre Spalten noch passen).
- `raw_data` entfällt.

Sonst unverändert: Validierung, Fehlercodes, Cache-Verhalten, Reset mit `null`, Sitzungsstand (`state`).

## Betroffen

- `src/Application/filter_engine/response.rs` (`FilterResponseView`, `SurvivorsView`): entfernen, was danach niemand mehr nutzt (auch `getSnvTable` nach `NEW-snv-table-rows` nicht).
- `src/Api/mod.rs`, `src/Domain/SnvFilter.rs` (`FilterResultResponse`).
- `docs/development/interfaces/filter-contract.md`, `docs/development/interfaces/table-view.md` (Abschnitt „Source“, Reset), `docs/techdocs/interfaces.md`; Tests unter `tests/`.
