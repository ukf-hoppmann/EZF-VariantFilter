# TASK-021 — Benchmark the filter engine with generated trio data

## State

- Goal/Status: Done and confirmed by the owner on 2026-11-18. (2026-11-18)
- Next step: Later runs after `TASK-022`/`TASK-023` are compared with the table in this log. (2026-11-18)
- Open:
  - None (2026-11-18)
- Decided:
  - Baseline is the current engine only; the later comparison is for `TASK-022`, `TASK-023` (`TASK-024` rejected, 2026-11-18)
  - Extra memory is measured with a counting `#[global_allocator]` inside the benchmark test only (2026-11-18)
  - Setup time = building the dataset (`SnvDataset::try_from_raw_data`); filter time = the `run_filter` call; the engine is not touched (2026-11-18)
  - Sizes are 10,000 and 100,000 index variants; 1,000,000 is not tried, the completion criteria say so (2026-11-18)
  - The quadratic `SnvRawData::validate` became its own task and is fixed (2026-11-18)
  - Data are generated at run time in memory with a fixed seed; no data in the repository (2026-11-18)
- References: Spec TASK-021_spec.md; TASK-022, TASK-023; STORY-002

State confirmed after entry 2026-11-18 — TASK-024 rejected (77074a8c8c09)

## 2026-11-18 — Clarification of the spec

### Discussed

- The spec named `TASK-025` and `TASK-027` as comparison points, but both are already `Completed`. Old commits would hardly compile with the benchmark (changed `run_filter`/dataset API). Option measured on old commits only where it costs no effort.
- Memory measurement: counting allocator (exact, no new crate) versus `VmHWM` from `/proc` (simple, Linux only, inexact).
- "Setup time": `run_filter` builds `PreparedDataset` internally and reports no times; splitting inside the engine is out of scope.
- Size: 40 annotations per occurrence and three patients give about 120 million annotation-map records at 1,000,000 index variants (rough estimate, record sizes not measured); 10,000,000 is out of reach.

### Decided

- Baseline = current engine; old commits only where possible without effort.
- Counting allocator; setup = dataset build, filter = `run_filter`.
- Start small (10,000, 100,000), measure memory, and only then try 1,000,000. The annotations per occurrence stay configurable and are printed with the result so results stay comparable.

### Open

- Whether 1,000,000 index variants fit into memory (after the first measurements).

## 2026-11-18 — Implementation and first result

### Discussed

- Generator `tests/helpers/trio_generator.rs` (three patients, shared share 0.3, fixed seed) and the ignored test `tests/implementation/integration/filter_benchmark.rs` (registered as `[[test]]` `filter_benchmark`) with a counting allocator. A fast, non-ignored test checks that the generated data build a valid dataset and run the typical request. `tests/README.md` explains the run.
- First result for the current engine (release build, 4 cores, 15 GB RAM, 40 annotations per occurrence, request: read depth >= 20, impact HIGH/MED, DOM with father and mother):

  | Index variants | Occurrences | Annotation rows | Setup time | Dataset memory | Filter time | Extra memory peak | Kept |
  |---|---|---|---|---|---|---|---|
  | 10,000 | 16,016 | 640,640 | 0.39 s | 214.5 MiB | 0.59 s | 28.0 MiB | 938 |
  | 100,000 | 159,878 | 6,395,120 | 92.3 s | 1754.6 MiB | 8.3 s | 276.1 MiB | 9,924 |

- Memory is linear (about 17.5 MiB per 1,000 index variants at 40 annotations), so 1,000,000 would need about 17 GB for the dataset alone and does not fit this machine at 40 annotations. 1,000,000 stays untried; with fewer annotations per occurrence it could be tried.
- Filter time grows about 14 times for 10 times the variants and extra memory about 10 times.
- Finding outside this task: the setup time grows far faster than the data (0.39 s to 92 s for 10 times the data). `SnvRawData::validate` counts, for every occurrence, the matching `simple_variants` by scanning all of them (`src/Domain/RawData.rs`, `simple_variant_count`), so the dataset build is quadratic. At 1,000,000 index variants it would take hours. Not changed here (the engine and the domain are out of scope for this task).

### Decided

- Task is done by the criteria; the quadratic validation is reported to the owner as a possible follow-up item (not created).

### Open

- Whether to create a task for the quadratic `SnvRawData::validate` (owner decision).
- Whether to try 1,000,000 index variants with fewer annotations per occurrence.

## 2026-11-18 — Confirmation and sizes

### Discussed

- With the validation fixed (setup 2.8 s at 100,000), 1,000,000 index variants with fewer annotations per occurrence would be possible (about 4.4 GiB at 10 annotations, extrapolated).

### Decided

- Owner: 100,000 index variants are enough for now. The completion criteria and the spec name only 10,000 and 100,000 instead of trying 1,000,000. Open points from 2026-11-18 (quadratic validation task, 1,000,000 index variants) are closed: the first became its own task and is fixed, the second is dropped.
- Owner confirmed `TASK-021` as completed.

### Open

- None.

## 2026-11-18 — TASK-024 rejected

### Discussed

- `TASK-024` (cheaper size estimate) was rejected by the owner; the byte budget of the SNV cache is removed instead (`NEW-snv-cache-no-byte-budget`).

### Decided

- The comparison runs only cover `TASK-022` and `TASK-023`.

### Open

- None.
