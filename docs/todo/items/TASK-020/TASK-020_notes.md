# TASK-020 — COMP_HET im Duo: Known-Disease-Flag des Elternteils auswerten

## State

- Goal/Status: Umgesetzt und geprüft: Duo-Fehler behoben, gemeinsame Known-Regel für Duo und Trio, Vererbung pro Variante einmal ermittelt; wartet auf Bestätigung (2026-11-19).
- Next step: Bestätigung durch den Projektinhaber (2026-11-19).
- Open: None
- Decided:
  - Der Vertrag (`filter-contract.md`) gilt, die Engine wird angepasst (2026-11-17).
  - Fix und Performance-Umbau in einer Änderung, kein eigener Task (2026-11-19).
  - Vererbung jeder Variante wird einmal ermittelt, die Paarprüfung vergleicht nur Ergebnisse; Paarstruktur und Gen-Gruppierung bleiben (2026-11-19).
  - Eine gemeinsame Known-Regel für Duo und Trio; Flag eines nicht vorhandenen Elternteils wird weiter nicht ausgewertet (2026-11-19).
  - Signatur von `comp_het_disease_known_satisfied` geändert (arbeitet auf `FamilyEvidence`); zwei Bestandstests in `Moi.rs` nur mechanisch angepasst, gleiche Eingaben und Erwartungen (2026-11-19).
- References: Spec TASK-020_spec.md; `docs/test/filter_test/2026-11-19_moi_matrix.md`; `src/Domain/Moi.rs`; `src/Application/filter_engine/complex.rs`; `docs/development/interfaces/filter-contract.md`; `STORY-002`

State confirmed after entry 2026-11-19 — Umsetzung (74763c715b02)

## 2026-11-17 — Fund aus der MOI-Matrix

### Discussed

- Die Funktionsprüfung `moi_matrix` (`cargo test --test moi_matrix`) vergleicht die Engine mit den Tabellen des Filtervertrags. Alle gültigen Zellen von DOM, REC und COMP_HET stimmen überein, bis auf zwei.
- Betroffen: COMP_HET im Duo, `check_for_denovo` gesetzt und das Known-Flag des gewählten Elternteils gesetzt (Vater: `dn+V`, Mutter: `dn+M`), wenn dieser Elternteil keine der beiden Index-Varianten trägt.
- Die Engine behält das Paar (als de novo). Der Vertrag verlangt: „each enabled known-disease parent must supply at least one distinct component“, das Paar muss also verworfen werden.
- Ursache: `comp_het_duo_outcome` in `src/Domain/Moi.rs` wertet `paternal_disease_known`/`maternal_disease_known` nicht aus. Im Trio wird es über `comp_het_disease_known_satisfied` ausgewertet, dort gibt es keine Abweichung.
- Nicht betroffen: Index-only, Trio, DOM, REC und alle COMP_HET-Duo-Fälle ohne Known-Flag oder mit mindestens einer vom Elternteil getragenen Komponente.

### Decided

- Der Vertrag gilt (Entscheidung des Projektinhabers, 2026-11-17). Die Engine wird angepasst, nicht der Vertrag.

### Open

- Offen bleibt bewusst, ob Known-Flags für nicht gewählte Eltern bzw. beide Flags bei DOM/REC im Backend abgelehnt werden sollen. Das ist nicht Teil dieses Tasks (die Engine ignoriert sie derzeit stillschweigend).

## 2026-11-19 — Lösungsweg und Umfang

### Discussed

- Frage: neuer Filter oder bestehender? Es bleibt `CompHetFilter`; Index-only, Duo und Trio laufen durch `pair_outcome`. Der Fehler ist nur ein fehlender Aufruf im Duo-Zweig.
- Frage: dieselbe Funktion wie im Trio? Die Regel ist gleich (erkrankter Elternteil liefert mindestens eine Komponente). `comp_het_disease_known_satisfied` verlangt im Trio aber zusätzlich, dass der andere Elternteil Wildtyp ist (`father_only`/`mother_only`). Im Duo gibt es keinen anderen Elternteil.
- Option A: kleine Schwesterfunktion nur fürs Duo. Vorteil: kleiner Umbau; Nachteil: noch eine Sonderfunktion.
- Option B: eine Vererbungsprüfung pro Variante für beide Eltern, auf der die Known-Prüfung aufbaut (so hatte es der Projektinhaber ursprünglich angelegt: eine Funktion, die für Vater und Mutter wiederverwendet wird).
- Gen-Gruppierung ist schon vorhanden (`by_gene`, nur Het-Kandidaten, Paare nur im Gen, n·(n−1)/2 ohne Wiederholung). Offen war die Leistung: `pair_outcome` schlägt die Elternzygosität pro Paar nach, jede Variante also bis zu (n−1)-mal. Nicht gemessen.

### Decided

- Option B (Projektinhaber, 2026-11-19), mit Vorab-Bewertung pro Variante in derselben Änderung statt in einem eigenen Task.
- Die paarweise Struktur und die Gen-Gruppierung bleiben, weil sie getestet sind; ergebnisgleiche Umstellung, gesichert durch vorhandene Tests und `moi_matrix`.
- Completion criteria entsprechend erweitert (Kriterien 3 bis 5, Docs in 7).

### Open

- None

## 2026-11-19 — Umsetzung

### Discussed

- Test zuerst: fünf Duo-Tests in `tests/implementation/unit/filter_engine/moi.rs` (Vater und Mutter, Elternteil trägt nichts / eine / beide / `unk`, mit und ohne Flag). Vorher schlug genau der Fehlerfall fehl.
- `Domain/Moi.rs`: neue `comp_het_pair_outcome` (Index-only, Duo, Trio) und eine Known-Regel auf `FamilyEvidence`; `father_only`/`mother_only` ersetzt durch `supplied_by_father`/`supplied_by_mother`. Im Trio muss der andere Elternteil weiter Wildtyp sein, im Duo gibt es keinen anderen.
- `complex.rs`: die Zygosität der Eltern wird je Het-Kandidat einmal ermittelt (`evidence_of`), die Paarschleife vergleicht nur noch. `pair_outcome` entfiel.
- Ergebnis: `cargo test` komplett grün, `moi_matrix` 0 Abweichungen (vorher 2, nur diese zwei Zellen haben sich geändert). Vertrag: nur die Duo-Zeile der COMP_HET-Tabelle präzisiert.
- Nicht gemessen: die Leistungswirkung (kein Benchmark gelaufen).

### Decided

- Signaturänderung der Known-Funktion ist nötig, weil sie auch das Duo bedienen muss; die zwei betroffenen Bestandstests wurden nur im Aufruf angepasst.

### Open

- None
