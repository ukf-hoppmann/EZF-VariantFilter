# NEW-ifilter-refactor — Restructure the filter engine around an IFilter trait

## State

- Goal/Status: Filter engine becomes a factory-built, complexity-ordered list of IFilter filters; spec current, plan not yet approved. (2026-11-17)
- Next step: Present the implementation plan and get the owner's approval. (2026-11-17)
- Open:
  - Whether the CNV hook (`applyCnv`) is a default method or a separate trait; deferred until CNV data exists (2026-11-17)
  - Concrete complexity values per filter (10/20/30/40/100 proposed) (2026-11-17)
- Decided:
  - Highly structured variant: every filter, MOI included, implements one `IFilter` trait (2026-11-17)
  - The trait works on the candidate set, not a single variant, because MOI needs the whole set (2026-11-17)
  - A factory builds the list from the validated `FilterSettings`; there is no add/remove API (2026-11-17)
  - Behavior and REST contract stay unchanged; validation stays where it is (2026-11-17)
- References: Spec NEW-ifilter-refactor_spec.md; STORY-002, TASK-009; docs/development/interfaces/filter-contract.md

State confirmed after entry 2026-11-17 — Choice of structure (fcbb64eb753c)

## 2026-11-17 — Choice of structure

### Discussed

- Current engine: fixed function pipeline (validate, simple + custom, MOI, trim) with prerequisite lookups built once; no common filter interface.
- Option A (keep the pipeline): simple to read, tested (45 tests plus the MOI matrix), but each new simple filter touches the DTO, `passes_simple_filters`, and the validation.
- Option B (IFilter list, planned originally by the owner as an observer-style diagram): isolated filters, isolated tests, ordering by cost, room for a later OR via a composite filter. Cost: factory, trait objects, a refactor of tests.
- MOI is a set-level filter (COMP_HET pairs per gene, parent evidence), so the trait takes the candidate set. Alternative considered: keep MOI as a separate stage after the filter chain (smaller change, less uniform).

### Decided

- Option B with MOI as a regular `IFilter` of highest complexity, because more filters are expected and the owner wants the strongly structured variant.

### Open

- CNV hook shape and the concrete complexity values.
