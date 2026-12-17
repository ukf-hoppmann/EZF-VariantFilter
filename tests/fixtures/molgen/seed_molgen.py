#!/usr/bin/env python3
"""Fill the MolgenDB test database with fixed and random genetic test data.

Use it on a freshly set up database, before the backend is started. Two commands:

  fixed   load the hand-written cases 01-04 (several patients, callers, shared variants);
          optionally the edge cases of 05_edge_cases.sql.
  add     attach genetic data to one patient (identified by its PIZ) as a NEW analysis:
            --fixed moi:<role>   the fixed variants of one role of the MOI family
                                 (father, mother, child_f, child_m; see moi_cases.py)
            --random N           N random variants (at most 100000)
          or both. A PIZ that does not exist is an error, unless --random-patient is given: then
          a new random patient is created and its PIZ is printed.

Every variant carries the annotation `origin` (`fixed` or `random`). The fixed variants are
attached to the tool `MoiFixture`, the random ones to the tool `RandomGenerator`, so the two can
be told apart in the database.

Overlaps between patients (the "noise" a real filter has to deal with) come from two sources:
fixed variants (--share-fixed) and a common pool of random variants (--share-pool, --pool-size).
The pool does not depend on --seed, so every patient draws from the same variants. A variant that
occurs in several patients has the same general annotations everywhere (only zygosity and read
counts differ per patient); a shared fixed variant keeps its annotations, `origin` included. The random data is generated in memory and sent straight to the
database; no data files are written.

Examples:

  python3 seed_molgen.py fixed --apply-edge-cases
  python3 seed_molgen.py add --piz 00700700 --fixed moi:child_f
  python3 seed_molgen.py add --piz 00700700 --random 5000 --share-fixed 0.1
  python3 seed_molgen.py add --random-patient --random 20000 --seed 7

An analysis is identified by its file path (`/data/seed/<PIZ>/<name>.vcf`). Running the same
command again does not duplicate anything; a larger --random with the same --seed adds the
missing variants. To start from scratch, set up the database again.
"""

from __future__ import annotations

import argparse
import functools
import json
import sys
from pathlib import Path
from typing import Any, Iterable, Iterator

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import generate_molgen_fixtures as gen  # noqa: E402
import moi_cases  # noqa: E402
import upload_test_fixtures as up  # noqa: E402

MAX_RANDOM = 100_000
POOL_SEED = 20240601  # the common variant pool is the same for every run and every --seed
DEFAULT_POOL_SIZE = 20_000
DEFAULT_SHARE_POOL = 0.3
ROWS_PER_INSERT = 1_000  # the limit of one INSERT ... VALUES in SQL Server
STATEMENTS_PER_BATCH = 100
TOOL_FIXED = {"tool_name": "MoiFixture", "tool_version": "1.0.0", "tool_metadata": {}}
TOOL_RANDOM = {"tool_name": "RandomGenerator", "tool_version": "1.0.0", "tool_metadata": {}}
TOOL_KIND_FIXED = 0
TOOL_KIND_RANDOM = 1
REQUIRED_TABLES = (
    "users", "patients", "patient_identifiers", "samples", "files", "sequences", "pipelines",
    "reference_genomes", "analyses", "seq_ana_maps", "tools", "pipe_tool_maps", "variants",
    "analysis_specific_variants", "simple_variants", "annotations", "annotation_maps",
)


class SeedError(RuntimeError):
    """An expected failure caused by the arguments."""


# ---------------------------------------------------------------------------------------------
# What to load
# ---------------------------------------------------------------------------------------------


def load_base_fixtures() -> list[dict[str, Any]]:
    return [json.loads((HERE / name).read_text(encoding="utf-8")) for name in gen.BASE_FIXTURES]


def fixed_pool() -> list[dict[str, Any]]:
    """The fixed variants (cases 01-04 and the whole MOI family) that random data may share."""
    pool: dict[str, dict[str, Any]] = {}
    for document in load_base_fixtures():
        for variant in gen.iter_variants(document):
            pool.setdefault(gen.variant_key(variant), variant)
    for role in moi_cases.ROLES:
        for variant in moi_cases.moi_variants(role):
            pool.setdefault(gen.variant_key(variant), variant)
    return list(pool.values())


