import re
import sys
from pathlib import Path

import pytest  # type: ignore

FIXTURE_DIRECTORY = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(FIXTURE_DIRECTORY))

import seed_molgen as seed  # noqa: E402


def plan(*args: str) -> "seed.AddPlan":
    return seed.AddPlan(seed.build_parser().parse_args(["add", *args]))


def sql_of(*args: str) -> str:
    return seed.build_add_sql(plan(*args))


def batches(sql: str) -> list[str]:
    return [batch for batch in re.split(r"^GO$", sql, flags=re.M) if batch.strip()]


def test_a_missing_patient_is_an_error_in_the_sql_unless_a_random_patient_is_created():
    existing = sql_of("--piz", "00700700", "--random", "5")
    assert "THROW 50001" in existing and "INSERT INTO patients" not in existing
    created = sql_of("--random-patient", "--random", "5")
    assert "THROW 50001" not in created and "INSERT INTO patients" in created


def test_the_random_patient_piz_depends_on_the_seed():
    assert plan("--random-patient", "--random", "1", "--seed", "1").piz == plan("--random-patient", "--random", "1", "--seed", "1").piz
    assert plan("--random-patient", "--random", "1", "--seed", "1").piz != plan("--random-patient", "--random", "1", "--seed", "2").piz


@pytest.mark.parametrize("args, message", [
    (["--piz", "1"], "nothing to load"),
    (["--piz", "1", "--random", "100001"], "between 0 and 100000"),
    (["--random", "5"], "exactly one of --piz and --random-patient"),
    (["--piz", "1", "--random-patient", "--random", "5"], "exactly one of --piz and --random-patient"),
    (["--random-patient", "--fixed", "moi:father"], "needs --random"),
    (["--piz", "1", "--fixed", "moi:uncle"], "role"),
    (["--piz", "1", "--fixed", "other:father"], "moi:<role>"),
    (["--piz", "1", "--random", "5", "--share-fixed", "2"], "between 0 and 1"),
    (["--piz", "1", "--random", "5", "--share-pool", "2"], "between 0 and 1"),
])
def test_wrong_arguments_are_refused(args, message):
    with pytest.raises(seed.SeedError, match=message):
        plan(*args)


def test_names_of_the_analysis():
    assert plan("--piz", "1", "--fixed", "moi:child_f").name == "moi-child-f"
    assert plan("--piz", "1", "--random", "3").name == "random"
    assert plan("--piz", "1", "--random", "3", "--analysis-name", "stress").name == "stress"


def test_fixed_and_random_variants_use_their_own_tool_and_origin():
    p = plan("--piz", "1", "--fixed", "moi:father", "--random", "30")
    assert p.fixed_variants and len(p.random_variants) == 30
    assert {v["annotations"]["origin"] for v in p.fixed_variants} == {"fixed"}
    assert {v["annotations"]["origin"] for v in p.random_variants} == {"random"}
    sql = seed.build_add_sql(p)
    assert "MoiFixture" in sql and "RandomGenerator" in sql
    only_random = sql_of("--piz", "1", "--random", "3")
    assert "MoiFixture" not in only_random and "INSERT INTO #ctx VALUES (@analysis_" in only_random


def test_random_variants_do_not_repeat_the_fixed_variants_of_the_same_analysis():
    p = plan("--piz", "1", "--fixed", "moi:child_f", "--random", "500", "--share-fixed", "0.9")
    keys = [seed.gen.variant_key(v) for v in p.fixed_variants + p.random_variants]
    assert len(keys) == len(set(keys))


def test_random_variants_share_fixed_variants_according_to_the_share():
    pool_keys = {seed.gen.variant_key(v) for v in seed.fixed_pool()}
    none = plan("--piz", "1", "--random", "300", "--share-fixed", "0")
    assert not any(seed.gen.variant_key(v) in pool_keys for v in none.random_variants)
    many = plan("--piz", "1", "--random", "300", "--share-fixed", "0.5")
    shared = [v for v in many.random_variants if seed.gen.variant_key(v) in pool_keys]
    assert 80 < len(shared) < 220
    assert {v["annotations"]["origin"] for v in shared} == {"fixed"}


def test_patients_overlap_in_the_noise_pool_with_equal_general_annotations():
    a = plan("--piz", "1", "--random", "2000", "--seed", "1", "--share-fixed", "0", "--pool-size", "3000")
    b = plan("--piz", "2", "--random", "2000", "--seed", "2", "--share-fixed", "0", "--pool-size", "3000")
    by_key = {seed.gen.variant_key(v): v["annotations"] for v in a.random_variants}
    common = [(by_key[k], v["annotations"]) for v in b.random_variants if (k := seed.gen.variant_key(v)) in by_key]
    assert len(common) > 100
    specific = {"zygosity", "t_ref_count", "t_alt_count", "n_ref_count", "n_alt_count"}
    for left, right in common:
        assert {k: x for k, x in left.items() if k not in specific} == {k: x for k, x in right.items() if k not in specific}


