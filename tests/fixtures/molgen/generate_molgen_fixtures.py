#!/usr/bin/env python3
"""Annotations for the MolgenDB fixtures: values for the filter columns and random variants.

`enrich` adds the extended annotations (gnomAD, ClinVar, OMIM, ACMG, in silico scores, gene
constraint, internal count) and `origin=fixed` to the hand-written fixtures 01-04 in place.
Annotations that are already present are never changed, so the command can be run repeatedly.

The functions of this module are also used by `seed_molgen.py` to draw random variants. All of
them are deterministic: the same seed gives the same values, no real patient data is used.

Annotation values that belong to the variant itself (population frequency, ClinVar, scores) or to
the gene (OMIM, pLI, LOEUF) are derived from the variant or gene, so the same variant has the same
values in every patient. Values of the occurrence (zygosity, read counts) are drawn per occurrence.
Some values are left out on purpose (for example no OMIM entry for many genes, no REVEL for
non-missense variants) so that filters can be tested against missing values.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import random
import sys
import uuid
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
BASE_FIXTURES = (
    "01_single_patient_single_analysis.json",
    "02_second_patient_shared_variants.json",
    "03_first_patient_second_analysis.json",
    "04_multi_caller_analysis.json",
)

# The extended annotation names, in the order they are written.
EXTENDED_ANNOTATIONS = (
    "gnomad_af",
    "gnomad_af_popmax",
    "gnomad_hom_count",
    "clinvar_significance",
    "clinvar_review_status",
    "omim_inheritance",
    "omim_phenotype",
    "acmg_class",
    "cadd_phred",
    "revel",
    "spliceai_max",
    "gene_pli",
    "gene_loeuf",
    "internal_count",
)

# Same value lists as the demo data source (src/Adapters/Reading/Demo.rs).
CLINVAR_SIGNIFICANCE = (
    "Benign",
    "Likely_benign",
    "Uncertain_significance",
    "Likely_pathogenic",
    "Pathogenic",
    "not_provided",
)
CLINVAR_REVIEW = (
    "no_assertion_criteria_provided",
    "criteria_provided,_single_submitter",
    "criteria_provided,_multiple_submitters,_no_conflicts",
    "reviewed_by_expert_panel",
)
OMIM_INHERITANCE = ("AD", "AR", "XL", "XLD", "XLR", "MT")

# Genes of the random fixtures: real symbols, so that the table looks like real data.
GENES = (
    "BRCA1", "BRCA2", "TP53", "CFTR", "MYH7", "SCN1A", "LDLR", "APC", "PTEN", "NF1",
    "COL1A1", "FBN1", "RYR1", "TTN", "MYBPC3", "KCNQ1", "KCNH2", "SCN5A", "PKD1", "PKD2",
    "ATM", "CHEK2", "PALB2", "MLH1", "MSH2", "MSH6", "PMS2", "RB1", "VHL", "RET",
    "MEN1", "NF2", "TSC1", "TSC2", "SMAD4", "STK11", "CDH1", "GBA", "HEXA", "DMD",
    "F8", "F9", "HBB", "PAH", "GALT", "MUTYH", "ABCA4", "USH2A", "OTC", "FMR1",
)
TUMOR_SUPPRESSORS = ("TP53", "BRCA1", "BRCA2", "PTEN", "APC", "RB1", "VHL", "NF1", "NF2")
ONCOGENES = ("RET", "MEN1")
# (sequence ontology term, localization, weight)
CONSEQUENCES = (
    ("missense_variant", "coding-region", 40),
    ("synonymous_variant", "coding-region", 20),
    ("stop_gained", "coding-region", 3),
    ("frameshift_variant", "coding-region", 4),
    ("splice_region_variant", "splicing-region", 4),
    ("splice_donor_variant", "splicing-region", 2),
    ("intron_variant", "intronic", 18),
    ("upstream_gene_variant", "upstream", 5),
    ("downstream_gene_variant", "downstream", 4),
)
CHROMOSOMES = [str(number) for number in range(1, 23)] + ["X", "Y"]
CHROMOSOME_LENGTH = {
    chromosome: 240_000_000 - 8_000_000 * (index % 20)
    for index, chromosome in enumerate(CHROMOSOMES)
}
BASES = "ACGT"


def digest_int(*parts: Any) -> int:
    text = "|".join(str(part) for part in parts)
    return int.from_bytes(hashlib.sha256(text.encode("utf-8")).digest()[:8], "big")


def uuid_text(*parts: Any) -> str:
    """A UUID that depends only on the given parts (same input, same id)."""
    digest = hashlib.sha256("|".join(str(part) for part in parts).encode("utf-8")).digest()
    return str(uuid.UUID(bytes=digest[:16], version=5))


def stable_random(*parts: Any) -> random.Random:
    """A random generator whose seed depends only on the given parts."""
    return random.Random(digest_int(*parts))


def _number(value: float, digits: int = 4) -> float:
    return float(f"{value:.{digits}g}")


def gene_annotations(seed: int, gene: str) -> dict[str, Any]:
    """Values that belong to the gene: OMIM entry and constraint scores."""
    rng = stable_random(seed, "gene", gene)
    constrained = rng.random() < 0.3
    pli = rng.uniform(0.9, 1.0) if constrained else rng.uniform(0.0, 0.5)
    loeuf = rng.uniform(0.1, 0.5) if constrained else rng.uniform(0.6, 1.9)
    values: dict[str, Any] = {
        "gene_pli": _number(pli, 3),
        "gene_loeuf": _number(loeuf, 3),
    }
    if rng.random() < 0.55:
        values["omim_inheritance"] = rng.choice(OMIM_INHERITANCE)
        values["omim_phenotype"] = f"{gene} related disorder {rng.randint(1, 4)}"
    return values


def variant_annotations(seed: int, key: str, consequence: str) -> dict[str, Any]:
    """Values that belong to the variant: frequency, ClinVar, ACMG, in silico scores."""
    rng = stable_random(seed, "variant", key)
    values: dict[str, Any] = {}

    # Population frequency: most variants are rare, some are common, some are not in gnomAD.
    exponent = rng.choice((1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 6))
    af = (1.0 + rng.randint(0, 8)) * 10.0 ** -exponent
    if rng.random() < 0.15:
        af = 0.0
    values["gnomad_af"] = _number(af, 3)
    values["gnomad_af_popmax"] = _number(min(1.0, af * rng.uniform(1.0, 6.0)), 3)
    values["gnomad_hom_count"] = rng.randint(0, 500) if exponent <= 2 else 0

    # ClinVar: only a part of the variants is known there; rare ones are more often pathogenic.
    significance = None
    if rng.random() < 0.35:
        weights = (14, 14, 28, 14, 12, 4) if exponent >= 4 else (50, 25, 18, 3, 1, 3)
        significance = rng.choices(CLINVAR_SIGNIFICANCE, weights=weights)[0]
        values["clinvar_significance"] = significance
        values["clinvar_review_status"] = rng.choices(CLINVAR_REVIEW, weights=(30, 40, 22, 8))[0]

    # In silico scores: every variant gets CADD and SpliceAI, only missense variants get REVEL.
    damaging = consequence in ("stop_gained", "frameshift_variant", "splice_donor_variant")
    missense = consequence == "missense_variant"
    if damaging:
        cadd = rng.uniform(25.0, 45.0)
    elif missense:
        cadd = rng.uniform(0.1, 35.0)
    else:
        cadd = rng.uniform(0.0, 20.0)
    values["cadd_phred"] = _number(cadd, 3)
    if missense:
        values["revel"] = _number(rng.betavariate(1.2, 3.0), 3)
    if consequence.startswith("splice"):
        splice = rng.uniform(0.2, 0.99)
    else:
        splice = rng.betavariate(0.3, 12.0)
    values["spliceai_max"] = _number(splice, 2)

    # ACMG class 1 (benign) to 5 (pathogenic), roughly following ClinVar and the frequency.
    if significance == "Benign" or af > 0.01:
        acmg = rng.choice((1, 1, 2))
    elif significance == "Likely_benign":
        acmg = 2
    elif significance == "Pathogenic":
        acmg = rng.choice((4, 5, 5))
    elif significance == "Likely_pathogenic":
        acmg = 4
    elif damaging:
        acmg = rng.choice((3, 4, 4, 5))
    else:
        acmg = rng.choices((1, 2, 3, 4, 5), weights=(5, 10, 70, 10, 5))[0]
    values["acmg_class"] = acmg

    # Internal frequency: how often the variant appears in the in-house cohort.
    values["internal_count"] = 0 if rng.random() < 0.3 else int(rng.expovariate(1 / 6.0)) + 1
    return values


def extended_annotations(seed: int, key: str, gene: str, consequence: str) -> dict[str, Any]:
    values = {**variant_annotations(seed, key, consequence), **gene_annotations(seed, gene)}
    return {name: values[name] for name in EXTENDED_ANNOTATIONS if name in values}


def variant_key(variant: dict[str, Any]) -> str:
    return "{chromosome}:{start_position}:{reference_allele}>{alt_allele}".format(**variant)


def enrich_variant(seed: int, variant: dict[str, Any]) -> int:
    """Add the missing extended annotations to one variant; return how many were added."""
    annotations = variant["annotations"]
    gene = annotations.get("hugo_symbol", "UNKNOWN")
    consequence = annotations.get("sequence_ontology", "missense_variant")
    added = 0
    values = {**extended_annotations(seed, variant_key(variant), gene, consequence), "origin": "fixed"}
    for name, value in values.items():
        if name not in annotations:
            annotations[name] = value
            added += 1
    return added


def iter_variants(document: dict[str, Any]):
    for caller in document["analysis"]["callers"]:
        yield from caller.get("simple_variants") or []


def command_enrich(arguments: argparse.Namespace) -> int:
    for name in BASE_FIXTURES:
        path = HERE / name
        document = json.loads(path.read_text(encoding="utf-8"))
        added = sum(enrich_variant(arguments.seed, variant) for variant in iter_variants(document))
        if added:
            path.write_text(json.dumps(document, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"{name}: {added} annotations added")
    return 0


def random_variant(
    rng: random.Random,
    used: set[str],
    pool: list[dict[str, Any]],
    shared_fraction: float,
) -> dict[str, Any]:
    """One random variant; some are taken from a pool that is shared by all patients."""
    if pool and rng.random() < shared_fraction:
        shared = rng.choice(pool)
        if variant_key(shared) not in used:
            used.add(variant_key(shared))
            return dict(shared)
    while True:
        chromosome = rng.choice(CHROMOSOMES)
        position = rng.randint(10_000, CHROMOSOME_LENGTH[chromosome])
        reference = rng.choice(BASES)
        alternate = rng.choice([base for base in BASES if base != reference])
        variant = {
            "reference_allele": reference,
            "alt_allele": alternate,
            "chromosome": chromosome,
            "start_position": position,
            "end_position": position,
            "variant_type": "germline",
        }
        key = variant_key(variant)
        if key not in used:
            used.add(key)
            return variant


def occurrence_annotations(rng: random.Random, seed: int, variant: dict[str, Any]) -> dict[str, Any]:
    """The annotations of one occurrence: values of the occurrence plus those of variant and gene."""
    key = variant_key(variant)
    # Gene and consequence belong to the variant, so every patient gets the same ones.
    variant_rng = stable_random(seed, "genechoice", key)
    gene = variant_rng.choice(GENES)
    consequence, localization, _ = variant_rng.choices(
        CONSEQUENCES, weights=[item[2] for item in CONSEQUENCES]
    )[0]
    gene_number = digest_int(gene)

    zygosity = rng.choices(("het", "hom"), weights=(85, 15))[0]
    depth = max(8, int(rng.gauss(70, 25)))
    share = 0.5 if zygosity == "het" else 0.97
    alt = min(depth, int(depth * share * rng.uniform(0.8, 1.0)))
    values: dict[str, Any] = {
        "zygosity": zygosity,
        "t_ref_count": depth - alt,
        "t_alt_count": alt,
        "n_ref_count": depth - alt,
        "n_alt_count": alt,
        "hugo_symbol": gene,
        "ensembl_id": f"ENSG{gene_number % 10**11:011d}",
        "transcript": f"NM_{gene_number % 10**6:06d}",
        "hgnc_id": f"HGNC:{gene_number % 50000}",
        "CChange": f"c.{variant_rng.randint(1, 9000)}{variant['reference_allele']}>{variant['alt_allele']}",
        "AAChange": f"p.Xaa{variant_rng.randint(1, 3000)}Xbb",
        "is_tumorsuppressor": gene in TUMOR_SUPPRESSORS,
        "is_oncogene": gene in ONCOGENES,
        "is_hotspot": variant_rng.random() < 0.03,
        "is_flag": variant_rng.random() < 0.02,
        "sequence_ontology": consequence,
        "is_gene_positive_list": gene in GENES[:20],
        "localization": localization,
    }
    values.update(extended_annotations(seed, key, gene, consequence))
    values["origin"] = "random"
    return values


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)

    enrich = commands.add_parser("enrich", help="add the extended annotations and origin=fixed to fixtures 01-04")
    enrich.add_argument("--seed", type=int, default=1)
    enrich.set_defaults(handler=command_enrich)

    return parser


def main(argv: list[str] | None = None) -> int:
    arguments = build_parser().parse_args(argv)
    return arguments.handler(arguments)


if __name__ == "__main__":
    sys.exit(main())
