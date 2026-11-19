//! Mode-of-inheritance rules in `Domain::Moi`.
use VariantFilter::Domain::Annotation::Zygosity;
use VariantFilter::Domain::Moi::*;
use VariantFilter::Domain::Moi::ZygosityCall::{ Het, Hom, Indeterminate, Wt };


fn options(check_for_denovo: bool) -> MoiOptions {
    MoiOptions {
        check_for_denovo,
        paternal_disease_known: false,
        maternal_disease_known: false,
    }
}

fn evidence(index: ZygosityCall, father: Option<ZygosityCall>, mother: Option<ZygosityCall>) -> FamilyEvidence {
    FamilyEvidence { index, father, mother }
}

// ---- classify_presence / snv_matches ----

#[test]
fn classifies_zygosity_including_loh_and_unk() {
    assert_eq!(classify_presence(None), Wt);
    assert_eq!(classify_presence(Some(Zygosity::Het)), Het);
    assert_eq!(classify_presence(Some(Zygosity::Hom)), Hom);
    assert_eq!(classify_presence(Some(Zygosity::Loh)), Hom);
    assert_eq!(classify_presence(Some(Zygosity::Unk)), Indeterminate);
}

// ---- DOM ----

#[test]
fn dom_index_only_matches_on_het_index_alone() {
    assert_eq!(
        dom_outcome(&evidence(Het, None, None), &options(false)),
        Some(MoiOutcome::IndexCondition)
    );
}

#[test]
fn dom_requires_het_index() {
    assert_eq!(dom_outcome(&evidence(Hom, None, None), &options(false)), None);
    assert_eq!(dom_outcome(&evidence(Wt, None, None), &options(false)), None);
    assert_eq!(dom_outcome(&evidence(Indeterminate, None, None), &options(false)), None);
}

#[test]
fn dom_duo_parent_carrier_is_parental() {
    assert_eq!(
        dom_outcome(&evidence(Het, Some(Het), None), &options(false)),
        Some(MoiOutcome::Parental)
    );
    assert_eq!(
        dom_outcome(&evidence(Het, None, Some(Hom)), &options(false)),
        Some(MoiOutcome::Parental)
    );
}

#[test]
fn dom_duo_wt_parent_is_de_novo_only_when_flag_set() {
    assert_eq!(dom_outcome(&evidence(Het, Some(Wt), None), &options(false)), None);
    assert_eq!(
        dom_outcome(&evidence(Het, Some(Wt), None), &options(true)),
        Some(MoiOutcome::DeNovo)
    );
}

#[test]
fn dom_duo_indeterminate_parent_never_matches() {
    assert_eq!(dom_outcome(&evidence(Het, Some(Indeterminate), None), &options(true)), None);
}

#[test]
fn dom_trio_exactly_one_parental_carrier_is_parental() {
    assert_eq!(
        dom_outcome(&evidence(Het, Some(Het), Some(Wt)), &options(false)),
        Some(MoiOutcome::Parental)
    );
}

#[test]
fn dom_trio_both_wt_is_de_novo_gated_by_flag() {
    assert_eq!(dom_outcome(&evidence(Het, Some(Wt), Some(Wt)), &options(false)), None);
    assert_eq!(
        dom_outcome(&evidence(Het, Some(Wt), Some(Wt)), &options(true)),
        Some(MoiOutcome::DeNovo)
    );
}

#[test]
fn dom_paternal_disease_known_requires_het_father_and_wt_mother() {
    let mut opts = options(false);
    opts.paternal_disease_known = true;
    assert_eq!(
        dom_outcome(&evidence(Het, Some(Het), Some(Wt)), &opts),
        Some(MoiOutcome::Parental)
    );
    assert_eq!(dom_outcome(&evidence(Het, Some(Hom), Some(Wt)), &opts), None);
    assert_eq!(dom_outcome(&evidence(Het, Some(Het), Some(Het)), &opts), None);
}

#[test]
fn dom_both_disease_known_flags_are_invalid() {
    let mut opts = options(false);
    opts.paternal_disease_known = true;
    opts.maternal_disease_known = true;
    assert_eq!(dom_outcome(&evidence(Het, Some(Het), Some(Wt)), &opts), None);
}

// ---- REC ----

#[test]
fn rec_index_only_matches_on_hom_index_alone() {
    assert_eq!(
        rec_outcome(&evidence(Hom, None, None), &options(false)),
        Some(MoiOutcome::IndexCondition)
    );
}

#[test]
fn rec_requires_hom_index() {
    assert_eq!(rec_outcome(&evidence(Het, None, None), &options(false)), None);
}

#[test]
fn rec_trio_both_carriers_is_full_parental() {
    assert_eq!(
        rec_outcome(&evidence(Hom, Some(Het), Some(Het)), &options(false)),
        Some(MoiOutcome::Parental)
    );
}

#[test]
fn rec_trio_exactly_one_carrier_is_de_novo_contribution_gated() {
    assert_eq!(rec_outcome(&evidence(Hom, Some(Het), Some(Wt)), &options(false)), None);
    assert_eq!(
        rec_outcome(&evidence(Hom, Some(Het), Some(Wt)), &options(true)),
        Some(MoiOutcome::DeNovo)
    );
}

