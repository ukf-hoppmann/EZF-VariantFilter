# NEW-ifilter-refactor – Spec: IFilter-based filter engine

## What and why

`Application/filter_engine` applies the filters as a fixed function pipeline
(`validate → simple::reduce_index_variants (simple + custom) →
complex::evaluate_complex_filter → trim`). A new simple filter touches the DTO,
`passes_simple_filters`, and the validation. More filters are expected
(PublicMaf, gnomAD, CNV), so the engine becomes a list of independent filters
behind one trait. Behavior and the REST contract stay unchanged.

## Target design

### Candidate and context

- `Candidate`: a light view of one index variant (occurrence id, variant id,
  reference to its annotations). Derived values (genes, zygosity, `SnvKey`) are
  computed on demand by methods, not stored up front, so a variant rejected by
  a cheap filter costs nothing more.
- `FilterContext` (read-only, built once per run): index patient id,
  `annotations_by_occurrence`, `patient_snv_index`, MOI options. No filter
  rescans the cache.

### Two kinds of filter

- `VariantFilter`: decides one candidate alone, `keep(&self, ctx, &Candidate)
  -> bool`. Panel genes, lookup genes, read depth, impact, each custom column
  filter, and MOI for DOM and REC (DOM/REC decide each candidate from its own
  and its parents' zygosity).
- `SetFilter`: needs the whole candidate set, `apply(&self, ctx,
  Vec<Candidate>) -> Vec<Candidate>`. Only COMP_HET today (pairs of
  heterozygous candidates per gene).
- `IFilter` is what every filter type implements: `complexity(&self) -> u32`
  (low = cheap, runs first) and `evaluation(&self) -> Evaluation`, where
  `Evaluation` is `PerVariant(&dyn VariantFilter)` or `WholeSet(&dyn
  SetFilter)`.

### Filter types

`ReadDepthFilter`, `PanelGeneFilter`, `LookupGeneFilter`, `ImpactFilter`,
`CustomColumnFilter` (one instance per `CustomFilter`), `MoiVariantFilter`
(DOM/REC), `CompHetFilter` (`SetFilter`). Initial complexity values: read depth
10, panel/lookup genes 20, impact 30, custom column 40, MOI 100. Only their
order matters; gaps leave room for new filters.

### Factory

`FilterFactory::from_settings(&FilterSettings) -> Vec<Box<dyn IFilter>>`
creates only active filters, after validation. The payload stays the single
source of truth; there is no add/remove API. The factory chooses
`MoiVariantFilter` or `CompHetFilter` from `mode_of_inheritance`.

### Execution and bundling

`FilterMain` sorts the list by `complexity()` (stable) and splits it into
stages:

- Every maximal run of consecutive `PerVariant` filters is one bundle: one pass
  over the candidates; each candidate runs through the bundle in complexity
  order and stops at the first filter that rejects it (short-circuit).
- Every `WholeSet` filter is its own stage and receives the output of the
  previous stage.
- The first bundle reads the index candidates straight from `variant_map`; the
  complete candidate set is not built first.
- The surviving occurrence ids go to `trim` unchanged.

The result equals applying every filter one after the other (all filters are
combined with AND). Bundling only saves intermediate sets and repeated passes.
It is not expected to change the run time noticeably, because later passes work
on an already reduced set; no benchmark is required, but a clear slowdown on
the test fixtures counts as a defect.

### Order invariant

The contract's evaluation order stays: all simple and custom filters run
before the complex (MOI) filter, and a `SetFilter` sees the set after every
`PerVariant` filter of lower complexity. A test checks that the factory's
complexity values keep MOI after all other filters.

### Unchanged

- `run_filter` stays the single entry point with the same signature and
  `FilterResult`; `Api` does not change.
- Validation stays in `Application/filter_settings.rs` and in the up-front
  checks of `run_filter` (gnomAD, CNV, known patients).
- AND combination. A later OR extension (an `AnyOf` filter that holds several
  filters) must fit the traits but is not part of this task.
- `Domain` (DTOs, MOI, derived values) does not change.

## Performance and parallelism

The expected scale is about 10,000 index variants up to several million. The
main saving comes from other tasks that build on this one:
`NEW-filter-projection` (prepare only what the filters declare),
`NEW-filter-setup-cache` (prepare once per dataset), `NEW-filter-parallel`
(several threads), and `NEW-filter-benchmark` (generated data to compare).
This task makes them possible and does not change the setup yet:

- `VariantFilter`, `SetFilter`, and `IFilter` are `Send + Sync`; filters hold
  no interior mutability and no shared mutable state.
- The per-variant pass processes the candidates in chunks of a fixed size, one
  chunk after the other on one thread. The result is independent of the chunk
  size; a test runs several sizes.
- Chunks give later places to check the host's cancellation token (R-CONC-5,
  `TASK-016`).

## Configuration

The project has no configuration file. Plugin settings are environment
variables of the backend process, read when a plugin instance is created
(`CachePolicy::from_env`, documented in `docs/techdocs/configuration.md`). The
filter settings follow the same pattern:

- `FilterTuning` (in `Application`, next to the cache policy) holds the
  settings and has a `from_env` constructor with defaults. A missing, empty,
  non-numeric, or `0` value is ignored and the default applies.
- `VARIANT_FILTER_FILTER_BLOCK_SIZE`: candidates per block, default 4096.
- `run_filter` keeps its signature and uses the defaults; a new
  `run_filter_with` takes the `FilterTuning`. The plugin instance reads the
  settings once at creation and `Api` passes them on; no process-wide state
  (R-CONC-3).
- The thread count setting `VARIANT_FILTER_FILTER_THREADS` is added by
  `NEW-filter-parallel`; it has no effect before.
- A configuration file with the environment variables as overrides follows in
  `NEW-filter-config-file`; until then the environment is the only source.

## Constraints

- Architecture: everything lives in `Application` and imports only `Domain`
  (R-LAYER-1). No `unwrap`/`panic!`/`todo!` outside tests (R-ERR-3). No lock is
  held during the computation (R-CONC-1). No new error enum entries expected
  (R-ERR-4); a new one needs a reason in the plan.
- R-CONC-5: after 2026-11-24, changes to `Application/filter_engine` need the
  owner's clarification recorded in `TASK-014` or `TASK-016`; implement before
  that date or get the clarification first.
- Tests live under `tests/` only (skill testing). The refactor adds no behavior,
  so the existing tests stay unchanged and must pass before and after.

## Affected files

- `src/Application/filter_engine/` (`mod.rs`, `simple.rs`, `custom.rs`,
  `complex.rs`, `trim.rs`, `comparators.rs`; new files for the traits, the
  candidate and context, the factory, and the stage runner).
- `tests/filter/` (new isolated tests for filters, factory, ordering, bundling).
- `docs/development/interfaces/filter-contract.md`, `docs/techdocs/`,
  `docs/development/interfaces.md` (catalog line for the traits).

## Not in scope

CNV evaluation (`applyCnv`), new filters, OR combination, changes to the
`FilterSettings` wire format.
