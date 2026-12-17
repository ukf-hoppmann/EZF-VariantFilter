# TASK-056 — Spec: SNV-Laden verschlanken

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
| Annotation | einmal: Id, Name, Wert; Verweise je Variante bzw. je Vorkommen (siehe unten) |
| Zuordnung | `samples`, `sequences`, `seq_ana_maps` nur als Schlüssel |

Nicht mehr übertragen: alle `created_at`, `changed_at`, `created_by`; Allel-Hashes;
`tool_id` (bis `STORY-004` es braucht); `qc`, `sequence_metadata`, `file_id`,
`reference_genome_id`, `pipeline_id`, Datumsfelder der Analyse; Tabelle
`variants`; Tabelle `annotation_maps`.

## Stand der Umsetzung

- Schritt 1 (erledigt): ungenutzte Spalten und Tabelle `variants` entfernt.
- Schritt 2 (erledigt): Annotationen ohne `annotation_maps` in der Antwort, siehe
  „Annotationen im Payload“; gemessen 12,9 MiB statt 80,6 MiB (lokaler SQL Server,
  Seed-Daten 3 × 5.000 Varianten).
- Für deutlich größere Datenmengen (100k Varianten je Patient) ist zusätzlich
  seitenweises Laden nötig.

## Annotationen im Payload

- `annotations`: jede Annotation der Antwort einmal, `{index, id, annotation_name,
  annotation_value}`; `index` gilt nur in dieser Antwort.
- `variant_annotations`: `{variant_id, ids}` mit den Nummern, die alle geladenen
  Vorkommen der Variante haben, einmal je Variante.
- `occurrence_annotations`: `{occurrence_id, ids}` mit den Nummern, die ein
  Vorkommen darüber hinaus hat.
- Die Annotationen eines Vorkommens sind beide Listen zusammen (verlustfrei
  gegenüber `annotation_maps`). Die Einteilung allgemein/patientenspezifisch
  macht weiterhin das Plugin über `annotations.patient_specific`.
- `SnvRawData` hält `annotations`, `variant_annotations`, `occurrence_annotations`;
  `occurrence_annotation_ids` liefert die Annotationen eines Vorkommens.

## Zuordnung

Das Paar Patient/Analyse kommt aus dem Request und wird von
`snv_selection_check.sql` bestätigt. Die Ladeabfrage erzwingt dieselbe
Bedingung (samples → sequences → seq_ana_maps) beim Auswählen der Vorkommen.
`samples`, `sequences`, `seq_ana_maps` werden noch als Schlüssel übertragen,
weil `Domain/Dataset.rs` daraus die Zuordnung Analyse → Patient bildet und
prüft (`TASK-046`); sie sind klein.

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
