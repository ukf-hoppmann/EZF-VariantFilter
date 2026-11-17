# NEW-filter-result-cost — Analyze the cost of building and delivering the filtered result

## State

- Goal/Status: Item created from the measurement after the projection; analysis not started. A further finding: every filter request first copies the whole cached dataset. (2026-11-17)
- Next step: Owner approves the plan for the analysis. (2026-11-17)
- Open:
  - Which of the ways to reduce the cost is wanted, after the analysis; the owner's idea (survivor ids in the cache, response read from the cached dataset) is the first candidate (2026-11-17)
- Decided:
  - This task only analyzes and proposes; implementation follows as new items (2026-11-17)
- References: Spec NEW-filter-result-cost_spec.md; NEW-filter-projection; NEW-filter-benchmark; TASK-010; src/Application/filter_engine/trim.rs; src/Api/mod.rs

State confirmed after entry 2026-11-17 — Dataset copy and the owner's idea (c4e874d1df0d)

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

## 2026-11-17 — Dataset copy and the owner's idea

### Discussed

- The owner asked whether the filter should only produce the set of surviving variants and the response should be read from the cached dataset, and what the trimmed result in the cache is for.
- What the code does: the filter engine returns a trimmed copy of the dataset (`SnvRawData`), and the Api stores a further copy of it in the filtered-result cache. The backlog says the cache holds exactly one successful filter result and is meant for the later pagination (`TASK-010`: "pagination over the existing filtered-result cache"; the contract says pagination must reuse one complete evaluation through a separate, user-scoped cache). No backlog entry decides between storing records and storing ids; the owner's idea (store ids, read from the cached dataset) is not in conflict with it.
- New finding: `SnvCacheStore::current` clones the whole cache entry, dataset included, on every filter request. Measured on generated trio data (29 annotations per occurrence, release build): 10,000 index variants 0.25 s and 231 MB; 50,000 index variants 1.13 s and 963 MB. This was not part of the earlier measurement, which called the filter engine on a dataset reference directly; the cost of a real request is therefore higher than reported on 2026-11-17 for the projection.
- The owner's idea only works if the SNV cache hands the dataset out by shared reference instead of a copy.

### Decided

- The owner's idea is the first option of the analysis; criterion 1 now includes the dataset copy.

### Open

- Which option to implement, after the analysis.
