# NEW-filter-projection — Filters declare the annotations they read

## State

- Goal/Status: Implemented and verified; waiting for the owner's confirmation. A filter request prepares only the declared annotations for the index candidates and the declared parents; results are unchanged. (2026-11-17)
- Next step: Owner confirms; then `NEW-filter-setup-cache`. The measurement showed that building the result and the validation scan were the largest parts (corrected on 2026-11-17, see the last entry). (2026-11-17)
- Open:
  - Whether to add a task for the cost of trimming the result (2026-11-17)
- Decided:
  - Matching key uses borrowed strings, not the allele hashes (2026-11-17)
  - One borrowing interpretation of annotation values; the owning form is built on it (2026-11-17)
  - `IFilter` declares annotation names and parents; the projection covers only the index and the declared parents (2026-11-17)
  - `SnvRawData::annotations_by_occurrence` was removed, because nothing uses it any more (2026-11-17)
- References: Spec NEW-filter-projection_spec.md; NEW-ifilter-refactor; NEW-filter-setup-cache; src/Application/filter_engine/

State confirmed after entry 2026-11-17 — Correction of the breakdown (0f2a2acd887c)

## 2026-11-17 — Hash check and design

### Discussed

- The allele hashes: loaded from the database column `reference_allele_hash` / `alt_allele_hash` (hexadecimal text, decoded to 32 bytes); the load only checks that they are hexadecimal. Test fixtures set them to zero. Equality of hashes is therefore not a guarantee for equality of alleles. Borrowed strings need no copy and keep the contract rule (chromosome, position, reference, alternate).
- Cost today: per request every annotation of every occurrence of every patient is copied into maps. With the projection only the declared names of the index candidates and of the declared parents are touched, as references. The pass over `annotation_maps` remains until `NEW-filter-setup-cache`.
- The mapping from raw to typed value exists once in `interpret_annotation`; the borrowing form must agree with it.

### Decided

- As in the head. Completion criterion 3 reworded accordingly (hashes not used, reason recorded).

### Open

- None.

## 2026-11-17 — Implementation and measurement

### Discussed

- Sections 1-6 in order: borrowing `SnvKey` and one interpretation rule (commit 1757b9f); projection and parent index (1f7c0c7); declarations, candidates, wiring (542b44c); measurement and documentation.
- Verification: `cargo test` passes (249 tests, including the architecture rules); the 45 tests under `tests/filter/` are unchanged; the `moi_matrix` report is identical to the one before the change; new tests cover both interpretation forms, the key, the projection against `annotations_for_occurrence` as oracle, the parent index, the declarations, and the needs.
- Measurement (throwaway test, not in the repository; generated trio data, 29 annotations per occurrence, read depth + impact + DOM trio with de-novo, release build, 4 cores, best of 3 runs; peak extra memory is the process peak after a reset minus the resident size before, an approximation): 10,000 index variants: 1.33 s to 0.60 s, 364 MB to 110 MB; 50,000 index variants: 8.84 s to 4.23 s, 1668 MB to 418 MB. The number of kept variants is identical before and after (4,250 and 21,250).
- Breakdown after the change at 50,000 variants: preparation 1.55 s (one pass over all annotation maps), filter passes 0.08 s, trimming the result about 2.4 s. The block-wise filter pass is about 2 percent of the time. These are measurements on generated data on one machine, not production figures.
- The trimming (`trim_to_occurrences`) copies every record of every surviving variant, including all annotations; it is now the largest part and scales with the number of survivors.

### Decided

- Status set to `Awaiting confirmation`.

### Open

- Whether to add a task for the trimming cost.

## 2026-11-17 — Correction of the breakdown

### Discussed

- The breakdown after the change (preparation 1.55 s, filter passes 0.08 s, trimming about 2.4 s at 50,000 index variants) attributed the whole difference between `run_filter` and the engine parts to trimming. It also contained the scan for known columns in the validation (about 1.25 s); trimming was about 1 s. See the notes of `NEW-filter-result-ids`. The measured totals (1.33 s to 0.60 s and 8.84 s to 4.23 s) are unaffected.

### Decided

- Correction recorded; no change of the task.

### Open

- None.
