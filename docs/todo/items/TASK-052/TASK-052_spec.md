# TASK-052 — Spec: Spaltendefinition der Variantentabelle (`GET /getSnvColumns`)

Stand: 2026-12-14. Grundlage: Spec und Notizen von `STORY-012`.

## Was und warum

AG Grid (Infinite Row Model) braucht die Spalten, bevor es die erste Seite anfragt; die Anfrage enthält schon Filter- und Sortiermodell der Spalten. Aus den Zeilen lassen sich die Spalten nicht zuverlässig ableiten: Eine Seite enthält nicht jede Spalte (seltene Annotationen, Patienten ohne Variante auf der Seite), und der Typ ist an einzelnen Werten nicht erkennbar. Die Spalten ändern sich nur mit einem neuen Ladevorgang. Deshalb ein eigener Endpunkt, einmal je Ladevorgang abgerufen (Entscheidung des Projektinhabers 2026-12-14; verworfen: Spalten mit jeder Seite von `getSnvTable`).

## Schnittstelle

`GET /getSnvColumns`, ohne Parameter; Sitzung und Besitzer wie bei den anderen Endpunkten.

```json
{ "generation": 3,
  "columns": [
    { "path": ["variant", "chromosome"],  "group": "variant",  "label": "chromosome",  "type": "text" },
    { "path": ["variant", "start_position"], "group": "variant", "label": "start_position", "type": "number" },
    { "path": ["general", "hugo_symbol"], "group": "general",  "label": "hugo_symbol", "type": "text" },
    { "path": ["specific", "300bf466-…", "zygosity"], "group": "specific", "label": "zygosity",
      "type": "enum", "values": ["het", "hom", "loh", "unk"] },
    { "path": ["specific", "300bf466-…", "t_alt_count"], "group": "specific", "label": "t_alt_count", "type": "number" } ] }
```

- `generation`: Ladegeneration des Datensatzes (fortlaufende Nummer je Sitzung, steigt mit jedem erfolgreichen Ladevorgang; `generation` in `snv-load.md`). `getSnvTable` liefert sie ebenfalls; weicht sie ab, holt die UI die Spalten neu.
- `path`: Liste, eindeutig; Ort des Werts in der Zeile von `getSnvTable` und Name der Spalte in der Tabellenabfrage. Kein eigener `key`: Die UI bildet ihre Spalten-ID selbst aus dem Pfad, und niemand zerlegt Zeichenketten; ein Name mit `:` oder `.` ist kein Problem.
- `group`: `variant`, `general` oder `specific`; für Spaltengruppen im Kopf des Grids. Bei `specific` ist das zweite Pfadglied die `patient_id`.
- `label`: Anzeigename = `annotation_name` aus der DB, bei Variantenfeldern der Feldname. Zuordnung über die Konfiguration: `TASK-055`. Die Rolle (Index, Vater, Mutter) setzt die UI; sie kennt sie aus der Auswahl des Benutzers.
- `type`: `number`, `text`, `boolean` oder `enum`. Wo das Backend den Typ kennt, wird er geliefert, sonst `text`. Heute bekannt: `annotation_kind` in `src/Domain/Annotation.rs` (zygosity → `enum`; `t_ref_count`, `t_alt_count`, `n_ref_count`, `n_alt_count` → `number`; `is_tumorsuppressor`, `is_oncogene`, `is_hotspot`, `is_flag`, `is_gene_positive_list` → `boolean`); Positionen → `number`; übrige Variantenfelder → `text`.
- `values`: nur bei `enum`, die möglichen Werte für den Filter (Zygosität: `het`, `hom`, `loh`, `unk`). Werte außerhalb davon liefert die Zeile als Text, mit einer Warnung beim Laden (siehe `TASK-053`).

Inhalt und Reihenfolge:

- Alle Spalten des geladenen Bestands: die Variantenfelder (`chromosome`, `start_position`, `end_position`, `reference_allele`, `alt_allele`, `variant_type`), alle gemeinsamen Annotationsnamen, und für jeden geladenen Patienten jeder individuelle Annotationsname (je Patient und Name ein eigener Eintrag).
- Gemeinsam/individuell nach `annotations.patient_specific` (`SnvLookups::general_names` / `specific_names`, `TASK-045`).
- Reihenfolge: `variant`, dann `general` alphabetisch, dann `specific` je Patient (Reihenfolge der Patienten wie `SnvLookups::patients`) alphabetisch. Anzeige und Reihenfolge im Grid bestimmt die UI.
- Abgeleitete Spalten (MOI-Ergebnis, Lesetiefe) kommen mit `TASK-033` dazu.

## Randbedingungen

- Die Definition wird beim Laden gebaut, vor `publish`, außerhalb jeder Sperre, und gehört zum `raw`-Eintrag (R-CACHE-4, R-CONC-1). Eine Anfrage baut nichts.
- Fehler über die vorhandenen Einträge des Fehler-Enums (kein Bestand, fremder Besitzer, Abbruch); ein neuer Eintrag nur mit Begründung im Plan (R-ERR-4).
- Logs ohne Patienten- oder Variantendaten (R-SEC-2).

## Betroffen

- `src/Api/mod.rs` (Manifest, Handler), `src/Domain/Lookups.rs` oder ein neuer Domain-Typ für die Spaltendefinition, `src/Domain/Annotation.rs` (Typen), Ladeweg in `src/Application/`.
- `docs/development/interfaces/table-view.md` (oder eigene Interface-Doku), `docs/techdocs/interfaces.md`.
