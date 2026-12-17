# NEW-lean-snv-load — Spec: SNV-Laden verschlanken

Stand: 2026-12-17. Offene Punkte stehen in den Notizen; dieser Text beschreibt
den Zielzustand, soweit er entschieden ist.

## Problem

`sql/snv_loaded.sql` liefert alle Tabellen der gewählten Analysen als einen
JSON-Text in einer Zeile. Bei drei Patienten mit je ca. 5.000 Varianten
überschreitet die Antwort das Limit des SDK für einen ABI-Buffer von 64 MiB
(`MAX_ABI_BUFFER_BYTES`; Host-Log: `plugin returned an invalid response buffer`),
`POST /loadSnvData` endet mit 500. Gemessen mit dem Seed-Generator (30 Annotationen
je Vorkommen): 80,2 MiB, davon 55 MiB `annotation_maps`.

## Ziel

Die Ladeabfrage überträgt nur, was für die sichere Zuordnung, die Filter und
die Anzeige gebraucht wird.

## Benötigte Daten

| Bereich | Felder |
|---|---|
| Patient | `id`, Vorname, Nachname, PIZ (unverändert, klein) |
| Analyse | `id` (Anzeigedaten: offen, siehe Notizen) |
| Variante | `variant_id`, Chromosom, Start, Ende, Ref, Alt, Typ |
| Vorkommen | Vorkommens-Id, `variant_id`, Analyse |
| Allgemeine Annotation | je Variante einmal: Name, Wert |
| Patientenspezifische Annotation | je Vorkommen: Name, Wert (Namen laut `annotations.patient_specific`) |

Nicht mehr übertragen: alle `created_at`, `changed_at`, `created_by`; Allel-Hashes;
`tool_id` (bis `STORY-004` es braucht); `qc`, `sequence_metadata`, `file_id`,
`reference_genome_id`, `pipeline_id`, Datumsfelder der Analyse; Tabelle
`variants`; Ids der Annotationen und Tabelle `annotation_maps`; `samples`,
`sequences`, `seq_ana_maps`.

## Stand der Umsetzung

- Schritt 1 (erledigt): ungenutzte Spalten und Tabelle `variants` entfernt; gemessen
  67,5 MiB, also noch über dem Limit.
- Schritt 2 (offen): Annotationen flach wie in der Tabelle oben, ohne
  `annotation_maps` in der Antwort; gemessen 18,0 MiB. Die Tabelle `annotation_maps`
  bleibt nur als Join in der Abfrage. `samples`, `sequences`, `seq_ana_maps` werden
  bis dahin als Schlüssel übertragen (Prüfung aus `TASK-046`).
- Für deutlich größere Datenmengen (100k Varianten je Patient, flach ca. 360 MiB bei
  drei Patienten) ist zusätzlich seitenweises Laden nötig.

## Zuordnung

Das Paar Patient/Analyse kommt aus dem Request und wird von
`snv_selection_check.sql` bestätigt. Die Ladeabfrage erzwingt dieselbe
Bedingung (samples → sequences → seq_ana_maps) als Join in der DB, statt die
Kette zu übertragen. `Domain/Dataset.rs` bildet die Zuordnung Analyse → Patient
dann aus den Selections.

## Randbedingungen

- Filter, Tabelle und Warnungen bleiben fachlich gleich, auch
  `GENERAL_ANNOTATION_MISMATCH` (abweichende Werte einer allgemeinen Annotation
  zwischen Patienten müssen erkennbar bleiben).
- Patientenspezifische Werte dürfen nie in den allgemeinen Teil geraten
  (`STORY-011`).
- Die Demo-Datenquelle (`Adapters/Reading/Demo.rs`) und die Testfixtures
  folgen dem neuen Format.

## Betroffene Stellen

`sql/snv_loaded.sql`, `Adapters/Reading/Molgen.rs`, `Adapters/Reading/Demo.rs`,
`Application/snvloader.rs`, `Domain/RawData.rs`, `Domain/Dataset.rs`,
`Domain/Lookups.rs`, Interface-Doku `docs/development/interfaces/snv-load.md`,
Tests unter `tests/`.

## Abnahme

Siehe Completion criteria des Tasks; Messung von Payload-Größe und Laufzeit
vorher und nachher mit Familie 2 der Testdaten.