#[test]
fn rec_maternal_disease_known_requires_hom_mother_and_non_hom_father() {
    let mut opts = options(false);
    opts.maternal_disease_known = true;
    assert_eq!(
        rec_outcome(&evidence(Hom, Some(Het), Some(Hom)), &opts),
        Some(MoiOutcome::Parental)
    );
    assert_eq!(rec_outcome(&evidence(Hom, Some(Hom), Some(Hom)), &opts), None);
    assert_eq!(rec_outcome(&evidence(Hom, Some(Het), Some(Het)), &opts), None);
}

// ---- COMP_HET ----

#[test]
fn comp_het_duo_both_inherited_is_parental() {
    assert_eq!(comp_het_duo_outcome(Het, Hom, &options(false)), Some(MoiOutcome::Parental));
}

#[test]
fn comp_het_duo_one_de_novo_component_is_gated_by_flag() {
    assert_eq!(comp_het_duo_outcome(Het, Wt, &options(false)), None);
    assert_eq!(comp_het_duo_outcome(Het, Wt, &options(true)), Some(MoiOutcome::DeNovo));
}

#[test]
fn comp_het_duo_indeterminate_component_never_matches() {
    assert_eq!(comp_het_duo_outcome(Het, Indeterminate, &options(true)), None);
}

#[test]
fn comp_het_trio_both_components_sourced_is_fully_parental() {
    assert_eq!(
        comp_het_trio_outcome((Het, Wt), (Wt, Het), &options(false)),
        Some(MoiOutcome::Parental)
    );
}

#[test]
fn comp_het_trio_one_component_unsourced_is_mixed_and_gated() {
    assert_eq!(comp_het_trio_outcome((Het, Wt), (Wt, Wt), &options(false)), None);
    assert_eq!(
        comp_het_trio_outcome((Het, Wt), (Wt, Wt), &options(true)),
        Some(MoiOutcome::DeNovo)
    );
}

#[test]
fn comp_het_trio_neither_component_sourced_is_de_novo_and_gated() {
    assert_eq!(comp_het_trio_outcome((Wt, Wt), (Wt, Wt), &options(false)), None);
    assert_eq!(
        comp_het_trio_outcome((Wt, Wt), (Wt, Wt), &options(true)),
        Some(MoiOutcome::DeNovo)
    );
}

#[test]
fn comp_het_disease_known_needs_distinct_components_for_both_flags() {
    let mut opts = options(true);
    opts.paternal_disease_known = true;
    opts.maternal_disease_known = true;
    // component_a sourced by father only, component_b sourced by mother only.
    assert!(comp_het_disease_known_satisfied(&trio((Het, Wt)), &trio((Wt, Het)), &opts));
    // Both components sourced by the same parent does not satisfy both flags.
    assert!(!comp_het_disease_known_satisfied(&trio((Het, Wt)), &trio((Het, Wt)), &opts));
}

#[test]
fn comp_het_disease_known_single_flag_needs_one_matching_component() {
    let mut opts = options(true);
    opts.paternal_disease_known = true;
    assert!(comp_het_disease_known_satisfied(&trio((Het, Wt)), &trio((Wt, Het)), &opts));
    assert!(!comp_het_disease_known_satisfied(&trio((Wt, Het)), &trio((Wt, Het)), &opts));
}

/// A component's evidence in a trio: `(father, mother)`.
fn trio(parents: (ZygosityCall, ZygosityCall)) -> FamilyEvidence {
    evidence(Het, Some(parents.0), Some(parents.1))
}

#[test]
fn comp_het_duo_known_flag_needs_the_parent_to_carry_a_component() {
    let mut opts = options(true);
    opts.paternal_disease_known = true;
    let father = |zygosity| evidence(Het, Some(zygosity), None);
    assert!(!comp_het_disease_known_satisfied(&father(Wt), &father(Wt), &opts));
    assert!(comp_het_disease_known_satisfied(&father(Het), &father(Wt), &opts));
    assert!(comp_het_disease_known_satisfied(&father(Wt), &father(Hom), &opts));
    assert_eq!(comp_het_pair_outcome(&father(Wt), &father(Wt), &opts), None);
}

#[test]
fn comp_het_known_flag_of_an_absent_parent_is_not_evaluated() {
    let mut opts = options(true);
    opts.maternal_disease_known = true;
    let father = |zygosity| evidence(Het, Some(zygosity), None);
    assert!(comp_het_disease_known_satisfied(&father(Wt), &father(Wt), &opts));
    let index_only = evidence(Het, None, None);
    assert_eq!(
        comp_het_pair_outcome(&index_only, &index_only, &opts),
        Some(MoiOutcome::IndexCondition)
    );
}

// ---- Gene-MOI / Stringent ----

#[test]
fn gene_moi_status_is_always_not_known() {
    assert_eq!(gene_moi_status("BRCA1"), GeneMoiStatus::NotKnown);
}

#[test]
fn without_stringent_a_match_survives_not_known_gene_moi() {
    assert_eq!(
        apply_gene_moi_gate(Some(MoiOutcome::Parental), "BRCA1", false),
        Some(MoiOutcome::Parental)
    );
}

#[test]
fn with_stringent_a_match_is_rejected_by_not_known_gene_moi() {
    assert_eq!(apply_gene_moi_gate(Some(MoiOutcome::Parental), "BRCA1", true), None);
}

#[test]
fn stringent_gate_passes_through_an_already_absent_match() {
    assert_eq!(apply_gene_moi_gate(None, "BRCA1", true), None);
    assert_eq!(apply_gene_moi_gate(None, "BRCA1", false), None);
}