def test_no_pool_means_no_overlap_between_patients():
    a = plan("--piz", "1", "--random", "500", "--share-pool", "0", "--share-fixed", "0")
    b = plan("--piz", "2", "--random", "500", "--seed", "2", "--share-pool", "0", "--share-fixed", "0")
    assert not {seed.gen.variant_key(v) for v in a.random_variants} & {seed.gen.variant_key(v) for v in b.random_variants}


def test_a_larger_count_with_the_same_seed_extends_the_smaller_one():
    small = plan("--piz", "1", "--random", "50").random_variants
    large = plan("--piz", "1", "--random", "80").random_variants
    assert large[:50] == small


def test_the_same_arguments_give_the_same_sql():
    assert sql_of("--piz", "1", "--random", "40") == sql_of("--piz", "1", "--random", "40")
    assert sql_of("--piz", "1", "--random", "40") != sql_of("--piz", "1", "--random", "40", "--seed", "2")


def test_row_counts_and_batch_structure_of_the_sql():
    sql = sql_of("--piz", "1", "--fixed", "moi:mother", "--random", "2500")
    fixed = len(seed.moi_cases.moi_variants("mother"))
    rows = re.findall(r"^\((\d+), (\d), N'", sql, flags=re.M)
    assert len(rows) == fixed + 2500
    assert [int(n) for n, _ in rows] == list(range(1, fixed + 2501))
    for statement in re.findall(r"INSERT INTO #occ[^;]*;", sql):
        assert statement.count("\n(") <= seed.ROWS_PER_INSERT
    assert sql.count("BEGIN TRANSACTION") == 1 and sql.count("COMMIT TRANSACTION") == 1
    assert sql.index("BEGIN TRANSACTION") < sql.index("CREATE TABLE #ctx") < sql.index("CREATE TABLE #occ")
    assert sql.index("CREATE TABLE #map") < sql.index("COMMIT TRANSACTION")
    # every annotation of every occurrence is linked once
    p = plan("--piz", "1", "--fixed", "moi:mother", "--random", "2500")
    expected = sum(len(v["annotations"]) for v in p.fixed_variants + p.random_variants)
    assert len(re.findall(r"^\((\d+), (\d+)\)[,;]$", sql, flags=re.M)) == expected


def test_ids_that_are_prepared_in_python_depend_on_the_content_not_on_the_run():
    a = sql_of("--piz", "1", "--random", "20", "--seed", "1")
    b = sql_of("--piz", "2", "--random", "20", "--seed", "2")
    # Occurrence ids differ between patients, so two runs never collide.
    assert not (set(re.findall(r", '([0-9a-f-]{36})'\)$", a, flags=re.M)) & set(re.findall(r", '([0-9a-f-]{36})'\)$", b, flags=re.M)))


def test_the_sql_parses_as_tsql():
    sqlglot = pytest.importorskip("sqlglot")
    for batch in batches(sql_of("--piz", "1", "--fixed", "moi:child_m", "--random", "300")):
        sqlglot.parse(batch, read="tsql")
    for batch in batches(sql_of("--random-patient", "--random", "20")):
        sqlglot.parse(batch, read="tsql")


def test_sql_out_writes_the_file_and_loads_nothing(tmp_path, monkeypatch):
    called = []
    monkeypatch.setattr(seed.up, "execute_sql", lambda *a, **k: called.append(a))
    target = tmp_path / "out.sql"
    assert seed.main(["add", "--piz", "1", "--random", "10", "--sql-out", str(target)]) == 0
    assert target.read_text(encoding="utf-8").startswith("SET NOCOUNT ON;")
    assert not called


def test_main_reports_errors_with_exit_code_1(capsys):
    assert seed.main(["add", "--piz", "1"]) == 1
    assert "nothing to load" in capsys.readouterr().err


def test_the_database_is_reached_with_the_given_container_and_database(monkeypatch):
    calls = []
    monkeypatch.setattr(seed.up, "execute_sql", lambda sql, container, database: calls.append((container, database)))
    assert seed.main(["add", "--piz", "1", "--random", "5", "--db-container", "c1", "--database", "d1"]) == 0
    assert calls == [("c1", "d1")]
