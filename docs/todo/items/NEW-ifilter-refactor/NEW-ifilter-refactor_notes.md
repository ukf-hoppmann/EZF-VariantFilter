# NEW-ifilter-refactor — Restructure the filter engine around an IFilter trait

## State

- Goal/Status: Implemented and verified; waiting for the owner's confirmation. The engine is a factory-built, complexity-ordered list of `IFilter` filters (per-variant bundle in blocks, COMP_HET as set stage), single-threaded and parallel-ready. (2026-11-17)
- Next step: Owner confirms; then `NEW-filter-config-file` and the further tasks. (2026-11-17)
- Open:
  - CNV hook (`applyCnv`): default method or separate trait; deferred (2026-11-17)
- Decided:
  - Every filter, MOI included, implements `IFilter`; two kinds `VariantFilter` and `SetFilter`; consecutive per-variant filters run bundled (2026-11-17)
  - Complexity values 10/20/30/40/100 (2026-11-17)
  - Block size is the environment setting `VARIANT_FILTER_FILTER_BLOCK_SIZE` (default 4096) in `FilterTuning`; `run_filter` keeps its signature, `run_filter_with` takes the tuning (2026-11-17)
  - Setup (`PreparedDataset`) is unchanged in cost; projection, caching, and threads are the follow-up tasks (2026-11-17)
  - Split into `NEW-filter-benchmark`, `NEW-filter-projection`, `NEW-filter-setup-cache`, `NEW-filter-parallel`, `NEW-filter-config-file` (2026-11-17)
- References: Spec NEW-ifilter-refactor_spec.md; STORY-002, TASK-009, TASK-016; docs/development/interfaces/filter-contract.md; NEW-filter-benchmark, NEW-filter-projection, NEW-filter-setup-cache, NEW-filter-parallel, NEW-filter-config-file

State confirmed after entry 2026-11-17 — Implementation (4fcf6f7d9053)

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


## 2026-11-17 — Split and parallel readiness

### Discussed

- Owner: split into several tasks; no real data for measuring; wants the work done as discussed, prepared for several processors but single-threaded for now.
- Effort of preparing for parallelism: small. The per-variant filters already decide each candidate alone. The preparation is discipline, not a new mechanism: thread-safe traits, no shared mutable state, a chunked pass whose result does not depend on the chunk size. A single thread simply runs the chunks one after another. The actual parallel run (threads, merging) is a separate task.
- Split: benchmark with generated data (A), this refactor (B), projection of declared annotations and cheap keys (C, depends on B), setup built once per dataset on the first filter request (D, depends on C), parallel run (E, later, depends on B).

### Decided

- The split above; the setup is built on the first filter request; this task keeps the parallel-ready design but no threads.
- Performance details moved from this spec to the specs of the new tasks.

### Open

- Chunk size value; CNV hook.

## 2026-11-17 — Block size and configuration

### Discussed

- Block size explained to the owner: a block is a portion of candidates handled by one thread in one go; threads and blocks are independent (1,000,000 candidates, block size 4096, about 245 blocks shared by the threads). Too small costs more in handover than the work; too large leaves threads waiting and delays a cancellation. Start value 4096, tunable later with the benchmark.
- Existing configuration: no config file; settings are environment variables read at plugin-instance creation (`CachePolicy::from_env`, `docs/techdocs/configuration.md`).

### Decided

- Block size and thread count become environment settings in a `FilterTuning` structure next to the cache policy: `VARIANT_FILTER_FILTER_BLOCK_SIZE` (default 4096) with this task, `VARIANT_FILTER_FILTER_THREADS` (default 1) with `NEW-filter-parallel`. Invalid or `0` values fall back to the default.
- `run_filter` keeps its signature (defaults); `run_filter_with` takes the tuning.

### Open

- None new; CNV hook remains.

## 2026-11-17 — Settings in a file

### Discussed

- Owner wants to see the settings in a file instead of exporting variables. Options: A load an environment file in the service (no code change, operations side), B a plugin file, C a plugin file with environment variables as overrides and a log of the effective values.
- The plugin only receives the database capability from the host; whether it can learn its own directory is unverified (the DB plugin docs mention it for their `config.json`). R-EXT-2/3 forbid rebuilding host functions.

### Decided

- Variant C as its own task `NEW-filter-config-file`, which first verifies the plugin-directory question. This task stays with environment variables.

### Open

- None new; CNV hook remains.

## 2026-11-17 — Implementation

### Discussed

- Plan sections 1-9 were implemented in order: traits, context, and candidate (`filter.rs`, `prepared.rs`); `FilterTuning`; runner (`runner.rs`); the four simple filters, the custom column filter, and the MOI filters; the factory; switch of `run_filter`; docs.
- Verification: `cargo test` passes (209 tests); the 45 tests under `tests/filter/` were not changed; the MOI matrix check produces a report identical to the one from before the change; new tests under `tests/implementation/unit/filter_engine/` cover the runner (order, short-circuit, bundle equals sequential, block-size independence, set stage), the factory, the tuning, each filter, and `run_filter_with`.
- `Api::handle` got one more parameter (the tuning) so the plugin instance can pass the settings it read at creation; the endpoint behavior is unchanged.
- Documentation: filter contract (new "Engine structure"), techdocs architecture and configuration. There is no catalog file for building blocks in this project, so no catalog row was added.
- Not run: real-data or large-size measurements (no data, see `NEW-filter-benchmark`).

### Decided

- Status set to `Awaiting confirmation`; the owner confirms.

### Open

- CNV hook shape.
