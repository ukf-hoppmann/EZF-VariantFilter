# STORY-012 — Spec: Datendesign der Variantentabelle

Stand: 2026-12-14. Datendesign entschieden; abgeleitete Felder in `TASK-033`.

## Zweck

Eine Form der Tabellenzeile, mit der die UI (AG Grid, Infinite Row Model, Blöcke zu 100 Zeilen) die SNVs einer Sitzung darstellt, filtert und sortiert. Jeder Endpunkt, der Tabellenzeilen ausliefert, verwendet genau diese Form.

## Entschieden

- Eine Zeile je Variante (SNV-Klasse: Chromosom, Position, Referenz, Alternative; Zeilenkennung ist die `variant_id` wie heute in `table-view.md`).
- Annotationen getrennt in **gemeinsam** (für alle Patienten gültig, einmal je Zeile) und **patientenindividuell** (je Patient). Die Einteilung kommt aus `annotations.patient_specific` (`SnvLookups`, `TASK-045`); die UI braucht die Konfiguration nicht.
- AG-Grid-tauglich: Spalten, Filter- und Sortiermodell der UI passen ohne Umrechnung auf die Spaltenschlüssel der Tabellenabfrage (`variant:<name>`, `general:<name>`, `specific:<patient>:<name>`).
- Werte typisiert: Zahl, Text oder Wahrheitswert, passend zum Datentyp der Spalte.
- Die Patientenrolle (Index, Vater, Mutter) steht nicht in der Antwort; die UI kennt sie aus der Auswahl des Benutzers.
- Zeilen liefert nur `GET /getSnvTable`. `POST /filterSnvData` wendet den Filter an und meldet nur, dass er fertig ist (Quelle, Anzahl), ohne Zeilen.

## Zeilenform (entschieden)

```json
{
  "variant_id": "a3779415-…",
  "variant":  { "chromosome": "1", "start_position": 100001, "end_position": 100001,
                "reference_allele": "A", "alt_allele": "G" },
  "general":  { "hugo_symbol": ["TESTGENE1"], "CChange": ["c.101A>G"] },
  "specific": { "<patient_id>": { "zygosity": "hom", "t_alt_count": 52 } }
}
```

- Verschachtelt: `variant`, `general`, `specific.<patient_id>`.
- Gemeinsamer Wert als Liste: bei Abweichung zwischen Patienten die Vereinigung, wie sie Filter und Sortierung verwenden.
- Individueller Wert genau einer je Patient und Name (mehr verhindert der Ladefehler `AmbiguousAnnotation`). Trägt ein Patient die Variante nicht, fehlt sein Schlüssel.
- Typen: Wo das Backend den Typ kennt (heute `annotation_kind` in `src/Domain/Annotation.rs`, Variantenfelder), wird der Wert typisiert geliefert; alles andere als Text.
- Die Tabellenabfrage benennt eine Spalte mit ihrem Pfad in der Zeile als Liste (`["specific", "<patient_id>", "zygosity"]`); die bisherigen Schlüssel mit `:` (`pivot` in `table-view.md`) entfallen. Die UI bildet aus dem Pfad ihre Spalten-ID und schickt den Pfad zurück; kein Teil der Kette zerlegt Zeichenketten.
- Nicht in der Zeile: Hashes, `created_*`/`changed_*`, Proben, Sequenzen, Analyse- und Vorkommenstabellen.

## Spaltendefinition

- Entschieden: getrennt von den Zeilen, mit dem Typ je Spalte; sie nennt alle Spalten des geladenen Bestands, auch solche ohne Wert auf einer Seite.
- Geliefert von einem eigenen Endpunkt `GET /getSnvColumns`, einmal je Ladevorgang gebaut und im `raw`-Eintrag gehalten (R-CACHE-4). Jede Antwort von `GET /getSnvTable` enthält die Ladegeneration; weicht sie von der der Spaltendefinition ab, holt die UI die Spalten neu.
- Je Spalte:

```json
{ "path":  ["specific", "300bf466-…", "zygosity"],
  "group": "specific",
  "label": "zygosity",
  "type":  "enum",
  "values": ["het", "hom", "loh", "unk"] }
```

  - `path`: Liste, eindeutig; Ort des Werts in der Zeile und Spaltenname in der Tabellenabfrage.
  - `group`: `variant`, `general` oder `specific` (Spaltengruppen im Kopf des Grids).
  - `label`: Anzeigename = `annotation_name` aus der DB (Variantenfelder: ihr Feldname). Eine Zuordnung über die Konfiguration folgt später.
  - `type`: `number`, `text`, `boolean` oder `enum`; wo das Backend den Typ nicht kennt, `text`.
  - `values`: nur bei `enum`, die möglichen Werte für den Filter (zuerst die Zygosität).
- Je Patient und individueller Annotation ein eigener Eintrag.
- Reihenfolge: `variant`, dann `general` alphabetisch, dann `specific` je Patient alphabetisch. Anzeige und Reihenfolge im Grid bestimmt die UI.
- Antwort: `{ "generation": <Ladegeneration>, "columns": [ … ] }`.
- Abgeleitete Felder (MOI-Ergebnis, Lesetiefe): `TASK-033`.

## Randbedingungen

- Zeilen werden je Seite per Lookup aus dem Datensatz des `raw`-Teilcaches gelesen (R-CACHE-1, R-CACHE-4, R-CACHE-5); kein neuer Durchlauf über den ganzen Bestand, keine Kopie im Cache.
- Logs enthalten keine Varianten- oder Patientendaten (R-SEC-2).

## Umsetzung

- `NEW-snv-columns`: `GET /getSnvColumns`.
- `NEW-snv-table-rows`: Zeilenform, Ladegeneration und Pfade in `GET /getSnvTable`.
- `NEW-filter-no-rows`: `POST /filterSnvData` ohne Zeilen.
- `NEW-column-labels-config`: Anzeigenamen über die Konfiguration (nicht erforderlich).
- `TASK-033`: abgeleitete Felder.

## Betroffen (für die Folge-Tasks)

- `docs/development/interfaces/table-view.md`, `docs/techdocs/interfaces.md`
- `src/Application/table_view/`, `src/Application/filter_engine/response.rs`, `src/Domain/Lookups.rs`, `src/Domain/SnvFilter.rs`
