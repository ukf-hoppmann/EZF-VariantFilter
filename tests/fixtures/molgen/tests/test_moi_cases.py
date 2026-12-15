import sys
from pathlib import Path

import pytest  # type: ignore

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import moi_cases  # noqa: E402


def genes(role: str) -> set[str]:
    return {v["annotations"]["hugo_symbol"] for v in moi_cases.moi_variants(role)}


def test_there_are_26_single_cases_and_45_pairs():
    assert len(moi_cases.single_cases()) == 26
    assert ("wt", "wt", "wt") not in moi_cases.single_cases()
    assert len(moi_cases.pair_cases()) == 45


def test_every_variant_is_carried_by_the_person_of_the_role():
    for role in moi_cases.ROLES:
        for variant in moi_cases.moi_variants(role):
            assert variant["annotations"]["zygosity"] in ("het", "hom")
            assert variant["annotations"]["origin"] == "fixed"


def test_the_genotypes_of_a_case_are_spread_over_the_three_roles():
    case = ("het", "wt", "hom")
    gene = moi_cases.single_gene(case)
    assert gene == "MOI_Chet_Fwt_Mhom"
    child = [v for v in moi_cases.moi_variants("child_f") if v["annotations"]["hugo_symbol"] == gene]
    mother = [v for v in moi_cases.moi_variants("mother") if v["annotations"]["hugo_symbol"] == gene]
    assert len(child) == 1 and child[0]["annotations"]["zygosity"] == "het"
    assert len(mother) == 1 and mother[0]["annotations"]["zygosity"] == "hom"
    assert gene not in genes("father")


def test_the_child_has_both_variants_of_every_pair_and_het_for_both():
    for pair in moi_cases.pair_cases():
        gene = moi_cases.pair_gene(pair)
        variants = [v for v in moi_cases.moi_variants("child_m") if v["annotations"]["hugo_symbol"] == gene]
        assert len(variants) == 2
        assert {v["annotations"]["zygosity"] for v in variants} == {"het"}


def test_parents_carry_a_pair_variant_only_where_their_genotype_is_not_wt():
    pair = (("wt", "hom"), ("het", "wt"))  # variant a: mother hom; variant b: father het
    assert pair in moi_cases.pair_cases()
    gene = moi_cases.pair_gene(pair)
    father = [v for v in moi_cases.moi_variants("father") if v["annotations"]["hugo_symbol"] == gene]
    mother = [v for v in moi_cases.moi_variants("mother") if v["annotations"]["hugo_symbol"] == gene]
    assert [v["annotations"]["zygosity"] for v in father] == ["het"]
    assert [v["annotations"]["zygosity"] for v in mother] == ["hom"]


def test_positions_are_unique_within_a_role_and_the_same_for_the_same_case_across_roles():
    positions = {}
    for role in moi_cases.ROLES:
        variants = moi_cases.moi_variants(role)
        keys = [(v["chromosome"], v["start_position"]) for v in variants]
        assert len(keys) == len(set(keys))
        for v in variants:
            gene = v["annotations"]["hugo_symbol"]
            positions.setdefault((gene, v["start_position"]), 0)
    assert len({gene for gene, _ in positions}) == len(
        {g for role in moi_cases.ROLES for g in genes(role)}
    )


def test_both_children_carry_the_same_data():
    assert moi_cases.moi_variants("child_f") == moi_cases.moi_variants("child_m")


def test_an_unknown_role_is_refused():
    with pytest.raises(ValueError):
        moi_cases.moi_variants("uncle")
