# NEW-ifilter-refactor — Restructure the filter engine around an IFilter trait

## State

- Goal/Status: Filter engine becomes a factory-built, complexity-ordered list of filters (per-variant bundle, COMP_HET as set stage), designed for up to several million variants; spec current; implementation later. (2026-11-17)
- Next step: Owner decides how to split the work (baseline benchmark, IFilter refactor, annotation projection and cached setup, parallelism); then present the plan. (2026-11-17)
- Open:
  - Split into several tasks under STORY-002 or keep one task (2026-11-17)
  - Setup data built at publication or on first filter request (2026-11-17)
  - Parallelism tool, later (2026-11-17)
  - CNV hook (`applyCnv`), deferred (2026-11-17)
- Decided:
  - Highly structured variant: every filter, MOI included, implements `IFilter` (2026-11-17)
  - Two kinds: `VariantFilter` (one candidate) and `SetFilter` (whole set, only COMP_HET); per-variant filters run bundled in one pass (2026-11-17)
  - Complexity values 10/20/30/40/100 (confirmed by the owner, 2026-11-17)
  - Optimization targets the per-request setup first, not the number of passes; baseline benchmark comes first (2026-11-17)
  - Factory builds the list from the validated `FilterSettings`; behavior, REST contract, and validation unchanged (2026-11-17)
  - Planning and spec only for now (2026-11-17)
- References: Spec NEW-ifilter-refactor_spec.md; STORY-002, TASK-009, TASK-016; docs/development/interfaces/filter-contract.md

State confirmed after entry 2026-11-17 — Scale and where the time goes (23fd9bc2353d)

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

## 2026-11-17 — Scale and where the time goes

### Discussed

- Owner: expected 10,000 variants, possibly several million; optimization is wanted. Complexity values 10/20/30/40/100 confirmed.
- Reading the code (no measurement yet): the per-request setup dominates. `annotations_by_occurrence()` builds a map of annotation maps for every occurrence of every patient; `build_patient_snv_index` and `simple_variant_by_variant_id` span all patients; `SnvKey` and genes are cloned. The passes over the index variants are cheap in comparison.
- Rough estimate (assumptions: about 40 annotations per occurrence, trio, 3-4 allocations and 150-250 bytes per annotation value): 10,000 variants are negligible either way; 1,000,000 variants give tens of seconds and tens of GB for the setup against a second or two for all passes; 10,000,000 variants are out of reach for this setup. Bundling saves about one pass-equivalent, so it matters little; projection and caching matter a lot.
- Levers ranked: build setup once per dataset; materialize only the annotations the active filters declare; typed columns instead of string-keyed maps; allocation-free key (allele hashes); chunked, parallel-ready bundle; chunk boundaries as cancellation points.
- The cache's own memory shape at several million variants is a separate concern.

### Decided

- Optimization goals recorded in the spec ("Performance goals"); baseline benchmark first.

### Open

- Whether to split into several tasks; when the setup is built; parallelism tool.
