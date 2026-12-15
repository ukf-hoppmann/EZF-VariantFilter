"""Fixed variants for the mode-of-inheritance (MOI) tests: one family, split by role.

The family is Father, Mother and a Child. Every combination of the genotypes wt / het / hom of
child, father, and mother is one variant of its own (26 combinations, "all wt" does not exist),
each in a gene of its own whose name shows the case, for example `MOI_Chet_Fwt_Mwt` (child het,
father wt, mother wt). Pairs of variants in one gene cover compound heterozygosity: the child is
het for both variants, the parents have every combination (45 unordered pairs), for example
`MOI_CH_Fhet-Mwt_Fwt-Mhet`.

A role only gets the variants that the person carries (genotype het or hom), because the data
model stores variants and not wild types. Load the role of each patient with
`seed_molgen.py add --piz <PIZ> --fixed moi:<role>`.

The values of all other annotations are the same for every variant and chosen so that no
population, ClinVar, or score filter removes them; only the genotypes differ. The plugin has no
sex-dependent (X-linked) rule, so the roles `child_f` and `child_m` carry the same data; they
exist so that a female and a male child can be told apart by name.
"""

from __future__ import annotations

import hashlib
import itertools
from typing import Any

GENOTYPES = ("wt", "het", "hom")
ROLES = ("father", "mother", "child_f", "child_m")
ORIGIN = "fixed"
CHROMOSOME = "7"
SINGLE_BASE = 1_000_000
PAIR_BASE = 2_000_000
STEP = 1_000

# Which of the genotypes (child, father, mother) a role carries.
ROLE_INDEX = {"child_f": 0, "child_m": 0, "father": 1, "mother": 2}


def single_cases() -> list[tuple[str, str, str]]:
    """All (child, father, mother) genotype combinations in which at least one person carries."""
    return [case for case in itertools.product(GENOTYPES, repeat=3) if any(g != "wt" for g in case)]


def pair_cases() -> list[tuple[tuple[str, str], tuple[str, str]]]:
    """Unordered pairs of (father, mother) genotypes for the two variants of a compound-het gene."""
    combinations = list(itertools.product(GENOTYPES, repeat=2))
    return [(a, b) for index, a in enumerate(combinations) for b in combinations[index:]]


def single_gene(case: tuple[str, str, str]) -> str:
    child, father, mother = case
    return f"MOI_C{child}_F{father}_M{mother}"


def pair_gene(pair: tuple[tuple[str, str], tuple[str, str]]) -> str:
    (fa, ma), (fb, mb) = pair
    return f"MOI_CH_F{fa}-M{ma}_F{fb}-M{mb}"


def annotations(gene: str, zygosity: str) -> dict[str, Any]:
    """All annotations of one occurrence: the genotype varies, everything else passes filters."""
    digest = int.from_bytes(hashlib.sha256(gene.encode("utf-8")).digest()[:8], "big")
    alt = 60 if zygosity == "hom" else 30
    ref = 0 if zygosity == "hom" else 30
    return {
        "zygosity": zygosity,
        "t_ref_count": ref,
        "t_alt_count": alt,
        "n_ref_count": ref,
        "n_alt_count": alt,
        "hugo_symbol": gene,
        "ensembl_id": f"ENSG{digest % 10**11:011d}",
        "transcript": f"NM_{digest % 10**6:06d}",
        "hgnc_id": f"HGNC:{digest % 50000}",
        "CChange": "c.100A>G",
        "AAChange": "p.Lys34Arg",
        "is_tumorsuppressor": False,
        "is_oncogene": False,
        "is_hotspot": False,
        "is_flag": False,
        "sequence_ontology": "missense_variant",
        "is_gene_positive_list": True,
        "localization": "coding-region",
        "gnomad_af": 1e-05,
        "gnomad_af_popmax": 1e-05,
        "gnomad_hom_count": 0,
        "clinvar_significance": "Likely_pathogenic",
        "clinvar_review_status": "criteria_provided,_single_submitter",
        "omim_inheritance": "AD",
        "omim_phenotype": "MOI test disorder",
        "acmg_class": 4,
        "cadd_phred": 30.0,
        "revel": 0.9,
        "spliceai_max": 0.01,
        "gene_pli": 0.99,
        "gene_loeuf": 0.2,
        "internal_count": 0,
        "origin": ORIGIN,
    }


def _variant(position: int, gene: str, zygosity: str) -> dict[str, Any]:
    return {
        "reference_allele": "A",
        "alt_allele": "G",
        "chromosome": CHROMOSOME,
        "start_position": position,
        "end_position": position,
        "variant_type": "germline",
        "annotations": annotations(gene, zygosity),
    }


def moi_variants(role: str) -> list[dict[str, Any]]:
    """The variants of one role of the MOI family, in a fixed order."""
    if role not in ROLE_INDEX:
        raise ValueError(f"unknown MOI role {role!r}; use one of {', '.join(ROLES)}")
    index = ROLE_INDEX[role]
    variants: list[dict[str, Any]] = []
    for number, case in enumerate(single_cases()):
        if case[index] != "wt":
            variants.append(_variant(SINGLE_BASE + number * STEP, single_gene(case), case[index]))
    for number, pair in enumerate(pair_cases()):
        gene = pair_gene(pair)
        for part, parents in enumerate(pair):
            genotype = "het" if role.startswith("child") else parents[0 if role == "father" else 1]
            if genotype != "wt":
                variants.append(_variant(PAIR_BASE + number * STEP + part * 100, gene, genotype))
    return variants
