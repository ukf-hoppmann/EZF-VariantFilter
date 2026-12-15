# Tests

All tests live below `tests/`; `src/` contains no test modules (R-LAYER-4, checked by
`architecture_rules`). Implementation tests are in `tests/implementation/unit/` and
`tests/implementation/integration/`, owner-run functional tests in `tests/functional/<function>/`.
Shared helpers (fake host, fixture builders, oracles, generators) are in `tests/helpers/`, test data
in `tests/fixtures/`. Every implementation test binary is registered as `[[test]]` in `Cargo.toml`.

## Commands

All implementation tests:

```bash
cargo test
```

Architecture rules only (`docs/development/architecture.md`):

```bash
cargo test --test architecture_rules
```

Endpoint tests that need a cache entry of a user call the plugin through
`handle_endpoint` with a fake host database
(`tests/helpers/fake_host.rs`, payload `tests/fixtures/snv_payload_one_patient.json`);
only the database function of the host is replaced.

## Filter benchmark

`tests/implementation/integration/filter_benchmark.rs` runs one filter request (read depth,
impact, DOM trio) on generated trio data and prints, per size, the setup time (dataset build),
the filter time, the memory of the dataset, and the extra memory peak of the request. The data
are made up and built in memory by `tests/helpers/trio_generator.rs` (fixed seed, nothing is
stored in the repository). It is ignored by `cargo test`; the numbers are for comparing the
engine before and after a change, not absolute values.

```bash
cargo test --release --test filter_benchmark -- --ignored --nocapture
```

Options (environment variables): `BENCH_SIZES` (index variants, comma separated, default
`10000,100000`), `BENCH_ANNOTATIONS` (annotations per occurrence, default `40`), `BENCH_THREADS` (thread counts of
`filter.threads`, comma separated, default `1,4`; the benchmark checks that all counts give the same
result). Example:

```bash
BENCH_SIZES=10000,50000 BENCH_ANNOTATIONS=20 cargo test --release --test filter_benchmark -- --ignored --nocapture
```

Memory grows with both values (100,000 index variants with 40 annotations need about 1.8 GiB),
so raise them step by step and check the memory of the machine first (1,000,000 index variants
with 40 annotations need about 17 GB).

## Table view benchmark

`tests/implementation/integration/table_view_benchmark.rs` measures, on generated trio data, what
building and sorting a list of occurrence ids costs (`TASK-010`): reading the sort key once per id
against at every comparison, the pass over the ids with one, three, and five conditions on one,
two, and four threads, and the direct annotation scan against the filter engine's projection. It
is ignored by `cargo test`.

```bash
BENCH_SIZES=10000,50000 cargo test --release --test table_view_benchmark -- --ignored --nocapture
```

Options: `BENCH_SIZES` (index variants, default `10000,50000`), `BENCH_ANNOTATIONS` (default `29`).

## Functional tests

Functional tests belong to the owner. They are not part of `cargo test`
(`test = false` in `Cargo.toml`) and are not evidence for implementation work.
Each one prints its input and a readable result.

Run one (the output needs `--nocapture`; set `NO_COLOR=1` for plain text):

```bash
cargo test --test functional_filters -- --nocapture
```

| Function | Scenario | What it checks |
|---|---|---|
| Filters (`tests/functional/filters/`) | `which_variants_does_my_filter_keep`: family trio (index, father, mother), 10 index variants, filter engine directly | Which variants a `FilterSettings` JSON keeps and which it removes |
| Filters | `which_variants_does_my_filter_keep_through_the_endpoints`: the same family, loaded with `POST /loadSnvData` and filtered with `POST /filterSnvData` (fake host database) | The same result through cache, endpoints, and JSON; fails if it differs from the direct run |

Run one scenario by adding a name part: `cargo test --test functional_filters through -- --nocapture`.

Use: edit the JSON in `tests/functional/filters/ui_filter_settings.rs`
(same shape as the UI sends it, for example `impact_set` from `["LOW"]` to
`["MED"]`) and run the command again. The table shows every variant as kept or
removed. The test data is in `tests/functional/filters/family_dataset.rs`.
Optionally enter the positions you expect in `expected_kept_positions()`;
deviations are marked in the table and fail the test.