@functools.lru_cache(maxsize=4)
def noise_pool(size: int) -> tuple[dict[str, Any], ...]:
    """The common pool of random variants (without annotations); the same for every run."""
    rng = gen.stable_random(POOL_SEED, "pool")
    used: set[str] = set()
    return tuple(gen.random_variant(rng, used, [], 0.0) for _ in range(size))


def random_variants(
    count: int,
    seed: int,
    label: str,
    pool: list[dict[str, Any]],
    share_fixed: float,
    exclude: set[str],
    share_pool: float = 0.0,
    pool_size: int = DEFAULT_POOL_SIZE,
) -> list[dict[str, Any]]:
    """`count` random variants with annotations.

    A part reuses a fixed variant (`share_fixed`), a part is drawn from the common noise pool
    (`share_pool`), the rest is new. The result for a given seed is a prefix of the result for a
    larger count.
    """
    rng = gen.stable_random(seed, "random", label)
    noise = noise_pool(pool_size) if share_pool > 0 and pool_size > 0 else ()
    used = set(exclude)
    result: list[dict[str, Any]] = []
    while len(result) < count:
        variant = None
        draw = rng.random()
        if pool and draw < share_fixed:
            for _ in range(5):
                candidate = rng.choice(pool)
                if gen.variant_key(candidate) not in used:
                    # Same variant, same annotations (origin included) as in the fixed data.
                    variant = {key: value for key, value in candidate.items() if key != "annotations"}
                    variant["annotations"] = dict(candidate["annotations"])
                    used.add(gen.variant_key(candidate))
                    break
        elif noise and draw < share_fixed + share_pool:
            for _ in range(5):
                candidate = rng.choice(noise)
                if gen.variant_key(candidate) not in used:
                    variant = dict(candidate)
                    # General values come from the pool seed (equal for every patient); only the
                    # patient-specific values (zygosity, read counts) depend on this analysis.
                    occurrence_rng = gen.stable_random(seed, "occurrence", label, gen.variant_key(variant))
                    variant["annotations"] = gen.occurrence_annotations(occurrence_rng, POOL_SEED, variant)
                    used.add(gen.variant_key(candidate))
                    break
        if variant is None:
            variant = gen.random_variant(rng, used, [], 0.0)
            occurrence_rng = gen.stable_random(seed, "occurrence", label, gen.variant_key(variant))
            variant["annotations"] = gen.occurrence_annotations(occurrence_rng, seed, variant)
        result.append(variant)
    return result


class AddPlan:
    """Everything `add` loads: the patient, the analysis, and the variants of both origins."""

    def __init__(self, arguments: argparse.Namespace) -> None:
        if arguments.random < 0 or arguments.random > MAX_RANDOM:
            raise SeedError(f"--random must be between 0 and {MAX_RANDOM}")
        if not 0.0 <= arguments.share_fixed <= 1.0:
            raise SeedError("--share-fixed must be between 0 and 1")
        if not 0.0 <= arguments.share_pool <= 1.0:
            raise SeedError("--share-pool must be between 0 and 1")
        if arguments.pool_size < 0:
            raise SeedError("--pool-size must not be negative")
        if not arguments.fixed and arguments.random == 0:
            raise SeedError("nothing to load: give --fixed and/or --random")
        if bool(arguments.piz) == bool(arguments.random_patient):
            raise SeedError("give exactly one of --piz and --random-patient")
        if arguments.random_patient and not arguments.random:
            raise SeedError("--random-patient needs --random (it creates a patient for random data)")

        self.seed = arguments.seed
        self.create_patient = bool(arguments.random_patient)
        self.fixed_role = None
        self.fixed_variants: list[dict[str, Any]] = []
        if arguments.fixed:
            kind, _, role = arguments.fixed.partition(":")
            if kind != "moi" or role not in moi_cases.ROLES:
                raise SeedError(f"--fixed must be moi:<role> with a role of {', '.join(moi_cases.ROLES)}")
            self.fixed_role = role
            self.fixed_variants = moi_cases.moi_variants(role)

        if self.create_patient:
            digits = gen.digest_int(self.seed, "random-patient") % 10**7
            self.piz = f"8{digits:07d}"
            self.identity: dict[str, Any] | None = {
                "first_name": "Random",
                "last_name": f"Patient{self.piz}",
                "date_of_birth": "1980-01-01",
                "sex": "u",
                "piz": self.piz,
                "identifiers": [{"type": "master", "value": f"RANDOM-{self.piz}"}],
            }
        else:
            self.piz = arguments.piz
            self.identity = None

        if arguments.analysis_name:
            self.name = arguments.analysis_name
        elif self.fixed_role:
            self.name = "moi-" + self.fixed_role.replace("_", "-")
        else:
            self.name = "random"

        exclude = {gen.variant_key(variant) for variant in self.fixed_variants}
        self.random_variants = random_variants(
            arguments.random, self.seed, f"{self.piz}/{self.name}", fixed_pool(), arguments.share_fixed, exclude,
            arguments.share_pool, arguments.pool_size,
        )

    def summary(self) -> str:
        return (
            f"patient {self.piz}{' (new)' if self.create_patient else ''}, analysis '{self.name}': "
            f"{len(self.fixed_variants)} fixed + {len(self.random_variants)} random variants"
        )


