import importlib.util
import json
from pathlib import Path

import pytest  # type: ignore

FIXTURE_DIRECTORY = Path(__file__).resolve().parents[1]


def load_module(name: str, file_name: str):
    spec = importlib.util.spec_from_file_location(name, FIXTURE_DIRECTORY / file_name)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@pytest.fixture(scope="module")
def generator():
    return load_module("molgen_generator", "generate_molgen_fixtures.py")


@pytest.fixture(scope="module")
def uploader():
    return load_module("molgen_uploader", "upload_test_fixtures.py")


def generate(generator, output: Path, *extra: str) -> list[Path]:
    generator.main(["bulk", "--output", str(output), *extra])
    return sorted(output.glob("*.json"))


def variants_of(document: dict) -> list[dict]:
    return [v for caller in document["analysis"]["callers"] for v in caller["simple_variants"]]


def test_base_fixtures_carry_all_extended_annotations_that_apply(generator):
    for name in generator.BASE_FIXTURES:
        document = json.loads((FIXTURE_DIRECTORY / name).read_text(encoding="utf-8"))
        for variant in variants_of(document):
            annotations = variant["annotations"]
            # Values every variant has; OMIM, ClinVar, and REVEL are missing on purpose for some.
            for required in ("gnomad_af", "gnomad_af_popmax", "gnomad_hom_count", "acmg_class",
                             "cadd_phred", "spliceai_max", "gene_pli", "gene_loeuf", "internal_count"):
                assert required in annotations, f"{name}: {required}"


def test_enrich_does_not_change_present_annotations_and_is_repeatable(generator):
    variant = {
        "chromosome": "1", "start_position": 5, "reference_allele": "A", "alt_allele": "C",
        "annotations": {"hugo_symbol": "TP53", "sequence_ontology": "missense_variant", "gnomad_af": 0.123},
    }
    assert generator.enrich_variant(1, variant) > 0
    assert variant["annotations"]["gnomad_af"] == 0.123
    assert generator.enrich_variant(1, variant) == 0


def test_value_ranges_and_enums_of_the_extended_annotations(generator, tmp_path):
    files = generate(generator, tmp_path, "--patients", "1", "--variants", "2000", "--shared-pool", "50")
    seen_acmg = set()
    for variant in variants_of(json.loads(files[0].read_text(encoding="utf-8"))):
        a = variant["annotations"]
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


def test_bulk_files_pass_the_uploader_validation(generator, uploader, tmp_path):
    files = generate(generator, tmp_path, "--patients", "2", "--variants", "300", "--extra-existing", "50")
    assert len(files) == 2 + 3  # fixtures 01 and 03 are the same patient
    for path in files:
        uploader.validate_fixture_document(json.loads(path.read_text(encoding="utf-8")), path)


def test_the_same_seed_gives_the_same_files(generator, tmp_path):
    first = generate(generator, tmp_path / "a", "--patients", "1", "--variants", "200")
    second = generate(generator, tmp_path / "b", "--patients", "1", "--variants", "200")
    assert first[0].read_bytes() == second[0].read_bytes()


def test_extra_analyses_use_existing_patients_and_new_files(generator, tmp_path):
    files = generate(generator, tmp_path, "--patients", "0", "--variants", "1", "--extra-existing", "20")
    existing_pizs = {
        json.loads((FIXTURE_DIRECTORY / name).read_text(encoding="utf-8"))["piz"]
        for name in generator.BASE_FIXTURES
    }
    base_paths = {
        json.loads((FIXTURE_DIRECTORY / name).read_text(encoding="utf-8"))["analysis"]["file"]["path"]
        for name in generator.BASE_FIXTURES
    }
    assert files
    for path in files:
        document = json.loads(path.read_text(encoding="utf-8"))
        assert document["piz"] in existing_pizs
        assert document["analysis"]["file"]["path"] not in base_paths
        assert len(variants_of(document)) == 20


def test_variant_level_values_are_the_same_in_every_patient(generator, tmp_path):
    files = generate(generator, tmp_path, "--patients", "3", "--variants", "400",
                     "--shared-pool", "100", "--shared-fraction", "0.9")
    per_variant: dict[str, set] = {}
    for path in files:
        for variant in variants_of(json.loads(path.read_text(encoding="utf-8"))):
            a = variant["annotations"]
            seen = (a["gnomad_af"], a.get("clinvar_significance"), a["acmg_class"], a["hugo_symbol"], a["cadd_phred"])
            per_variant.setdefault(generator.variant_key(variant), set()).add(seen)
    shared = [values for values in per_variant.values()]
    assert any(len(values) >= 1 for values in shared)
    assert all(len(values) == 1 for values in shared)
    assert len(per_variant) < 3 * 400  # variants really are shared
