# Interface: Variant filter contract

<!-- Current state only. -->

## Purpose

The typed filter request `FilterSettings` and the rules by which the plugin
evaluates it against the cached SNVs of a session. Owner: `Domain`
(`src/Domain/SnvFilter.rs` for the request types, `src/Domain/Moi.rs` for the
inheritance rules, `src/Domain/Derived.rs` for derived values) and
`Application` (`src/Application/filter_settings.rs` validates the request,
`src/Application/filter_engine/` evaluates it). Endpoint: `POST /filterSnvData`
([technical interface docs](../../techdocs/interfaces.md)). Failures are
reported through [error handling](error-handling.md).

### Scope

The first filtered-data release evaluates cached SNVs only. It does not load
or filter CNVs, fusions, or phase information. The application-layer
`filter_engine::run_filter` applies one typed `FilterSettings` request without
mutating the session-scoped SNV cache.

The first release returns a complete subset of the unfiltered variant
representation. A filter only keeps or removes variants; a successful
compound-heterozygous match keeps both variants in its pair. The result of a filter run is
the ordered list of the surviving occurrence ids (`filter_engine::FilterResult`); the response
is kept in the session; the response of `POST /filterSnvData` reports only the outcome
(`FilterOutcome`: `source`, `kept_variant_count`, `generation`) and carries no data records.
The records are read through `GET /getSnvTable`. Pagination for the UI table does not evaluate the filter again: it reads the
filtered-result cache, which holds only these ids, applies the table's own filter and sort, and
serves slices of the resulting ids ([table view](table-view.md), `GET /getSnvTable`). No "last
filter" result is added to the immutable raw-data cache.

## Use

### Filter settings

The UI submits one typed `FilterSettings` object. It has one canonical index
patient ID. Simple filters apply only to index variants. Complex-filter parent
IDs are optional: no parent selects index-only, one parent selects Duo, and
both parents select Trio.

```text
FilterSettings {
  index_uuid
  simple_filter_parameter
  complex_filter_parameter
  custom_filters[]
}
```

`simple_filter_parameter` contains explicit UI settings such as panel genes,
lookup genes, read depth, public frequency, impact, and future CNV settings.
Explicit gene filters own a list of gene values and are not `CustomFilter`
instances. They initially compare `hugo_symbol`, but the field name remains
configurable so a later contract can compare `hgnc_id` instead. Two gene lists
match when their intersection is non-empty. The exact production storage form
of the gene annotation must be verified before release.

`CustomFilter` is a generic column comparison. It must contain a column, data
type, comparison operator, and the typed value or values required by that
operator. The first operator set is `equals`, `in`, `greater_than`,
`greater_or_equal`, `less_than`, `less_or_equal`, and `between`. The UI may
only select a column from the annotation names present in the loaded cache; the
backend still validates that the selected column exists. String comparisons are
case-insensitive in the first release. Missing values do not satisfy a normal
comparison; a later explicit `is_missing` operator may add that capability.

The POST schema is fixed as follows. Field names use `snake_case`, matching the
existing Rust/Serde API contracts. `max_frequency` is a fractional frequency
in the inclusive range `0.0..=1.0`; the request is rejected if it is outside
that range. `stringent` is a complex-filter option, not a Simple filter.

```text
FilterSettings {
  index_uuid: Uuid,
  simple_filter_parameter: {
    is_cnv_change_filter: bool, min_cnv_gain?: int, min_cnv_loss?: int,
    is_panel_filter: bool, panel_gene_set: [string],
    is_lookup_filter: bool, lookup_gene_set: [string],
    is_read_depth_filter: bool, min_read_depth?: int,
    is_gnomad_filter: bool, max_frequency?: float,
    is_impact_filter: bool, impact_set: [HIGH | MED | LOW | MODIFIER]
  },
  complex_filter_parameter: {
    paternal_uuid?: Uuid, maternal_uuid?: Uuid,
    mode_of_inheritance: DOM | REC | COMP_HET,
    check_for_denovo: bool,
    paternal_disease_known: bool, maternal_disease_known: bool,
    stringent: bool,
    include_cnvs: bool
  },
  custom_filters: [CustomFilter]
}

CustomFilter {
  filter_column: string, data_type: Integer | Float | String | Boolean,
  operator: equals | in | greater_than | greater_or_equal |
            less_than | less_or_equal | between,
  values: [typed value]
}
```

