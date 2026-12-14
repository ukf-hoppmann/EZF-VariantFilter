# STORY-012 — Spec: Datendesign der Variantentabelle

Stand: Entwurf (2026-12-14). Entschiedenes ist als solches markiert; der Rest ist Vorschlag.

## Zweck

Eine Form der Tabellenzeile, mit der die UI (AG Grid, Infinite Row Model, Blöcke zu 100 Zeilen) die SNVs einer Sitzung darstellt, filtert und sortiert. Jeder Endpunkt, der Tabellenzeilen ausliefert, verwendet genau diese Form.

## Entschieden

- Eine Zeile je Variante (SNV-Klasse: Chromosom, Position, Referenz, Alternative; Zeilenkennung ist die `variant_id` wie heute in `table-view.md`).
- Annotationen getrennt in **gemeinsam** (für alle Patienten gültig, einmal je Zeile) und **patientenindividuell** (je Patient). Die Einteilung kommt aus `annotations.patient_specific` (`SnvLookups`, `TASK-045`); die UI braucht die Konfiguration nicht.
- AG-Grid-tauglich: Spalten, Filter- und Sortiermodell der UI passen ohne Umrechnung auf die Spaltenschlüssel der Tabellenabfrage (`variant:<name>`, `general:<name>`, `specific:<patient>:<name>`).
- Werte typisiert: Zahl, Text oder Wahrheitswert, passend zum Datentyp der Spalte.
- Die Patientenrolle (Index, Vater, Mutter) steht nicht in der Antwort; die UI kennt sie aus der Auswahl des Benutzers.
- Zeilen liefert nur `GET /getSnvTable`. `POST /filterSnvData` wendet den Filter an und meldet nur, dass er fertig ist (Quelle, Anzahl), ohne Zeilen.

## Vorschlag (offen)

Zeile:

```json
{
  "variant_id": "a3779415-…",
  "variant":  { "chromosome": "1", "start_position": 100001, "end_position": 100001,
                "reference_allele": "A", "alt_allele": "G" },
  "general":  { "hugo_symbol": ["TESTGENE1"], "CChange": ["c.101A>G"] },
  "specific": { "<patient_id>": { "zygosity": "hom", "t_alt_count": 52 } }
}
```

- Gemeinsamer Wert als Liste: bei Abweichung zwischen Patienten die Vereinigung, wie sie Filter und Sortierung verwenden.
- Individueller Wert genau einer je Patient und Name (mehr verhindert der Ladefehler `AmbiguousAnnotation`). Trägt ein Patient die Variante nicht, fehlt sein Schlüssel; seine Zellen bleiben leer.
- Spaltenschlüssel = Pfad in der Zeile (`variant.chromosome`, `general.hugo_symbol`, `specific.<patient>.zygosity`), damit in AG Grid `field` = `colId` = Schlüssel der Abfrage; das ersetzt die heutigen Schlüssel mit `:`. Voraussetzung: Annotationsnamen ohne Punkt.
- Alternative: flache Zeile mit den Spaltenschlüsseln als Feldnamen (`"general:hugo_symbol"`).
- Spaltenkatalog, getrennt von den Zeilen, einmal je Ladevorgang: je Spalte Pfad, Gruppe, Name, Patient (bei individuell), Datentyp (`number`, `text`, `boolean`), ob Liste. Daraus baut die UI Spaltendefinitionen, Filtertypen und Spaltengruppen je Patient.
- Abgeleitete Felder (MOI-Ergebnis, Lesetiefe): `TASK-033`.
- Nicht in der Zeile: Hashes, `created_*`/`changed_*`, Proben, Sequenzen, Analyse- und Vorkommenstabellen.

## Randbedingungen

- Zeilen werden je Seite per Lookup aus dem Datensatz des `raw`-Teilcaches gelesen (R-CACHE-1, R-CACHE-4, R-CACHE-5); kein neuer Durchlauf über den ganzen Bestand, keine Kopie im Cache.
- Logs enthalten keine Varianten- oder Patientendaten (R-SEC-2).

## Betroffen (für die Folge-Tasks)

- `docs/development/interfaces/table-view.md`, `docs/techdocs/interfaces.md`
- `src/Application/table_view/`, `src/Application/filter_engine/response.rs`, `src/Domain/Lookups.rs`, `src/Domain/SnvFilter.rs`