# ---------------------------------------------------------------------------------------------
# SQL
# ---------------------------------------------------------------------------------------------


def _text(value: str) -> str:
    return up._sql_text(value)


def _batches(statements: Iterable[str]) -> Iterator[str]:
    """The statements with a `GO` after every STATEMENTS_PER_BATCH of them."""
    count = 0
    for statement in statements:
        yield statement
        count += 1
        if count % STATEMENTS_PER_BATCH == 0:
            yield "GO"
    yield "GO"


def _inserts(header: str, rows: Iterable[str]) -> Iterator[str]:
    """INSERT statements of at most ROWS_PER_INSERT rows each."""
    block: list[str] = []
    for row in rows:
        block.append(row)
        if len(block) == ROWS_PER_INSERT:
            yield f"{header}\nVALUES\n" + ",\n".join(block) + ";"
            block = []
    if block:
        yield f"{header}\nVALUES\n" + ",\n".join(block) + ";"


def build_prelude(plan: AddPlan, template: dict[str, Any]) -> str:
    """Batch 1: the patient, the analysis, and the tools; their ids are kept in #ctx."""
    builder = up.SqlFixtureBuilder()
    if plan.create_patient and plan.identity is not None:
        patient = builder.ensure_patient(plan.identity)
    else:
        patient = builder.variable("patient")
        builder.add(
            f"DECLARE {patient} uniqueidentifier;",
            f"SELECT {patient} = id FROM patients WHERE primary_hospital_id = {_text(plan.piz)};",
            f"IF {patient} IS NULL",
            "    THROW 50001, N'No patient with this PIZ exists in the database. "
            "Use --random-patient to create a new random patient.', 1;",
        )
    path_stem = f"/data/seed/{plan.piz}/{plan.name}"
    sample_id = f"{plan.name}-{plan.piz}"
    qc = {"name": plan.name, "origin": [o for o, n in (("fixed", plan.fixed_variants), ("random", plan.random_variants)) if n]}
    sequence = builder.ensure_sequence(patient, {
        "file": {"host": "test-host", "path": path_stem + ".bam"},
        "seq_name": f"{sample_id}-SEQ",
        "seq_metadata": {"technology": "Illumina", "read_length": 150},
        "sample": {
            "tissue_type": "blood", "tumor_cell_content": 0.0, "sample_id": sample_id, "sample_type": "germline",
        },
    })
    pipeline = builder.ensure_pipeline(template["analysis"]["pipeline"])
    reference_genome = builder.ensure_reference_genome(template["analysis"]["reference_genome"])
    analysis = builder.ensure_analysis(
        {
            "file": {"host": "test-host", "path": path_stem + ".vcf"},
            "date_of_report": template["analysis"]["date_of_report"],
            "start_of_analysis": template["analysis"]["start_of_analysis"],
            "qc": qc,
        },
        pipeline, reference_genome, [sequence],
    )
    tool_fixed = builder.ensure_tool(pipeline, TOOL_FIXED) if plan.fixed_variants else "NULL"
    tool_random = builder.ensure_tool(pipeline, TOOL_RANDOM) if plan.random_variants else "NULL"

    checks = [
        f"IF OBJECT_ID(N'dbo.{table}', N'U') IS NULL "
        f"THROW 50000, 'Required MolgenDB table dbo.{table} is missing.', 1;"
        for table in REQUIRED_TABLES
    ]
    lines = [
        "SET NOCOUNT ON;",
        "SET XACT_ABORT ON;",
        *checks,
        "BEGIN TRANSACTION;",
        f"DECLARE @fixture_user_id uniqueidentifier = '{up.FIXTURE_USER_ID}';",
        f"IF NOT EXISTS (SELECT 1 FROM users WHERE username = {_text(up.FIXTURE_USERNAME)})",
        "    INSERT INTO users (id, username, first_name, last_name, created_by)",
        f"    VALUES (@fixture_user_id, {_text(up.FIXTURE_USERNAME)}, N'EZF', N'Fixture Loader', @fixture_user_id);",
        "ELSE",
        f"    SELECT @fixture_user_id = id FROM users WHERE username = {_text(up.FIXTURE_USERNAME)};",
        *builder.lines,
        "CREATE TABLE #ctx (analysis_id uniqueidentifier, tool_fixed uniqueidentifier NULL, "
        "tool_random uniqueidentifier NULL, user_id uniqueidentifier);",
        f"INSERT INTO #ctx VALUES ({analysis}, {tool_fixed}, {tool_random}, @fixture_user_id);",
        "GO",
    ]
    return "\n".join(lines)