`equals` requires exactly one value, `in` one or more values, every ordered
numeric operator exactly one numeric value, and `between` exactly two numeric
values with inclusive bounds (`lower <= value <= upper`). Boolean filters only
allow `equals` or `in`. Every value must have the declared `data_type`.
`paternal_uuid` and `maternal_uuid` must name loaded patients; an unavailable
parent is a bad request. Selecting the index as a parent, or the same patient
twice as parents, is tolerated without a backend crash but remains a
semantically invalid UI selection.

## Behavior

### Cache layers

The current implementation has a session-scoped SNV cache and a separate,
short-lived filtered-result cache:

1. `SnvCache` stores the original, database-aligned `raw_data` together with
   the derived `variant_map`. `raw_data` is authoritative; `variant_map`
   contains stable occurrence IDs for patient/variant lookups and is rebuilt
   from the same dataset before atomic publication. Filtering must not mutate
   either part.
2. `FilteredResultCache` stores one successful filtered result for the active
   session as its identity only (R-CACHE-1): the ordered occurrence ids, their
   count, the raw-load generation, a canonical `FilterSettings` fingerprint, and
   the owner. It holds no records. A reader asks with the generation of the
   current dataset (`current_for_generation`); a result of another generation
   counts as not found (R-CACHE-3). The table page endpoint reads it and never changes it.
3. `TableViewCache` stores one view per session, the latest: the ids of the rows (variants) of
   the table's source after the table's own filter and sort, in table order, again as identity
   only (R-CACHE-5). It is valid for one generation, one source (`loaded`, or one filtered
   result), and one table query; a request with another table query or source replaces it. A page is a slice of it; the records are looked up in the
   `SnvCache` dataset, without reevaluating the filters.

`SnvCache` is atomically replaced by a successful new load and cleared when the
session ends. The table view is derived from the filtered result and can be dropped and rebuilt
at any time. A successful filter evaluation atomically replaces the prior
`FilteredResultCache` entry. A failed evaluation publishes no new result, so
an older filtered-result entry remains until a later successful evaluation or
explicit cleanup. `on_session_closed` clears all caches of the session and
`on_unload` clears all caches completely.

The filter run builds its response first and publishes last: a failed run (including a failure
while the response is built) changes nothing. A successful run writes the filtered result and the
applied filter of the session's `state` sub-cache (`AppliedFilter`: the `FilterSettings`, the count
of kept variants, the time it was applied) together under one lock with
`FilteredResultCacheStore::publish_with_applied`. Owner, generation, and budget checks run before
the write, so an error changes neither; a write for another generation or without a session is
dropped. `StateCacheStore::clear_applied_filter` resets the applied filter to none (the reset
that makes the table source `loaded` again; `POST /filterSnvData` with the body `null` does it); a new load does the same.

### Derived simple-filter values

Panel and lookup filters compare against `hugo_symbol`; users work with gene
names rather than HGNC identifiers. The current loader must verify how a real
multi-gene annotation is represented before production use.

Until a dedicated depth column is supplied, read depth is derived during filter
evaluation: tumor depth is `t_ref_count + t_alt_count`, normal depth is
`n_ref_count + n_alt_count`. When both depths are known, the smaller depth is
compared with `min_read_depth`. When only one is known, that known depth is
used. When neither can be derived, the variant is retained: missing evidence
must never exclude a variant. The resolver is isolated in `Domain/Derived.rs`
so a later native depth annotation can replace it without changing filter
orchestration.

Until a source supplies `impact_severity`, the filter engine derives it from
`sequence_ontology` during evaluation. If a variant has several consequences,
the highest known severity wins. The mapping is deliberately isolated
in an impact-severity resolver (`resolve_impact_severity`) so a supplied column
can replace it without changing filter evaluation.

