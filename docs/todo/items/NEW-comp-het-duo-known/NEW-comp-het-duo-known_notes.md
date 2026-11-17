# NEW-comp-het-duo-known — COMP_HET im Duo: Known-Disease-Flag des Elternteils auswerten

## State

- Goal/Status: Fehler gefunden, Vertrag gilt; Behebung noch nicht begonnen (2026-11-17).
- Next step: In `Domain/Moi.rs` das Known-Flag in `comp_het_duo_outcome` auswerten, mit Test (2026-11-17).
- Open: None
- Decided:
  - Der Vertrag (`filter-contract.md`) gilt, die Engine wird angepasst (2026-11-17).
- References: `docs/test/filter_test/2026-11-17_moi_matrix.md`; `src/Domain/Moi.rs`; `src/Application/filter_engine/complex.rs`; `docs/development/interfaces/filter-contract.md`; `STORY-002`

State confirmed after entry 2026-11-17 — Fund aus der MOI-Matrix (b8ae4592aea4)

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