CTX = (
    "DECLARE @analysis uniqueidentifier, @tool_fixed uniqueidentifier, @tool_random uniqueidentifier, "
    "@user uniqueidentifier;\n"
    "SELECT @analysis = analysis_id, @tool_fixed = tool_fixed, @tool_random = tool_random, @user = user_id FROM #ctx;"
)
TOOL_OF = "CASE o.tool_kind WHEN 0 THEN @tool_fixed ELSE @tool_random END"


def occurrence_rows(plan: AddPlan) -> Iterator[tuple[int, int, dict[str, Any]]]:
    """(number, tool kind, variant) of every occurrence; the number starts at 1."""
    number = 0
    for kind, variants in ((TOOL_KIND_FIXED, plan.fixed_variants), (TOOL_KIND_RANDOM, plan.random_variants)):
        for variant in variants:
            number += 1
            yield number, kind, variant


def build_body(plan: AddPlan) -> Iterator[str]:
    """Batches 2 to n: stage the occurrences and their annotations, then write them set-based."""
    occurrences = list(occurrence_rows(plan))

    yield (
        "CREATE TABLE #occ (n int NOT NULL PRIMARY KEY, tool_kind tinyint NOT NULL, "
        "chromosome nvarchar(8) NOT NULL, start_position bigint NOT NULL, end_position bigint NOT NULL, "
        "reference_allele nvarchar(4000) NOT NULL, alt_allele nvarchar(4000) NOT NULL, "
        "variant_type nvarchar(32) NOT NULL, new_variant_id uniqueidentifier NOT NULL, "
        "new_occ_id uniqueidentifier NOT NULL, variant_id uniqueidentifier NULL, occ_id uniqueidentifier NULL);"
    )
    rows = (
        f"({n}, {kind}, {_text(v['chromosome'])}, {v['start_position']}, {v['end_position']}, "
        f"{_text(v['reference_allele'])}, {_text(v['alt_allele'])}, {_text(v['variant_type'])}, "
        f"'{gen.uuid_text('variant', gen.variant_key(v), v['variant_type'])}', "
        f"'{gen.uuid_text('occurrence', plan.piz, plan.name, kind, gen.variant_key(v))}')"
        for n, kind, v in occurrences
    )
    yield from _batches(_inserts(
        "INSERT INTO #occ (n, tool_kind, chromosome, start_position, end_position, reference_allele, "
        "alt_allele, variant_type, new_variant_id, new_occ_id)", rows))

    # Variants: reuse the ones that exist, create the others.
    yield CTX
    yield (
        "UPDATE o SET variant_id = sv.variant_id FROM #occ o JOIN simple_variants sv "
        "ON sv.variant_type = o.variant_type AND sv.reference_allele = o.reference_allele "
        "AND sv.alt_allele = o.alt_allele AND sv.chromosome = o.chromosome "
        "AND sv.start_position = o.start_position AND sv.end_position = o.end_position;"
    )
    yield "INSERT INTO variants (id, created_by) SELECT o.new_variant_id, @user FROM #occ o WHERE o.variant_id IS NULL;"
    yield (
        "INSERT INTO simple_variants (id, variant_id, reference_allele, alt_allele, variant_type, "
        "reference_allele_hash, alt_allele_hash, chromosome, start_position, end_position) "
        "SELECT NEWID(), o.new_variant_id, o.reference_allele, o.alt_allele, o.variant_type, "
        "HASHBYTES('MD5', CONVERT(varchar(max), o.reference_allele)), "
        "HASHBYTES('MD5', CONVERT(varchar(max), o.alt_allele)), "
        "o.chromosome, o.start_position, o.end_position FROM #occ o WHERE o.variant_id IS NULL;"
    )
    yield "UPDATE #occ SET variant_id = new_variant_id WHERE variant_id IS NULL;"

    # Occurrences of the analysis.
    yield (
        "INSERT INTO analysis_specific_variants (id, variant_id, tool_id, analysis_id, created_by) "
        f"SELECT o.new_occ_id, o.variant_id, {TOOL_OF}, @analysis, @user FROM #occ o "
        "WHERE NOT EXISTS (SELECT 1 FROM analysis_specific_variants x WHERE x.variant_id = o.variant_id "
        f"AND x.analysis_id = @analysis AND x.tool_id = {TOOL_OF});"
    )
    yield (
        "UPDATE o SET occ_id = x.id FROM #occ o JOIN analysis_specific_variants x "
        f"ON x.variant_id = o.variant_id AND x.analysis_id = @analysis AND x.tool_id = {TOOL_OF};"
    )
    yield "GO"

    # Annotations: every distinct (name, value) once.
    annotation_index: dict[tuple[str, str], int] = {}
    pairs: list[tuple[int, int]] = []
    for n, _kind, variant in occurrences:
        for name, raw in variant["annotations"].items():
            key = (name, up.annotation_value_to_text(raw))
            index = annotation_index.setdefault(key, len(annotation_index) + 1)
            pairs.append((n, index))
    yield (
        "CREATE TABLE #ann (a int NOT NULL PRIMARY KEY, name nvarchar(256) NOT NULL, "
        "value nvarchar(1024) NOT NULL, new_id uniqueidentifier NOT NULL, id uniqueidentifier NULL);"
    )
    ann_rows = (
        f"({index}, {_text(name)}, {_text(value)}, '{gen.uuid_text('annotation', name, value)}')"
        for (name, value), index in annotation_index.items()
    )
    yield from _batches(_inserts("INSERT INTO #ann (a, name, value, new_id)", ann_rows))
    yield CTX
    yield (
        "UPDATE a SET id = x.id FROM #ann a JOIN annotations x "
        "ON x.annotation_name = a.name AND x.annotation_value = a.value;"
    )
    yield (
        "INSERT INTO annotations (id, annotation_name, annotation_value, created_by) "
        "SELECT a.new_id, a.name, a.value, @user FROM #ann a WHERE a.id IS NULL;"
    )
    yield "UPDATE #ann SET id = new_id WHERE id IS NULL;"
    yield "GO"

    # Links between occurrences and annotations.
    yield "CREATE TABLE #map (n int NOT NULL, a int NOT NULL);"
    yield from _batches(_inserts("INSERT INTO #map (n, a)", (f"({n}, {a})" for n, a in pairs)))
    yield (
        "INSERT INTO annotation_maps (annotation_id, analysis_specific_variant_id) "
        "SELECT a.id, o.occ_id FROM #map m JOIN #occ o ON o.n = m.n JOIN #ann a ON a.a = m.a "
        "WHERE NOT EXISTS (SELECT 1 FROM annotation_maps x "
        "WHERE x.annotation_id = a.id AND x.analysis_specific_variant_id = o.occ_id);"
    )
    yield "COMMIT TRANSACTION;"
    yield "GO"