The term-to-severity mapping is `sequence_ontology_severity` in `src/Domain/Derived.rs`; it is the single source of the mapping. Unknown terms are ignored.

An active gnomAD filter cannot be evaluated until a supported frequency column
is loaded and therefore returns a user-readable bad-request response. CNV
filter settings are reserved in the contract, but have no evaluation path
until CNV data exists.

### Evaluation order

All active filters are combined with AND in the first release; the contract
must permit a later OR extension. Simple filters reduce index variants first. The result feeds the complex
filter, while parent variants remain available as inheritance evidence and do
not have to pass the simple filters themselves. Implementations should reuse
derived lookup structures and avoid rescanning the complete cache for each
enabled filter.

### Engine structure

`Application/filter_engine` builds the filters from the validated request and runs them as a
list. `run_filter(dataset, lookups, settings)` is the single entry point (default tuning);
`run_filter_with(dataset, lookups, settings, &FilterTuning)` takes the tuning. `lookups` is the
`SnvLookups` of the dataset (see below); a request reads it and never builds it.

- `SnvLookups` (`Domain/Lookups.rs`) holds the lookup data that depends on the dataset alone. It is
  built once when the dataset is loaded (`Application/load.rs`, before `SnvCacheStore::publish`,
  without a lock), kept next to the dataset in `SnvCacheEntry.lookups`, and dropped with the entry
  (R-CACHE-4). It holds ids and small numbers and borrows
  nothing: `variant_id` to simple variant, the SNV identity class of a variant (`SnvClass`: same
  chromosome, position, reference, and alternate allele), per patient the variants it carries with
  the first occurrence and the first occurrence per class, per occurrence the annotation ids, and
  the distinct annotation names. The names serve the validation of custom filter columns, so a
  request without or with custom filters does not scan the annotations.

- Every filter implements `IFilter`: `complexity() -> u32` (low = cheap, runs first) and
  `evaluation()`, which is either `PerVariant(&dyn VariantFilter)` (decides one `Candidate` on its
  own: `keep(ctx, candidate) -> bool`) or `WholeSet(&dyn SetFilter)` (needs the whole candidate
  set: `apply(ctx, set) -> set`). The traits are `Send + Sync` and filters hold no shared mutable
  state.
- `Candidate` is a light view of one index variant (occurrence id, variant record, and its
  projected annotation values); genes, zygosity, integers, consequence terms, and the matching key
  are derived on demand. A filter declares the annotation names it reads
  (`IFilter::required_annotations`) and the patients (parents) whose variants it compares the index
  with (`IFilter::required_patients`); `FilterMain::needs()` combines them (`FilterNeeds`).
  `PreparedDataset::new(dataset, lookups, index_uuid, &needs)` builds the data of one run for these
  needs only: an `AnnotationProjection` (the declared names for the first occurrence of every index
  variant and of every variant of the declared parents; raw text borrowed from the dataset, typed
  by `interpret_annotation_ref`, values of one name ordered by annotation id) and a `ParentIndex`
  (per declared parent: `SnvClass` to occurrence, read from the lookups). A name nobody declared is not available to the
  filters. `FilterContext` carries the projection and the parent index; `parent_zygosity` gives the
  zygosity of a key in a parent (no matching occurrence is wild type, a match without a readable
  zygosity is indeterminate).
- The identity of an SNV across patients is chromosome, position, reference allele, and alternate
  allele (`SnvKey<'a>` borrows them from the variant record; `SnvLookups` maps equal keys to one
  `SnvClass`, which the engine uses for matching). The stored allele hashes are not used for
  matching.
- `FilterFactory::from_settings(&FilterSettings)` creates only the active filters: panel genes,
  lookup genes, read depth (flag and value set), impact (flag and non-empty set), one custom
  column filter per `CustomFilter`, and the MOI filter of the selected mode
  (`MoiVariantFilter` for DOM/REC, `CompHetFilter` for COMP_HET). There is no add/remove API.
