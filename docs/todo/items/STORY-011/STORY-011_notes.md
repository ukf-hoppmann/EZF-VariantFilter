# STORY-011 — Datenhaltung: gemeinsame und patientenindividuelle Annotationen sauber getrennt halten

## State

- Goal/Status: Abgeschlossen am 2026-11-27 durch den Projektinhaber; die Trennung ist durch `TASK-045` und `TASK-046` umgesetzt und getestet. (2026-11-27)
- Next step: Keiner. (2026-11-27)
- Open:
  - Keine; der echte Bestand der MolgenDB wurde nicht abgefragt (bewusst akzeptiert). (2026-11-27)
- Decided:
  - Weitere Planung geht davon aus, dass eine Analyse nur einen Patienten hat; geprüft in `TASK-041`, abgesichert durch den Ladefehler in `TASK-046` (2026-11-27)
  - Das Rohmodell (`SnvRawData`, `VariantMap`) bleibt unverändert; die Trennung kommt über Lookup-Maps (`general_of`, `specific_of`) aus `TASK-045` (2026-11-27)
  - Beleg des Aufbaus aus Dev-DB und Upload-Code genügt; kein echtes Trio-Beispiel nötig (2026-11-27)
- References: Spec STORY-011_spec.md; STORY-009, TASK-041, TASK-045, TASK-046, STORY-004, STORY-007

State confirmed after entry 2026-11-27 — Abschluss (a87cd942a7ae)


## 2026-11-25 — Problem und Ist-Zustand (aus der Besprechung zu STORY-009)

### Discussed

- Problem: Annotationen einer Variante sind teils gemeinsam (OMIM, ICD-10, gnomAD; bei Index, Vater, Mutter identisch, in der DB als ein verlinkter Datensatz) und teils patientenindividuell (Zygosität, Lesetiefe; Index kann HOM sein, Vater HET, Mutter WT). Individuelle Werte dürfen nie im gemeinsamen Teil landen oder zwischen Patienten vermischt werden, auch nicht in der gefilterten Liste.
- Ist-Zustand: Annotationen hängen nur an Vorkommen (Variante in einer Analyse), nie an der Variante. Das Rohmodell hat keinen „allgemeinen Teil“, in den Individuelles geraten könnte. Geteilte Annotation = ein Datensatz mit mehreren Verweisen aus `annotation_maps`; individuelle = eigener Datensatz am Vorkommen des Patienten. Der Code unterscheidet nicht nach gemeinsam/individuell.
- Vorstellung des Projektinhabers: eine Map nach Varianten, je Variante die gemeinsamen Annotationen einmal und je Patient eine Sammlung der individuellen. Einschätzung: schon durch das Rohmodell abgedeckt; eine zweite Map mit Werten würde duplizieren, eine abgeleitete Sicht über Ids genügt. Nicht entschieden.
- Wissensquelle: Der Aufbau ist nur aus dem Plugin-Code gefolgert (Lade-SQL, Record-Typen, Testfixture); weder echtes Schema noch echte Daten wurden gesehen. Hilfreich wären das Schema (DDL oder ER-Diagramm von `annotations`, `annotation_maps`, `analysis_specific_variants`, `seq_ana_maps`, mit Schlüsseln und Unique-Constraints) und ein kleiner echter Trio-Export für eine Variante.
- Mögliche Vermischungsstellen: die Regel „erstes Vorkommen je Patient und Variante“ bei mehreren Callern (`STORY-004`) und eine Analyse, die mehreren Patienten gehört (dann dasselbe Vorkommen, dieselbe Zygosität). Lade-SQL wählt je Patient eine Analyse; teilen sich zwei Patienten die gewählte Analyse, entsteht der zweite Fall.
- Ob ein Test die Trennung von Index- und Eltern-Annotationen ausdrücklich absichert, wurde nicht geprüft; die Helfer `annotation_oracle.rs` und `trio_generator.rs` deuten darauf hin.

### Decided

- Die weitere Planung nimmt an: eine Analyse hat genau einen Patienten. Offene Frage als Memo für den Sprint 2026-12-01.

### Open

- Siehe Kopf.

## 2026-11-27 — Abschluss

### Discussed

- Prüfung der Abschlusskriterien: Kriterium 3 (Tests: `projection.rs`, `lookups.rs`, `columns.rs`), 4 (`TASK-046`) und 5 (`TASK-045`, `TASK-046`) erfüllt. Kriterium 1 nur über Dev-DB (25 Patienten, ohne Daten) und Upload-Code belegt, kein echtes Trio-Beispiel; Kriterium 2 faktisch durch `TASK-045` entschieden (Rohmodell bleibt, Lookup-Maps allgemein/spezifisch).

### Decided

- Der Projektinhaber akzeptiert den Stand für Kriterium 1 und 2 und bestätigt die Story als abgeschlossen (2026-11-27).

### Open

- Keine.
