# TASK-020 – Spec: COMP_HET im Duo mit Known-Disease-Flag, gemeinsame Vererbungsprüfung

## Was und warum

Die COMP_HET-Auswertung im Duo ignoriert `paternal_disease_known` bzw.
`maternal_disease_known` (Fund der Funktionsprüfung `moi_matrix`). Der Vertrag
(`docs/development/interfaces/filter-contract.md`, Abschnitt „MOI test
matrix“) verlangt: Jeder erkrankte Elternteil muss mindestens eine Komponente
liefern. Der Vertrag gilt, die Engine wird angepasst (Entscheidung
2026-11-17).

Der Fehler wird nicht mit einer Sonderfunktion nur für das Duo behoben. Die
Vererbung einer Variante wird einmal je Elternteil bestimmt, und Duo und Trio
nutzen dieselbe Regel. Dabei wird die Vererbung jeder Variante nur einmal pro
Gen ermittelt statt bei jedem Paar (Entscheidung 2026-11-19, beides in einer
Änderung).

## Ist-Zustand

- Ein Filter, `CompHetFilter` (`src/Application/filter_engine/complex.rs`).
  `matching_occurrences` gruppiert die Het-Kandidaten nach Gen und bildet Paare
  innerhalb des Gens (n·(n−1)/2, ohne Wiederholung und ohne Selbstpaare).
- `pair_outcome` wählt je nach vorhandenen Eltern (keiner, einer, beide) die
  Regel aus `src/Domain/Moi.rs`: `comp_het_index_only_outcome`,
  `comp_het_duo_outcome`, `comp_het_trio_outcome`; im Trio zusätzlich
  `comp_het_disease_known_satisfied` (mit `father_only`/`mother_only`).
- Pro Paar wird `ctx.parent_zygosity` für beide Varianten aufgerufen, eine
  Variante wird in einem Gen also bis zu (n−1)-mal nachgeschlagen.
- Im Duo-Zweig wird das Known-Flag nicht geprüft (der Fehler).

## Soll-Zustand

### Vererbung einmal pro Variante

- Vor der Paarbildung wird für jede Het-Variante eines Gens ihre Vererbung
  ermittelt: je vorhandenem Elternteil die Zygosität (`Wt`, `Het`, `Hom`,
  `Indeterminate`). Das geschieht einmal pro Variante und Gen-Lauf.
- Als Ergebnis dient der vorhandene Baustein `FamilyEvidence`
  (`index`, `father`, `mother`); es wird kein neuer Typ für denselben Zweck
  angelegt. Nicht vorhandene Elternteile sind `None` und bedeuten
  „unbekannt“, nicht „Wildtyp“.
- Die Paarprüfung bekommt diese fertigen Ergebnisse und macht keinen Zugriff
  auf den Kontext mehr. Gen-Gruppierung und Paarschleife bleiben.
- Die Ermittlung der Zygosität bleibt in `Application` (sie braucht den
  `FilterContext`); die Regeln bleiben in `Domain/Moi.rs`.

### Eine Known-Regel für Duo und Trio

Eine Funktion in `Domain/Moi.rs` prüft die Known-Flags auf den vorbereiteten
Ergebnissen beider Komponenten. Sie ersetzt `father_only`/`mother_only` in der
bisherigen Form und gilt für Duo und Trio:

- Eine Komponente ist „vom Elternteil geliefert“, wenn dieser Elternteil sie
  als Het oder Hom trägt.
- Im Trio zählt sie für den Vater nur, wenn die Mutter Wildtyp ist, und
  umgekehrt (unverändert, Vertrag: „a component used to meet paternal
  inheritance must be WT in the mother, and vice versa“). `Indeterminate` des
  anderen Elternteils erfüllt das nicht.
