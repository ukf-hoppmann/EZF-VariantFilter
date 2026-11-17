# NEW-ifilter-refactor — Restructure the filter engine around an IFilter trait

## State

- Goal/Status: Filter engine becomes a factory-built, complexity-ordered list of filters; per-variant filters run bundled in one pass, COMP_HET as its own stage; spec current, plan to be redone for the bundled design, implementation later. (2026-11-17)
- Next step: Owner confirms the complexity values and the bundling design; then present the implementation plan. (2026-11-17)
- Open:
  - Whether the owner accepts the initial complexity values 10/20/30/40/100 (2026-11-17)
  - CNV hook (`applyCnv`): default method or separate trait; deferred until CNV data exists (2026-11-17)
- Decided:
  - Highly structured variant: every filter, MOI included, implements `IFilter` (2026-11-17)
  - Two kinds: `VariantFilter` (one candidate at a time) and `SetFilter` (whole set, only COMP_HET) (2026-11-17)
  - Consecutive per-variant filters run in one pass with short-circuit; result equals sequential AND (2026-11-17)
  - A factory builds the list from the validated `FilterSettings`; no add/remove API (2026-11-17)
  - Behavior, REST contract, and validation stay unchanged (2026-11-17)
  - Planning and spec only for now; implementation follows later (2026-11-17)
- References: Spec NEW-ifilter-refactor_spec.md; STORY-002, TASK-009; docs/development/interfaces/filter-contract.md

State confirmed after entry 2026-11-17 — Bundling per-variant filters (11ae368dc4e1)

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

## 2026-11-17 — Bundling per-variant filters

### Discussed

- Owner's question: does iterating several times matter, since later filters work on a reduced set? Answer: little. Only the first pass sees all index variants; the rest see fewer. The real cost is the per-variant lookups, which short-circuiting already limits.
- Which filters decide a variant on its own? Simple filters, custom filters, and MOI for DOM and REC (code: `evaluate_single_variant_mode` decides each candidate from its own and its parents' zygosity). Only COMP_HET needs the whole set (pairs per gene). The owner's assumption is correct.
- Design: split the trait into per-variant and whole-set filters; consecutive per-variant filters form one bundle (one pass, complexity order, stop at the first reject); whole-set filters are their own stage.
- Benefit is modest (fewer intermediate sets and passes); the split also makes the difference between row and set filters explicit in the types.
- Complexity values explained to the owner: they are only a sort key; cheap filters (gene sets, read depth) first, then impact, custom parsing, MOI with parent lookups last. Order inside a bundle decides which check short-circuits first. The MOI-last rule is not about speed: the contract requires simple and custom filters before MOI, and COMP_HET pairs depend on the reduced set.
- Environment: the cloud container is current (equal to `main` plus the backlog commit); the harness setting `worktree.baseRef` only says that worktrees would branch from the default branch, not from the current branch.

### Decided

- Bundling design as above, with `MoiVariantFilter` (DOM/REC) and `CompHetFilter` (set filter). Candidates are light views with derived values computed on demand.
- Spec rewritten; completion criterion 3 and the goal of the item extended accordingly.

### Open

- Owner to confirm the complexity values 10/20/30/40/100.
- CNV hook shape.
