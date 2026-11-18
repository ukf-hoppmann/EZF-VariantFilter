# TASK-021 — Benchmark the filter engine with generated trio data

## State

- Goal/Status: Spec clarified with the owner; ready to implement. (2026-11-18)
- Next step: Implement generator and ignored benchmark test, then store the first result here. (2026-11-18)
- Open:
  - Whether 1,000,000 index variants fit into memory; decided after measuring the smaller sizes (2026-11-18)
- Decided:
  - Baseline is the current engine only; the later comparison is for `TASK-022`, `TASK-023`, `TASK-024` (2026-11-18)
  - Extra memory is measured with a counting `#[global_allocator]` inside the benchmark test only (2026-11-18)
  - Setup time = building the dataset (`SnvDataset::try_from_raw_data`); filter time = the `run_filter` call; the engine is not touched (2026-11-18)
  - Sizes grow stepwise: 10,000, then 100,000, then 1,000,000 only if the measured memory is manageable; 10,000,000 is not planned now (2026-11-18)
  - Data are generated at run time in memory with a fixed seed; no data in the repository (2026-11-18)
- References: Spec TASK-021_spec.md; TASK-022, TASK-023, TASK-024; STORY-002

State confirmed after entry 2026-11-18 — Clarification of the spec (626c9dc95fb7)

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
