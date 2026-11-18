# NEW-validate-linear — Validate the raw data in linear time

## State

- Goal/Status: Implemented; awaiting the owner's confirmation. (2026-11-18)
- Next step: Owner confirms. (2026-11-18)
- Open:
  - None (2026-11-18)
- Decided:
  - Simple variants are counted per variant once, the check per occurrence is a lookup; errors unchanged (2026-11-18)
  - New test file `tests/implementation/unit/raw_data_validation.rs` pins zero, one, two simple variants and a variant without occurrences; it passed before and after the change (2026-11-18)
- References: TASK-021 (benchmark); `src/Domain/RawData.rs`

State confirmed after entry 2026-11-18 — Implementation and measurement (0000000000)

State confirmed after entry 2026-11-18 — Implementation and measurement (53cccf54c841)

## 2026-11-18 — Implementation and measurement

### Discussed

- Cause found by the benchmark of `TASK-021`: `SnvRawData::validate` scanned all `simple_variants` for every occurrence.
- Measured with the benchmark (release, 40 annotations per occurrence), setup = `SnvDataset::try_from_raw_data`:

  | Index variants | Setup before | Setup after |
  |---|---|---|
  | 10,000 | 0.39 s | 0.21 s |
  | 100,000 | 92.3 s | 2.8 s |

  Filter time and memory are unchanged (0.54 s / 8.2 s, 28 MiB / 276 MiB).
- The docs do not describe this check, so no docs change.

### Decided

- Done by the completion criteria 1 to 4.

### Open

- None.