### MOI matrix

| Function | Scenario | What it checks |
| --- | --- | --- |
| Complex filter (MOI) | `moi_matrix` | Runs DOM, REC and COMP_HET over every Idx/V/M genotype combination (het, hom, -), every parent topology (index-only, duo-father, duo-mother, trio) and all combinations of `check_for_denovo`, `paternal_disease_known` (flag `V`), `maternal_disease_known` (flag `M`). Prints a Markdown matrix of the kept variants and compares it with the contract (`docs/development/interfaces/filter-contract.md`). `include_cnvs` and `stringent` are fixed to false. |

```bash
cargo test --test moi_matrix
```

Options (after `--`): `--mode dom|rec|comp_het|all`,
`--topology index|duo-father|duo-mother|trio|all`, `--out <file>`, `--stdout`.
Without `--out` the report is stored automatically as
`docs/test/filter_test/YYYY-MM-DD_moi_matrix[_<mode>][_<topology>].md`; an
existing file is never overwritten (a counter `_2`, `_3`, ... is appended).
`--stdout` prints instead of writing a file. Example:

```bash
cargo test --test moi_matrix -- --mode comp_het --topology trio --out report.md
```

In the report, `!` marks a result that differs from the contract, `(x)` an
invalid option combination (no expectation) and `[x]` a case the contract
leaves open. The code is in `tests/functional/filters/moi_matrix/`.

## MolgenDB database fixtures

`tests/fixtures/molgen/` holds test data that is loaded into the MolgenDB (SQL Server) itself, not
into the plugin cache. Source: `EZF-Backend`, branch `Development`, `docs/TestCases/molgen/`
(copied, loader and fixture format unchanged). They are not used by `cargo test`.

| File | Content |
|---|---|
| `01_…json` to `04_…json` | Hand-written cases: 15 occurrences (12 distinct variants) in 4 patients and analyses, shared variants, two callers |
| `05_edge_cases.sql` | Patient without analysis, unknown dynamic annotation, two values for one annotation |
| `upload_test_fixtures.py` | Loader (`--file` / `--directory`, `--validate-only`, `--apply-edge-cases`) |
| `generate_molgen_fixtures.py` | `enrich`: adds the extended annotations to `01`–`04`; `bulk`: random fixtures with many variants |

Extended annotations (in addition to zygosity, read counts, gene, and consequence):
`gnomad_af`, `gnomad_af_popmax`, `gnomad_hom_count`, `clinvar_significance`, `clinvar_review_status`,
`omim_inheritance`, `omim_phenotype`, `acmg_class`, `cadd_phred`, `revel`, `spliceai_max`,
`gene_pli`, `gene_loeuf`, `internal_count`. Variant and gene values are the same in every patient;
some are missing on purpose (ClinVar for about 65 % of the variants, OMIM for about 45 % of the genes,
REVEL for non-missense variants).

Large amounts of data (generated, deterministic per `--seed`, written to `tests/fixtures/molgen/bulk/`,
which is not committed):

```bash
python3 tests/fixtures/molgen/generate_molgen_fixtures.py bulk --patients 3 --variants 1000 --extra-existing 500
```

Options: `--patients` (new patients), `--variants` (per new patient), `--extra-existing N` (one extra
analysis with N variants for each patient of `01`–`04`), `--shared-pool` / `--shared-fraction`
(variants that several patients have in common), `--seed`, `--output`. Check and load:

```bash
python3 tests/fixtures/molgen/upload_test_fixtures.py --directory tests/fixtures/molgen/bulk --validate-only
python3 tests/fixtures/molgen/upload_test_fixtures.py --directory tests/fixtures/molgen/bulk
```

The loader writes one SQL script with a lookup per annotation value: 1,000 variants give about
25 MB of SQL, 10,000 variants about 250 MB (the batch limit of SQL Server). Use up to about 2,000
variants per file, or several patients and analyses, until the loader has a bulk mode.

Tests of the generator and the loader (needs `pytest`):

```bash
python3 -m pytest tests/fixtures/molgen/tests
```