- `FilterResult` has the surviving occurrence ids ordered by chromosome (1 to 22, X, Y), start
  position, and occurrence id, and their count. `SurvivorsView` (used for the pages of `GET /getSnvTable`) borrows the
  records those occurrences refer to (occurrence, variant, simple variant, analysis, sequences,
  samples, patients, annotations) from the dataset and serialize them with the shape of
  `SnvRawData`; records shared by several occurrences are written once. The annotations of an
  occurrence are found through the occurrence index of the lookups, so building the view is
  proportional to the surviving occurrences.
- `FilterMain::new(filters, &FilterTuning)` sorts the list by `complexity()` (stable). Consecutive
  per-variant filters form one bundle: one pass over the candidates, in blocks of
  `FilterTuning::block_size`, each candidate going through the bundle in order and stopping at the
  first filter that rejects it. A whole-set filter is its own stage and receives the output of the
  previous stage. The result equals applying every filter one after the other; it does not depend
  on the block size or the thread count. With `FilterTuning::threads` above 1, the calling thread
  and up to `threads - 1` scoped helper threads take the blocks of a bundle in turn (the candidates
  are collected first); the survivors are joined in block order, so the order is the same as with
  one thread. Whole-set stages run on the calling thread after the join. The threads live only for
  the call; there is no pool and no process-wide state (R-CONC-3). A helper that cannot be started
  is skipped, and a panic in a filter continues on the calling thread.
- Complexity values (`filter_engine::complexity`): read depth 10, panel and lookup genes 20,
  impact 30, custom column 40, MOI 100. Only their order matters; MOI stays after all simple and
  custom filters, as required by "Evaluation order".
- `FilterTuning` (`Application/filter_tuning.rs`) holds the engine settings. The plugin resolves
  them in `Application/settings.rs` (environment variable, then settings file, then default; see
  [configuration](../../techdocs/configuration.md)): `filter.block_size` /
  `VARIANT_FILTER_FILTER_BLOCK_SIZE` (default 4096; missing, empty, invalid, or `0` falls back to
  the next source) and `filter.threads` / `VARIANT_FILTER_FILTER_THREADS` (default 1, same
  fallback rule). `FilterTuning::DEFAULT` is the fixed default used by `run_filter`.
- To add a filter: a type that implements `VariantFilter` (or `SetFilter`) and `IFilter` (with the
  annotation names and parents it reads), a complexity value, an entry in
  `FilterFactory::from_settings`, and validation in `filter_settings.rs`.

### SNV matching and absence

Two SNVs match only when chromosome, position, reference allele, and alternate
allele are equal. CNV matching is out of scope.

The data model stores variants, not wild types. Therefore, an absent matching
variant for a selected parent is treated as wild type in the first release.

### Complex MOI filter

The complex filter derives candidate inheritance modes from index zygosity and
the family evidence:

- `DOM` starts from an index heterozygous variant.
- `REC` starts from an index homozygous variant.
- `COMP_HET` requires two distinct heterozygous index variants in the same gene.

LOH is treated as homozygous for this filter. `unk` is ignored as a fallback
case and must not produce a positive MOI match.

Index-only evaluates the index condition. Duo first evaluates the index, then
compares it with one selected parent. Trio compares the evaluated index with
both selected parents. The resulting inheritance states include parental,
single-parental, full-parental, and de-novo cases according to the selected UI
options. Small helpers should centralize zygosity classification, SNV matching,
gene grouping, and inheritance classification so Index-only, Duo, and Trio do
not duplicate genetic rules.

`check_for_denovo` only applies to Duo and Trio. If it is false, a configuration
that requires a de-novo contribution has no match. If it is true, a de-novo
variant may satisfy the relevant configuration; for example, a compound pair
may consist of one inherited and one de-novo heterozygous variant.

`paternal_disease_known` and `maternal_disease_known` denote a known disease
status for the selected parent and therefore require inheritance from that
parent. For a dominant/heterozygous index candidate, the affected parent must
carry the matching SNV as HET and the other parent must not carry it. For a
recessive/homozygous index candidate, the affected parent must be HOM; the
other parent may be HET but must not be HOM. The final truth table must express
the corresponding Duo and Trio cases for every enabled option.

