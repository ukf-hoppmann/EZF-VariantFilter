# NEW-data-handling-annotations — Datenhaltung: gemeinsame und patientenindividuelle Annotationen sauber getrennt halten

## State

- Goal/Status: Aus der Besprechung zu `STORY-009` herausgelöst, damit das Datenhandling getrennt geplant werden kann; Ist-Zustand aus dem Code erfasst, nichts entschieden. (2026-11-25)
- Next step: Schema und ein echtes Trio-Beispiel der MolgenDB besorgen und den Aufbau damit belegen. (2026-11-25)
- Open:
  - Trägt das Rohmodell die Trennung, oder braucht es eine eigene Sicht „gemeinsam je Variante, individuell je Patient“ (2026-11-25)
  - Ob die DB gemeinsame Annotationen wirklich als einen verlinkten Datensatz hält (bisher nur Aussage des Projektinhabers und Folgerung aus `annotation_maps`) (2026-11-25)
  - Ob beim Laden geprüft wird, dass eine Analyse nur einen Patienten hat (2026-11-25)
  - Ob ein Test ausdrücklich absichert, dass Zygosität von Index und Eltern getrennt bleibt (2026-11-25)
- Decided:
  - Weitere Planung geht davon aus, dass eine Analyse nur einen Patienten hat; die Frage steht als Memo für den Sprint 2026-12-01 (2026-11-25)
- References: Spec NEW-data-handling-annotations_spec.md; STORY-009, TASK-041, STORY-004, STORY-007

State confirmed after entry 2026-11-25 — Problem und Ist-Zustand (aus der Besprechung zu STORY-009) (0d8ebf9da8d1)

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
