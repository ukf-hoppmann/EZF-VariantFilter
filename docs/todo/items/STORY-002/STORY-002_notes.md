# STORY-002 — Gecachte SNVs filtern und tabellarisch bereitstellen

## State

- Goal/Status: All required children are closed; the story is confirmed by the owner and archived (2026-11-19).
- Next step: None.
- Open:
  - Genes, order of rows, and which derived facts the UI wants per survivor (for example the MOI outcome); decided in the plan of `TASK-029` (2026-11-17)
  - Genlisten comparison and storage form of gene names from 2026-07-27 stays open (2026-07-27)
- Decided:
  - Main cache holds all loaded data; the filtered-result cache holds ordered occurrence ids (plus generation, fingerprint, owner), no records; the response is read from the main cache by lookup (R-CACHE-1) (2026-11-17)
  - The main cache hands out datasets by shared reference, not by copy (R-CACHE-2); a result is valid only for its load generation (R-CACHE-3); derived lookup data belongs to the main cache entry (R-CACHE-4) (2026-11-17)
  - Values the dataset holds, such as the zygosity, are looked up and not copied into the result (2026-11-17)
  - All active filters are combined with AND; MOI, SNV matching, and the stringent gate as decided on 2026-07-27 (2026-07-27)
- References: TASK-025, TASK-026, TASK-027, TASK-028, TASK-029, TASK-022, TASK-010; docs/development/architecture.md (R-CACHE-1..4)

State confirmed after entry 2026-11-19 — Story completed (157bb83a1cc5)


## 2026-07-27 — Filtersemantik

### Discussed
Wie `Application::filter_engine::run_filter` den typisierten Filtervertrag
ohne Mutation des sessionbezogenen SNV-Caches anwendet, und wie MOI-Prüfungen
(DOM, REC, COMP_HET) sowie Custom-/Simple-Filter zusammenspielen.

### Decided
Alle aktivierten Filter werden in der ersten Ausbaustufe konjunktiv (AND)
angewandt; eine spätere OR-Verknüpfung darf nicht verbaut werden.
`SnvCache` enthält gemeinsam veröffentlichte Rohdaten und `variant_map`;
`FilteredResultCache` hält genau ein erfolgreiches Filterergebnis und wird
mit dem nächsten erfolgreichen Load bzw. Session-Ende ersetzt/geleert. Simple
Filter prüfen nur Index-Varianten und reduzieren vor komplexen Prüfungen.
SNVs werden über Chromosom, Position, Referenz- und Alternativallel
verglichen; ein fehlender Eltern-Eintrag gilt als Wildtyp. Der erste
Genvergleich verwendet `hugo_symbol`, bleibt aber austauschbar für eine
spätere Umstellung auf `hgnc_id`. DOM, REC und COMP_HET werden aus Zygosität
und Familienkonstellation ausgewertet; LOH gilt als HOM, `unk` wird
ignoriert. COMP_HET hält bei einem akzeptierten Paar beide heterozygoten
Varianten im selben Gen; ohne Phasing gilt ein passendes Paar zunächst als
COMP_HET. Die noch nicht angebundene Gen-MOI-Prüfklasse liefert `not_known`:
ohne Stringent bleibt der Treffer erhalten, mit Stringent wird er verworfen
(siehe `STORY-003`). Ein aktiver gnomAD-Filter ohne geladene Frequenzspalte
und ein CNV-Filter ohne CNV-Daten liefern einen verständlichen Bad Request.

### Open
Genlisten werden als Schnittmenge beider Wertlisten verglichen; vor der
Produktivsetzung muss die tatsächliche Speicherform von Gennamen validiert
werden.

## 2026-09-25 — Erneute Codeprüfung

### Discussed
Ob die Entscheidungen noch mit dem aktuellen Code übereinstimmen, nachdem
`Application/filter_engine.rs` in ein Modulverzeichnis aufgeteilt wurde.

### Decided
Bestätigt: `run_filter()` bleibt der einzige Orchestrierungs-Einstiegspunkt
(`Application/filter_engine/mod.rs`), Aufteilung in `comparators.rs`,
`complex.rs`, `custom.rs`, `simple.rs`, `trim.rs` ist strukturell, der
öffentliche Vertrag ist unverändert. `FilteredResultCache` existiert
weiterhin in `Application/filtered_cache.rs`.

### Open
Keine neuen.

## 2026-11-17 — One main cache, filtered result as ids

### Discussed

- Measurements on generated trio data showed that, after the filter engine itself was made cheap, the cost of a filter request is mostly the copy of the whole dataset out of the cache, the trimmed copy of the survivors, its clone into the filtered-result cache, and the conversion to a JSON tree (about 11 s of which the filter engine is 1.5 s at 50,000 index variants). Details and numbers: notes of `TASK-029`.
- The owner wants one main cache that holds all data. The filter result consists only of ids, and the cache acts as a lookup; the annotations are read from the main cache. The earlier backlog text only said that the filtered-result cache holds one result for the later pagination; the decision between records and ids had not been recorded.
- Cost of the lookup: cheap (hash lookups by id); only finding the annotations of an occurrence needs an index (occurrence to annotation ids), about 5 percent of the dataset in memory, which makes a page independent of the dataset size.
- Zygosity in the result: the zygosity is an annotation of the dataset and is looked up; copying it would duplicate data. Facts that the filter computes and the dataset does not hold (the MOI outcome, the partner of a compound-heterozygous pair) could be stored next to the id if the UI needs them; whether it does is open.

### Decided

- As in the head. The architecture rules R-CACHE-1 to R-CACHE-4 record it (provisional until the tasks are done).
- Order of the tasks: `TASK-028`, `TASK-029` (first with one pass over the annotation map), `TASK-022` (builds the index and moves it into the cache entry). The engine tasks stay as they are; only the last step of the filter run changes (the trimming is replaced by the id list).

### Open

- The derived facts the UI wants per survivor; the order of rows.

## 2026-11-17 — Owner confirmation of the engine and cache tasks

### Discussed

- `TASK-025`, `TASK-026`, `TASK-027`, `TASK-028`, and `TASK-029` were implemented, verified (273 tests, the MOI matrix report identical, response content equal to the old trimmed copy), and merged into `main`.
- Measured on generated trio data, one filter request at 50,000 index variants went from about 13 s and 3.9 GB peak (with the copy of the dataset and the trimmed result) to about 5.5 s and 0.4 GB. The remaining parts are the preparation, the validation scan over all annotations, building the view, and writing the bytes (notes of `TASK-029`).

### Decided

- The owner confirmed the five tasks on 2026-11-17; they are archived as completed.

### Open

- The validation scan over all annotations (own task or part of `TASK-022`).

## 2026-11-19 — Story completed

### Discussed
All required children are `Completed` (`TASK-024` was rejected). The completion criteria are met: the typed `FilterSettings` contract, the filters, the current user's cache only, the filtered-result cache, the full response of surviving variants (`POST /filterSnvData`), and the paginated retrieval (`GET /getSnvTable`, `TASK-010`). The last child was `TASK-031` (removal of `GET /getSnvCache`).

### Decided
The owner confirmed the story on 2026-11-19; it moves to the archive. Not checked with the real database or the UI (only automated tests and a benchmark). The gene list comparison from 2026-07-27 was not part of the closed work and is not tracked here any more.

### Open
None.
