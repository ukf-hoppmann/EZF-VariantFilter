import importlib.util
import json
import sys
from pathlib import Path

import pytest  # type: ignore

FIXTURE_DIRECTORY = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(FIXTURE_DIRECTORY))

import generate_molgen_fixtures as generator  # noqa: E402


def variants_of(document: dict) -> list[dict]:
    return [v for caller in document["analysis"]["callers"] for v in caller["simple_variants"]]


def test_base_fixtures_carry_the_extended_annotations_and_origin_fixed():
    for name in generator.BASE_FIXTURES:
        document = json.loads((FIXTURE_DIRECTORY / name).read_text(encoding="utf-8"))
        for variant in variants_of(document):
            annotations = variant["annotations"]
            # Values every variant has; OMIM, ClinVar, and REVEL are missing on purpose for some.
            for required in ("gnomad_af", "gnomad_af_popmax", "gnomad_hom_count", "acmg_class",
                             "cadd_phred", "spliceai_max", "gene_pli", "gene_loeuf", "internal_count"):
                assert required in annotations, f"{name}: {required}"
            assert annotations["origin"] == "fixed"


def test_enrich_does_not_change_present_annotations_and_is_repeatable():
    variant = {
        "chromosome": "1", "start_position": 5, "reference_allele": "A", "alt_allele": "C",
        "annotations": {"hugo_symbol": "TP53", "sequence_ontology": "missense_variant", "gnomad_af": 0.123},
    }
    assert generator.enrich_variant(1, variant) > 0
    assert variant["annotations"]["gnomad_af"] == 0.123
    assert generator.enrich_variant(1, variant) == 0


def random_occurrences(count: int, seed: int = 1) -> list[dict]:
    rng = generator.stable_random(seed, "test")
    used: set[str] = set()
    result = []
    for _ in range(count):
        variant = generator.random_variant(rng, used, [], 0.0)
        variant["annotations"] = generator.occurrence_annotations(
            generator.stable_random(seed, "occ", generator.variant_key(variant)), seed, variant
        )
        result.append(variant)
    return result


def test_value_ranges_and_enums_of_the_extended_annotations():
    seen_acmg = set()
    for variant in random_occurrences(2000):
        a = variant["annotations"]
        assert a["origin"] == "random"
        assert 0.0 <= a["gnomad_af"] <= a["gnomad_af_popmax"] <= 1.0
        assert a["gnomad_hom_count"] >= 0 and a["internal_count"] >= 0
        assert 0.0 <= a["cadd_phred"] <= 99 and 0.0 <= a["spliceai_max"] <= 1.0
        assert 0.0 <= a["gene_pli"] <= 1.0 and a["gene_loeuf"] > 0
        assert a["acmg_class"] in (1, 2, 3, 4, 5)
        if "revel" in a:
            assert 0.0 <= a["revel"] <= 1.0
        if "clinvar_significance" in a:
            assert a["clinvar_significance"] in generator.CLINVAR_SIGNIFICANCE
            assert a["clinvar_review_status"] in generator.CLINVAR_REVIEW
        if "omim_inheritance" in a:
            assert a["omim_inheritance"] in generator.OMIM_INHERITANCE
            assert a["omim_phenotype"]
        seen_acmg.add(a["acmg_class"])
    assert seen_acmg == {1, 2, 3, 4, 5}


def test_the_same_seed_gives_the_same_values():
    assert random_occurrences(200) == random_occurrences(200)
    assert random_occurrences(200) != random_occurrences(200, seed=2)


def test_variant_level_values_do_not_depend_on_the_patient():
    a = generator.variant_annotations(1, "7:100:A>G", "missense_variant")
    assert a == generator.variant_annotations(1, "7:100:A>G", "missense_variant")
    assert generator.gene_annotations(1, "BRCA1") == generator.gene_annotations(1, "BRCA1")


def test_uuid_text_depends_only_on_its_parts():
    assert generator.uuid_text("a", 1) == generator.uuid_text("a", 1)
    assert generator.uuid_text("a", 1) != generator.uuid_text("a", 2)