def build_add_sql(plan: AddPlan) -> str:
    template = load_base_fixtures()[0]
    return "\n".join([build_prelude(plan, template), *build_body(plan)]) + "\n"


# ---------------------------------------------------------------------------------------------
# Commands
# ---------------------------------------------------------------------------------------------


def command_fixed(arguments: argparse.Namespace) -> int:
    forwarded = ["--directory", str(HERE), "--db-container", arguments.db_container, "--database", arguments.database]
    if arguments.validate_only:
        forwarded.append("--validate-only")
    if arguments.apply_edge_cases:
        forwarded.append("--apply-edge-cases")
    return up.main(forwarded)


def command_add(arguments: argparse.Namespace) -> int:
    plan = AddPlan(arguments)
    print("Plan:", plan.summary())
    sql = build_add_sql(plan)
    if arguments.sql_out:
        Path(arguments.sql_out).write_text(sql, encoding="utf-8")
        print(f"SQL written to {arguments.sql_out} ({len(sql) / 1_000_000:.1f} MB); nothing was loaded.")
        return 0
    up.execute_sql(sql, arguments.db_container, arguments.database)
    print("Loaded.", plan.summary())
    if plan.create_patient:
        print(f"New patient PIZ: {plan.piz}")
    return 0


def add_database_options(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--db-container", default=up.DEFAULT_DB_CONTAINER, help=f"database container (default {up.DEFAULT_DB_CONTAINER})")
    parser.add_argument("--database", default=up.DEFAULT_DATABASE, help=f"database name (default {up.DEFAULT_DATABASE})")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)

    fixed = commands.add_parser("fixed", help="load the hand-written cases 01-04")
    fixed.add_argument("--validate-only", action="store_true", help="validate the files, do not touch the database")
    fixed.add_argument("--apply-edge-cases", action="store_true", help="also run 05_edge_cases.sql")
    add_database_options(fixed)
    fixed.set_defaults(handler=command_fixed)

    add = commands.add_parser("add", help="attach a new analysis with genetic data to a patient")
    add.add_argument("--piz", help="PIZ (primary_hospital_id) of the patient that gets the analysis")
    add.add_argument("--random-patient", action="store_true", help="create a new random patient instead of --piz")
    add.add_argument("--fixed", metavar="moi:ROLE", help=f"fixed variants of one MOI role: {', '.join('moi:' + r for r in moi_cases.ROLES)}")
    add.add_argument("--random", type=int, default=0, metavar="N", help=f"number of random variants (0 to {MAX_RANDOM})")
    add.add_argument("--share-fixed", type=float, default=0.05, metavar="F", help="share of the random variants that reuse a fixed variant (default 0.05)")
    add.add_argument("--share-pool", type=float, default=DEFAULT_SHARE_POOL, metavar="F", help=f"share of the random variants drawn from the common noise pool, so that patients overlap (default {DEFAULT_SHARE_POOL})")
    add.add_argument("--pool-size", type=int, default=DEFAULT_POOL_SIZE, metavar="N", help=f"size of the common noise pool (default {DEFAULT_POOL_SIZE}); smaller means more overlap")
    add.add_argument("--analysis-name", help="name of the analysis (default: moi-<role> or random)")
    add.add_argument("--seed", type=int, default=1, help="seed of the random data (default 1)")
    add.add_argument("--sql-out", metavar="FILE", help="write the SQL to a file instead of loading it")
    add_database_options(add)
    add.set_defaults(handler=command_add)
    return parser


def main(argv: list[str] | None = None) -> int:
    arguments = build_parser().parse_args(argv)
    try:
        return arguments.handler(arguments)
    except (SeedError, up.FixtureUploadError) as error:
        print(f"Error: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
