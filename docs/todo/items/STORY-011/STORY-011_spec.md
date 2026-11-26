# STORY-011 — Spec

Entscheidungen stehen in den Notizen; offene Punkte sind hier nicht entschieden.

## Was und warum

Genetische Daten haben die Kette Patient → Analyse → Varianten → Annotationen. Die Annotationen einer Variante sind zweierlei:

1. **Gemeinsame Annotationen** (zum Beispiel OMIM, ICD-10, gnomAD): für eine Variante bei Index, Vater und Mutter identisch. Die DB legt keine Kopien an, sondern verlinkt einen Datensatz.
2. **Patientenindividuelle Annotationen** (zum Beispiel Zygosität, Lesetiefe): je Patient verschieden. Eine Variante kann beim Index HOM, beim Vater HET und bei der Mutter WT sein.

Die individuellen Werte müssen beim jeweiligen Patienten liegen und dürfen nie im gemeinsamen Teil landen oder zwischen Patienten vermischt werden, auch nicht in der gefilterten Liste. Das wäre ein gravierender fachlicher Fehler.

## Heutiger Aufbau (Fakten aus dem Code, nicht an echten Daten geprüft)

- Rohdaten `SnvRawData` (`Domain/RawData.rs`): flache Tabellen als `HashMap<Uuid, Record>`; `annotations` (Id, Name, Wert), `annotation_maps` (Annotation-Id ↔ Vorkommens-Id), `analysis_specific_variants` (Vorkommen: Variante, Analyse, Tool), `seq_ana_maps` (Analyse ↔ Sequenz), `sequences`, `samples`, `patients`.
- Ein **Vorkommen** (`AnalysisSpecificVariant`) ist die Variante in einer Analyse. Annotationen hängen immer an Vorkommen, nie an der Variante selbst. Es gibt keinen „allgemeinen Teil“.
- Geteilte Annotation: ein Datensatz in `annotations`, von mehreren Vorkommen über `annotation_maps` verlinkt. Individuelle Annotation: eigener Datensatz am Vorkommen des Patienten.
- `VariantMap` (`Domain/Dataset.rs`): `variant → patient → [Vorkommens-Ids]`, nur Ids. Der Patient eines Vorkommens kommt über Analyse → Sequenz → Sample → Patient.
- `SnvLookups` (`Domain/Lookups.rs`): unter anderem `annotations_of: Vorkommen → [Annotations-Ids]`.
- Lade-SQL (`sql/snv_loaded.sql`): wählt je Patient genau eine Analyse (`TOP (1) … ORDER BY a.id`). Die IDs sind zufällige GUIDs, die Wahl ist also faktisch zufällig (`TASK-007`).
- Der Code unterscheidet nicht nach „gemeinsam“ und „individuell“; Annotationen werden nach Namen geladen, bekannte Namen werden typisiert (`Domain/Annotation.rs`).
- Filter: Kandidaten sind die Vorkommen des Index-Patienten; der Filter liest Annotationen von Index und Eltern über deren eigene Vorkommen. Pro Patient und Variante zählt das erste Vorkommen (mehrere Caller: `STORY-004`).

## Vorstellung des Projektinhabers (Skizze, nicht entschieden)

Eine Aufteilung nach Varianten: je Variante die gemeinsamen Annotationen genau einmal, und je Patient eine Sammlung seiner individuellen Annotationen, zum Beispiel:

```
"chr1:1:1:A->T": { "allgemein": ["OMIM:XXX", "GNOMAD:0.7"], "UUID-Vater": ["ZYG:HET", "ReadDepth:12"], "UUID-Mutter": [...] }
```

Einschätzung aus der Besprechung: Das Rohmodell trägt die Trennung schon, weil jede Annotation über das Vorkommen eines Patienten erreicht wird. Eine zweite Map mit Werten würde Daten duplizieren; eine Sicht „gemeinsam gegen individuell“ lässt sich aus den Ids ableiten (eine Annotations-Id, die an Vorkommen mehrerer Patienten hängt, ist geteilt).

## Annahme für die weitere Planung

Eine Analyse gehört genau einem Patienten. Das Datenmodell erlaubt mehrere (eine Analyse bündelt Sequenzen über `seq_ana_maps`); dann würden mehrere Patienten dasselbe Vorkommen und damit dieselbe Zygosität teilen. Geprüft am 2026-11-26 (`TASK-041`): Die Upload-API legt je Upload genau einen Patienten mit einer neuen Analyse an und kann keine fremden Proben oder Sequenzen verknüpfen; die DB erzwingt das nicht. Die Annahme gilt als gesichert.

## Randbedingungen

R-CACHE-1 bis R-CACHE-5 (Caches halten Ids; R-CACHE-4 für Lookup-Daten), R-SEC-3.

## Betroffene Dateien (erwartet)

`Domain/RawData.rs`, `Domain/Dataset.rs`, `Domain/Lookups.rs`, `Application/filter_engine/*`, `sql/snv_loaded.sql`, Tests (`tests/helpers/annotation_oracle.rs`, `trio_generator.rs`).

## Abnahme

Die Abschlusskriterien der Story.
