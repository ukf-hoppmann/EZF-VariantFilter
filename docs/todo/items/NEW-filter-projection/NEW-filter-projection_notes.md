# NEW-filter-projection — Filters declare the annotations they read

## State

- Goal/Status: Design fixed after checking the allele hashes; implementation plan to be approved. (2026-11-17)
- Next step: Owner approves the implementation plan. (2026-11-17)
- Open:
  - None (2026-11-17)
- Decided:
  - Matching key uses borrowed strings, not the allele hashes (2026-11-17)
  - One borrowing interpretation of annotation values; the owning form is built on it (2026-11-17)
  - `IFilter` declares annotation names and parents; the projection covers only the index and the declared parents (2026-11-17)
- References: Spec NEW-filter-projection_spec.md; NEW-ifilter-refactor; NEW-filter-setup-cache; src/Application/filter_engine/

State confirmed after entry 2026-11-17 — Hash check and design (ece701acfad2)

## 2026-11-17 — Hash check and design

### Discussed

- The allele hashes: loaded from the database column `reference_allele_hash` / `alt_allele_hash` (hexadecimal text, decoded to 32 bytes); the load only checks that they are hexadecimal. Test fixtures set them to zero. Equality of hashes is therefore not a guarantee for equality of alleles. Borrowed strings need no copy and keep the contract rule (chromosome, position, reference, alternate).
- Cost today: per request every annotation of every occurrence of every patient is copied into maps. With the projection only the declared names of the index candidates and of the declared parents are touched, as references. The pass over `annotation_maps` remains until `NEW-filter-setup-cache`.
- The mapping from raw to typed value exists once in `interpret_annotation`; the borrowing form must agree with it.

### Decided

- As in the head. Completion criterion 3 reworded accordingly (hashes not used, reason recorded).

### Open

- None.
