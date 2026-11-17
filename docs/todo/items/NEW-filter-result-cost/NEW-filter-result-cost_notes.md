# NEW-filter-result-cost — Analyze the cost of building and delivering the filtered result

## State

- Goal/Status: Item created from the measurement after the projection; analysis not started. (2026-11-17)
- Next step: Owner approves the plan for the analysis. (2026-11-17)
- Open:
  - Which of the ways to reduce the cost is wanted, after the analysis (2026-11-17)
- Decided:
  - This task only analyzes and proposes; implementation follows as new items (2026-11-17)
- References: Spec NEW-filter-result-cost_spec.md; NEW-filter-projection; NEW-filter-benchmark; TASK-010; src/Application/filter_engine/trim.rs; src/Api/mod.rs

State confirmed after entry 2026-11-17 — Origin and first findings (4594d417bfae)

## 2026-11-17 — Origin and first findings

### Discussed

- Measurement after `NEW-filter-projection` (generated trio data, 29 annotations per occurrence, release build, one machine): at 50,000 index variants the request took 4.23 s: preparation 1.55 s, filter passes 0.08 s, trimming the result about 2.4 s.
- Memory at 10,000 index variants (resident size relative to before the request): the cached dataset itself about 235 MB; the preparation of a request about 12 MB; the filter passes about 0 MB; the trimmed result about 100 MB (4,250 surviving variants, 127,500 annotation records). The 110 MB seen earlier were therefore almost entirely the result copy, not the preparation.
- The request holds the survivors several times: the trimmed `SnvRawData`, a clone for the filtered-result cache, a `serde_json::Value`, and the serialized bytes (from reading `Api::filter_snv_data`; to be verified by measurement in this task).
- The owner asked for a task about what the step does, what the benefit of a change is, and how to implement it.

### Decided

- Analysis task first; no production change here.

### Open

- Which option to implement.
