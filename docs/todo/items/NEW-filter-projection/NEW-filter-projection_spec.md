# NEW-filter-projection – Spec: declared annotations, typed columns, cheap keys

## What and why

Each filter request currently materializes every annotation of every
occurrence of every patient, clones strings for matching keys, and looks up
annotations by name for each row and filter. With millions of variants that
setup dominates time and memory. After `NEW-ifilter-refactor`, each filter can
state what it reads, so only that is prepared.

## Design

- `IFilter` gets `required_annotations()`; the factory's filter list yields
  the union of names for the run.
- The context builds typed per-candidate columns for exactly those names, only
  for the index candidates. Filters read typed values by candidate position;
  no per-row string-keyed lookup and no string clone.
- Parents are reached by lookup only for candidates that arrive at MOI; the
  all-patient `patient_snv_index` is not built up front.
- Matching key: chromosome, position, and the stored allele hashes
  (`reference_allele_hash`, `alt_allele_hash` of `SimpleVariantRecord`), after
  verifying that they are always set and equal exactly when the alleles are;
  otherwise borrowed strings. Genes are borrowed.
- Results do not change.

## Constraints

R-LAYER-1 (only `Domain` is imported), R-ERR-3. After 2026-11-24, R-CONC-5
needs the owner's clarification before `Application/filter_engine` changes.

## Not in scope

Caching across requests (`NEW-filter-setup-cache`), parallelism
(`NEW-filter-parallel`), the cache's memory shape.
