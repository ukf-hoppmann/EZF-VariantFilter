# NEW-filter-projection – Spec: declared annotations, typed columns, cheap keys

## What and why

Each filter request currently materializes every annotation of every
occurrence of every patient, clones strings for matching keys, and looks up
annotations by name for each row and filter. With millions of variants that
setup dominates time and memory. After `NEW-ifilter-refactor`, each filter can
state what it reads, so only that is prepared.

## Design

- **Borrowed matching key.** `SnvKey<'a>` holds chromosome, position, and the two
  alleles as references into the dataset (`Domain/Moi.rs`); matching needs no
  copy. The stored allele hashes are not used: they come from a database
  column whose algorithm is not documented here, the load only requires them to
  be hexadecimal text, and the test fixtures set them to zero, so nothing
  guarantees that equal hashes mean equal alleles.
- **One interpretation rule.** `Domain/Annotation.rs` gets a borrowing form of
  the interpretation (`TypedValueRef<'a>`: zygosity, integer, boolean, text
  reference) and `interpret_annotation_ref`; `interpret_annotation` is built
  on it, so there is one mapping and both forms agree.
- **Filters declare what they read.** `IFilter` gets
  `required_annotations() -> Vec<&str>` (annotation names) and
  `required_patients() -> Vec<Uuid>` (parents whose variants it compares).
  Declarations: read depth `t_ref_count`, `t_alt_count`, `n_ref_count`,
  `n_alt_count`; panel and lookup genes `hugo_symbol`; impact
  `sequence_ontology`; a custom filter its column; the MOI filters `zygosity`,
  `hugo_symbol` and their parents.
- **Projection.** `AnnotationProjection<'a>` holds, for the relevant
  occurrences only, the values of the declared names: raw value as a
  reference, typed value (`TypedValueRef`), annotation id. Values of one name
  are ordered by annotation id as before (so "first value" keeps its meaning).
  The relevant occurrences are the first occurrence of every variant of the
  index patient and the first occurrence of every variant of the declared
  parents. It is built in one pass over `annotation_maps`.
- **Parent lookup.** For every declared parent a map from `SnvKey<'a>` to the
  parent's occurrence, built from that parent's variants only. The all-patient
  `patient_snv_index` and `annotations_by_occurrence()` are no longer built.
  An absent match is wild type; a match without zygosity is indeterminate (as
  before).
- **Candidate** reads typed values from its projected row (`genes()` returns
  references; `zygosity()`, `integer(name)`, consequence terms, raw values for
  custom filters). A missing row is an empty row.
- **Wiring.** `run_filter_with` creates the filters, takes their combined needs
  (`FilterMain::needs()`), builds `PreparedDataset::for_filters(dataset,
  index_uuid, &needs)`, and runs. Results do not change.

## Not changed

Evaluation rules, the order of filters, the block-wise pass, the settings, and
the REST contract. The setup still runs once per request; keeping it between
requests is `NEW-filter-setup-cache`. The pass over `annotation_maps` remains;
the cached index of that task removes it.

## Constraints

R-LAYER-1 (only `Domain` is imported), R-ERR-3. After 2026-11-24, R-CONC-5
needs the owner's clarification before `Application/filter_engine` changes.

## Not in scope

Caching across requests (`NEW-filter-setup-cache`), parallelism
(`NEW-filter-parallel`), the cache's memory shape.
