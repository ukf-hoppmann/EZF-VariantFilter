# NEW-filter-benchmark – Spec: generated benchmark data

## What and why

There is no real data to measure the filter engine at the expected sizes
(about 10,000 up to several million index variants). A generator builds trio
data (index, father, mother) with a configurable number of index variants and
annotations per occurrence, so the engine can be compared before and after
`NEW-ifilter-refactor`, `NEW-filter-projection`, and `NEW-filter-setup-cache`.
The numbers show relative change, not absolute production times.

## Design

- Generator in `tests/helpers/` that produces a valid `SnvDataset` (it passes
  `SnvRawData::validate`). Parameters: index variants, annotations per
  occurrence (default 40), share of variants shared with the parents. No real
  patient data (R-SEC-2).
- Benchmark as an ignored test under `tests/` (not run by `cargo test`
  without `--ignored`). Per size it runs one `run_filter` request with a
  typical setting (read depth, impact, DOM trio) and prints setup time,
  filter time, and extra memory.
- Sizes: 10,000 and 1,000,000 index variants; 10,000,000 only if the memory
  allows it.
- `tests/README.md` explains how to run it.

## Constraints

Tests live under `tests/` only. The generator must not allocate beyond what a
single dataset needs, so a one-million run is possible on a normal machine.

## Not in scope

Changing the engine; real-data measurement.