### MOI test matrix

`WT` means no matching SNV. `LOH` normalizes to `HOM`. `UNK` contributes no
positive inheritance evidence and is treated like unavailable evidence for the
following tables. `P` is the selected Duo parent; `F` and `M` are the Trio
father and mother. A row marked `de novo` is accepted only when
`check_for_denovo` is true; a parental row is accepted regardless of that flag.

| Mode | Index requirement | Duo evidence | Classification |
| --- | --- | --- | --- |
| `DOM` | matching SNV is HET | `P=HET` or `P=HOM` | parental |
| `DOM` | matching SNV is HET | `P=WT` | de novo |
| `REC` | matching SNV is HOM | `P=HET` or `P=HOM` | parental contribution |
| `REC` | matching SNV is HOM | `P=WT` | de novo contribution |
| `COMP_HET` | two different HET SNVs in one gene | each component is HET or WT in `P`; with the known-disease flag of `P`, `P` carries at least one of the two | inherited, de-novo, or mixed per component |

For Trio, the same component classification is made against each parent:

| Mode | Parent evidence | Classification |
| --- | --- | --- |
| `DOM` | exactly one of `F`, `M` carries matching HET/HOM | parental |
| `DOM` | both are WT | de novo |
| `REC` | both carry at least HET | full parental contribution |
| `REC` | exactly one carries at least HET | de-novo contribution |
| `REC` | both are WT | de novo |
| `COMP_HET` | the two components have sources `F/F`, `F/M`, `M/F`, or `M/M` | fully parental |
| `COMP_HET` | one component has source `F` or `M`, the other has no source | mixed inherited/de novo |
| `COMP_HET` | neither component has a parent source | de novo |

For `COMP_HET`, a parent is a source of a component if that parent has the
same SNV as HET or HOM. Phase is intentionally not checked. Therefore all
source combinations in the table are treated as valid compound-heterozygous
pairs once the relevant option gates pass, and both index variants are kept.

`paternal_disease_known` requires paternal inheritance and
`maternal_disease_known` requires maternal inheritance. For `DOM`, the required
parent must be HET and the other must be WT. For `REC`, the required parent
must be HOM and the other may be HET but not HOM. For `COMP_HET`, each enabled
known-disease parent must supply at least one distinct component; a component
used to meet paternal inheritance must be WT in the mother, and vice versa.
Both known-disease flags are invalid for `DOM` and `REC`, but are valid for
`COMP_HET` only when father and mother each supply a different component.

The first release has no phasing guarantee. A matching pair of distinct
heterozygous variants in the same gene is therefore treated as COMP_HET without a separate
"possible" result category.

### Gene-MOI and Stringent

Gene-MOI knowledge is separate from the zygosity-derived candidate mode. The
initial Gene-MOI checker is deliberately prepared but returns `not_known` for
every gene until a validated data source is connected.

Without Stringent, `not_known` does not remove a candidate. With Stringent,
`not_known` removes it from the beginning. A later implementation replaces the
always-`not_known` checker with genuine gene-MOI knowledge; it must not change
the surrounding filter contract.

## Related

- [architecture.md](../architecture.md), rules R-LAYER-3 (contract types vs. rules), R-ERR-1
- [error-handling.md](error-handling.md): `InvalidFilterRequest`, `InvalidFilterBody`
- [table-view.md](table-view.md): the table page endpoint, the table query, and the table view cache
- Tests: `tests/implementation/unit/filter_engine/run/` (simple, custom, complex, comparators, pipeline), `tests/implementation/unit/filtered_cache.rs`, `tests/implementation/unit/state_cache.rs`, `tests/implementation/integration/filter_endpoint_response.rs`, and `tests/implementation/unit/filter_engine/` (traits, runner, factory, tuning, individual filters)
- Open work: real gene-MOI source `STORY-003`
