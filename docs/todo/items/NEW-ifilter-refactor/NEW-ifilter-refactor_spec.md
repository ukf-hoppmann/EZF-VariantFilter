# NEW-ifilter-refactor – Spec: IFilter-based filter engine

## What and why

`Application/filter_engine` applies the filters as a fixed function pipeline
(`validate → simple::reduce_index_variants (simple + custom) →
complex::evaluate_complex_filter → trim`). A new simple filter touches the DTO,
`passes_simple_filters`, and the validation. More filters are expected
(PublicMaf, gnomAD, CNV), so the engine becomes a list of independent filters
behind one trait. Behavior and the REST contract stay unchanged.

## Target design

- `FilterContext` (read-only, built once per run): index patient id,
  `annotations_by_occurrence`, `patient_snv_index`, and what a filter needs for
  lookups. No filter rescans the cache.
- Trait `IFilter`:
  - `apply(&self, ctx: &FilterContext, set: Vec<ReducedVariant>) -> Vec<ReducedVariant>`
  - `complexity(&self) -> u32` (low = cheap, runs first).
- The unit is the candidate set, not the single variant, because MOI (COMP_HET
  pairs per gene, parent evidence) needs the whole set. Per-variant filters
  implement `apply` with `retain`.
- Filter types: `ReadDepthFilter`, `PanelGeneFilter`, `LookupGeneFilter`,
  `ImpactFilter`, `CustomColumnFilter` (one instance per `CustomFilter`),
  `MoiFilter`. MOI has the highest complexity and therefore always runs last.
- `FilterFactory::from_settings(&FilterSettings) -> Vec<Box<dyn IFilter>>`
  creates only active filters. It runs after validation and replaces
  add/remove of filters; the payload stays the single source of truth.
- `FilterMain` sorts the list by `complexity()` (stable) and folds the start
  set through it. The surviving occurrence ids go to `trim` unchanged.
- Shared value comparisons stay in `comparators.rs`; MOI/derived rules stay in
  `Domain::Moi` and `Domain::Derived`.

## Unchanged

- `run_filter` stays the single entry point with the same signature and
  `FilterResult`; `Api` does not change.
- Validation stays in `Application/filter_settings.rs` and in the up-front
  checks of `run_filter` (gnomAD, CNV, known patients).
- AND combination. A later OR extension (`AnyOf(Vec<Box<dyn IFilter>>)`) must
  fit the trait but is not part of this task.
- `Domain` (DTOs, MOI, derived values) does not change.

## Constraints

- Architecture: everything lives in `Application` and imports only `Domain`
  (R-LAYER-1). No `unwrap`/`panic!`/`todo!` outside tests (R-ERR-3). No lock is
  held during the computation (R-CONC-1). No new error enum entries expected
  (R-ERR-4); a new one needs a reason in the plan.
- R-CONC-5: after 2026-11-24, changes to `Application/filter_engine` need the
  owner's clarification recorded in `TASK-014` or `TASK-016`; implement before
  that date or get the clarification first.
- Tests live under `tests/` only (skill testing). The refactor itself adds no
  behavior, so existing tests stay unchanged and must pass before and after.

## Affected files

- `src/Application/filter_engine/` (`mod.rs`, `simple.rs`, `custom.rs`,
  `complex.rs`, `trim.rs`, `comparators.rs`; new files for the trait, the
  context, and the factory).
- `tests/filter/` (new isolated tests for filters, factory, ordering).
- `docs/development/interfaces/filter-contract.md`, `docs/techdocs/`,
  `docs/development/interfaces.md` (catalog line for the trait).

## Not in scope

CNV evaluation (`applyCnv`), new filters, OR combination, changes to the
`FilterSettings` wire format.
