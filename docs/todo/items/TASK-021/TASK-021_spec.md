# TASK-021 – Spec: generated benchmark data

## What and why

There is no real data to measure the filter engine at the expected sizes
(about 10,000 up to several million index variants). A generator builds trio
data (index, father, mother) with a configurable number of index variants and
annotations per occurrence, so the engine can be compared before and after
`TASK-022`, `TASK-023`, and `TASK-024` (`TASK-025`, `TASK-027`, `TASK-028`, and
`TASK-029` are already done; older states are measured only where that costs no effort).
The numbers show relative change, not absolute production times.

## Design

- Generator in `tests/helpers/` that produces a valid `SnvDataset` (it passes
  `SnvRawData::validate`). Parameters: index variants, annotations per
  occurrence (default 40), share of variants shared with the parents. No real
  patient data (R-SEC-2).
- Benchmark as an ignored test under `tests/` (not run by `cargo test`
  without `--ignored`). Per size it runs one `run_filter` request with a
  typical setting (read depth, impact, DOM trio) and prints the annotations
  per occurrence, setup time, filter time, and extra memory.
- Setup time is the dataset build (`SnvDataset::try_from_raw_data`); filter
  time is the `run_filter` call. Extra memory comes from a counting
  `#[global_allocator]` used only in the benchmark test.
- Data are generated in memory at run time with a fixed seed; nothing is
  stored in the repository.
- Sizes grow stepwise: 10,000 and 100,000 index variants first. 1,000,000 is
  tried only after the measured memory of the smaller sizes looks manageable.
  10,000,000 is not planned.
- Registered as `[[test]]` in `Cargo.toml`, `#[ignore]`.
- `tests/README.md` explains how to run it.

## Constraints

Tests live under `tests/` only. The generator must not allocate beyond what a
single dataset needs, so a one-million run is possible on a normal machine.

## Not in scope

Changing the engine; real-data measurement.
