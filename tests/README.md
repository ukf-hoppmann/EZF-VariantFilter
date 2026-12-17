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

## MolgenDB database test data

`tests/fixtures/molgen/` fills the MolgenDB (SQL Server) itself with fixed and random genetic test
data, so that the running system (backend with plugin, Swagger UI, ezf-ui) can be tried against it.
It is not used by `cargo test`. Source of the hand-written cases and of the loader: `EZF-Backend`,
branch `Development`, `docs/TestCases/molgen/` (copied; EZF-Backend itself is not changed).

Intended use: set up the database again, load the test data, start the backend, test in the UI.
The database is reached like the old loader does it (`docker exec` into `ezf-dev-db-1`, database
`molgendb`; options `--db-container` and `--database`).

| File | Content |
|---|---|
| `01_…json` to `04_…json` | Hand-written cases: 15 occurrences (12 distinct variants) in 4 patients and analyses, shared variants, two callers |
| `05_edge_cases.sql` | Patient without analysis, unknown dynamic annotation, two values for one annotation |
| `seed_molgen.py` | The tool: `fixed` and `add` (below) |
| `moi_cases.py` | Fixed variants of the MOI family (Father, Mother, Child) |
| `generate_molgen_fixtures.py` | Annotation values and random variants; `enrich` adds the extended annotations and `origin=fixed` to `01`–`04` |
| `upload_test_fixtures.py` | The loader of the backend (JSON → SQL), used by `fixed` |

```bash
python3 tests/fixtures/molgen/seed_molgen.py fixed --apply-edge-cases
python3 tests/fixtures/molgen/seed_molgen.py add --piz 00700700 --fixed moi:child_f
python3 tests/fixtures/molgen/seed_molgen.py add --piz 00700700 --random 5000 --share-fixed 0.1
python3 tests/fixtures/molgen/seed_molgen.py add --piz 00700700 --random 5000 --share-pool 0.5 --pool-size 10000
python3 tests/fixtures/molgen/seed_molgen.py add --piz 00700700 --fixed moi:father --random 2000
python3 tests/fixtures/molgen/seed_molgen.py add --random-patient --random 20000 --seed 7
```

- `fixed` loads the cases 01–04 (patients Max, Erika, Mina; several callers; shared variants).
  `--validate-only` only checks the files. The edge cases are not marked with `origin`.
- `add` attaches a **new analysis** to one patient (`--piz`). A PIZ that does not exist is an
  error; `--random-patient` creates a new random patient and prints its PIZ. Parameters:
  `--fixed moi:<role>` (`father`, `mother`, `child_f`, `child_m`), `--random N` (at most 100,000),
  `--share-fixed F` (share of the random variants that reuse a fixed variant, default 0.05),
  `--share-pool F` and `--pool-size N` (share drawn from a common pool of random variants that is
  the same for every patient and every `--seed`, default 0.3 and 20000; this makes patients overlap
  like real data, and a variant has the same general annotations in every patient),
  `--analysis-name`, `--seed`, `--sql-out FILE` (write the SQL instead of loading it).
- The analysis is named after its content: `moi-father`, `moi-mother`, `moi-child-f`, `moi-child-m`,
  `random`. The name is in the file path (`/data/seed/<PIZ>/<name>.vcf`), in the `sample_id`
  (`<name>-<PIZ>`), and in the `qc` JSON (`name`, `origin`), because the table `analyses` has no
  name column.
- Every variant has the annotation `origin` (`fixed` or `random`). Fixed variants of `add` belong
  to the tool `MoiFixture`, random ones to `RandomGenerator`. A fixed variant that a random
  analysis reuses (`--share-fixed`) keeps its annotations, `origin=fixed` included, so that the
  variant has the same general annotations in every patient; only the tool tells the two apart.
- Overlaps between patients come from `--share-fixed` and `--share-pool`. Without them every random
  variant occurs in one patient only, which is not realistic. Random data is not added to an
  existing database retroactively: set the database up again and repeat the seeding to get the
  overlaps. A smaller `--pool-size` gives more overlap.
- The MOI family has one variant for each genotype combination of child, father, and mother
  (26, gene names like `MOI_Chet_Fwt_Mhom`) and 45 gene pairs for compound heterozygosity
  (`MOI_CH_Fhet-Mwt_Fwt-Mhet`). Every role gets only the variants its person carries. The plugin
  has no X-linked rule, so `child_f` and `child_m` carry the same data.
- Running the same command again adds nothing twice; a larger `--random` with the same `--seed`
  adds the missing variants. There is no delete: set up the database again.

Extended annotations: `gnomad_af`, `gnomad_af_popmax`, `gnomad_hom_count`, `clinvar_significance`,
`clinvar_review_status`, `omim_inheritance`, `omim_phenotype`, `acmg_class`, `cadd_phred`, `revel`,
`spliceai_max`, `gene_pli`, `gene_loeuf`, `internal_count`, `origin`. Variant and gene values are
the same in every patient. Random data leaves some values out on purpose (ClinVar for about 65 % of
the variants, OMIM for about 45 % of the genes, REVEL for non-missense variants). The MOI variants
have values that no frequency, ClinVar, or score filter removes, so only the genotype decides.

The random data is generated in memory and sent in blocks of 1,000 rows (no data files); 100,000
variants with about 33 annotations each give about 60 MB of SQL and take about 10 s to generate.
**Not yet run against a real SQL Server**: the generated SQL is checked only for T-SQL syntax
(`sqlglot`) and by the tests below.

Tests of the generator and the loader (needs `pytest`; `sqlglot` is optional):

```bash
python3 -m pytest tests/fixtures/molgen/tests
```