- Im Duo gibt es keinen anderen Elternteil, also genügt: Der Elternteil trägt
  die Komponente (Het oder Hom). Maßgeblich ist das Flag des vorhandenen
  Elternteils (Vater: `paternal_disease_known`, Mutter:
  `maternal_disease_known`).
- Sind beide Flags im Trio gesetzt, muss jeder Elternteil eine andere
  Komponente liefern (unverändert).

Die Known-Regel wird zusätzlich zur Herkunftsregel angewendet, wie bisher im
Trio: Erst muss das Paar nach `check_for_denovo` und Zygosität gültig sein,
dann darf die Known-Regel es nicht verwerfen.

### Duo-Fall im Ergebnis

| Duo, Known-Flag des Elternteils | Elternteil trägt | Ergebnis |
| --- | --- | --- |
| nicht gesetzt | beliebig | wie bisher |
| gesetzt | keine Komponente | Paar verworfen, auch bei `check_for_denovo` |
| gesetzt | mindestens eine Komponente | wie bisher (behalten; de-novo-Anteil nur mit `check_for_denovo`) |
| gesetzt | `Indeterminate` bei einer Komponente | verworfen (wie bisher) |

## Randbedingungen

- Das Verhalten von Index-only, Trio, DOM und REC darf sich nicht ändern. Die
  Signatur von `comp_het_disease_known_satisfied` ändert sich (sie bekommt
  `FamilyEvidence`); nur die Aufrufe der zwei Bestandstests dazu werden
  angepasst, Eingaben und Erwartungen bleiben. Die übrigen vorhandenen Tests (`src/Domain/Moi.rs`, `tests/implementation/unit/filter_engine`,
  `tests/filter`) bleiben unverändert grün; ein Test, der angepasst werden
  müsste, zeigt einen Fehler im Umbau an und wird nicht „repariert“.
- Schichten und Regeln: `Domain` kennt weder Kontext noch Vertragstypen
  (R-LAYER-1, R-LAYER-3); keine Panics, kein `unwrap` (R-ERR-3); keine
  Patientendaten in Logs (R-SEC-2). Es entsteht keine neue Fehlerart.
- Eine Leistungsänderung ist nicht das Ziel in Zahlen; das Ergebnis muss
  identisch sein. Eine Messung ist nicht Teil dieser Änderung
  (`tests/implementation/integration/filter_benchmark.rs` kann danach
  optional laufen).

## Betroffene Dateien

- `src/Domain/Moi.rs`: gemeinsame Known-Regel, ggf. Vereinheitlichung der
  Herkunftsregeln für Duo und Trio; Modul-Kopfkommentar und Tests.
- `src/Application/filter_engine/complex.rs`: Vorab-Ermittlung pro Variante,
  `pair_outcome` arbeitet auf den fertigen Ergebnissen.
- `tests/implementation/unit/filter_engine/moi.rs`: Implementierungstest für
  den Duo-Fall (Vater und Mutter) und Gegenfälle; `moi_matrix`
  (`tests/functional/filters/moi_matrix/`) als Funktionsprüfung.
- Docs: `docs/development/interfaces/filter-contract.md` (nur falls die
  Duo-Zeile der COMP_HET-Tabelle präzisiert wird),
  `docs/development/interfaces.md` bzw. der Katalog der Bausteine, falls dort
  die geänderten Funktionen stehen, und die Techdocs, falls Verhalten
  dokumentiert ist.

## Nicht Teil dieser Änderung

- Ob Known-Flags für nicht gewählte Eltern oder beide Flags bei DOM/REC im
  Backend abgelehnt werden: bleibt offen, die Engine ignoriert sie weiter.
- Änderungen an Gen-MOI/`stringent`.
- Änderung der Paarstruktur (Gen-Set statt paarweise): bewusst nicht, weil
  getestet und ergebnisgleich.

## Abnahme

Die Completion criteria von `TASK-020` in `TODO.md`. Beobachtbar:
`cargo test` grün, `cargo test --test moi_matrix` ohne Abweichung.
