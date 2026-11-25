# TASK-044 — Entscheiden: Groß-/Kleinschreibung bei Umlauten im Filter

## State

- Goal/Status: Befund beim Prüfen der Umlaute; Entscheidung nötig, noch nicht besprochen. (2026-11-25)
- Next step: Unicode-Vergleich oder nur ASCII entscheiden. (2026-11-25)
- Open:
  - Unicode-Vergleich (`to_lowercase`, Speicherzuweisung je Vergleich, oder ein zeichenweiser Vergleich) oder nur ASCII mit dokumentierter Grenze (2026-11-25)
  - Ob der Vergleich von Gennamen (`any_in_text`) und eigenen Filtern derselben Regel folgt (2026-11-25)
  - Wirkung auf den Filter-Benchmark (der Bytevergleich vermeidet Speicherzuweisungen mit Absicht) (2026-11-25)
- Decided:
  - Noch nichts (2026-11-25)
- References: `src/Application/filter_engine/comparators.rs`; `TASK-043`

State confirmed after entry 2026-11-25 — Befund (5d6f6d7f1142)

## 2026-11-25 — Befund

### Discussed

- `compare_text` und `any_in_text` nutzen `eq_ignore_ascii_case` und eine Bytefenster-Suche: kein Absturz bei Nicht-ASCII-Text (kein Schneiden an Zeichengrenzen; geprüft), aber `ö` ist nie gleich `Ö`, und `ß` nie gleich `SS`. Die Doku sagt nur „case-insensitive in the first release“.
- Option 1, Unicode-Vergleich: korrekt für deutschen Text; kostet mehr je Vergleich, und die früheren Messungen vermieden Speicherzuweisungen. Ein zeichenweiser Vergleich ohne Zuweisung ist möglich.
- Option 2, nur ASCII: keine Kosten; im Filtervertrag dokumentieren. Gennamen und Annotationswerte aus den Quellen sind meist ASCII, Freitextspalten vielleicht nicht.
- Empfehlung: entscheiden, nachdem der Projektinhaber gesehen hat, welche Spalten in echten Daten Nicht-ASCII-Text tragen.

### Decided

- Nichts.

### Open

- Siehe Kopf.
