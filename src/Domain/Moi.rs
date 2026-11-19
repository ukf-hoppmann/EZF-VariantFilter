/// Pure Mode-of-Inheritance (MOI) classification rules (`TASK-009`).
///
/// This module has no knowledge of the REST contract, the session cache, or I/O — only
/// other `Domain` data types (`Zygosity`, `SimpleVariantRecord`/`Chromosome`) plus `std`. It
/// implements the "Complex MOI filter" and "MOI test matrix" sections of
/// `docs/development/interfaces/filter-contract.md`.
///
/// # Building blocks
///
/// - [`SnvKey`] + [`snv_matches`]: the four-field SNV identity used for matching a variant
///   across patients (chromosome, position, reference allele, alternate allele).
/// - [`ZygosityCall`] + [`classify_presence`]: turns "does patient X carry this SNV, and how"
///   into one of `Wt` (absent — the data model stores variants, not wild types, so absence
///   means wild type), `Het`, `Hom` (LOH normalizes to `Hom`), or `Indeterminate` (`unk`,
///   ignored as a fallback and never a positive match, per the contract).
/// - [`FamilyEvidence`] + [`dom_outcome`]/[`rec_outcome`]: Index-only/Duo/Trio evaluation for
///   `DOM`/`REC`, including the `paternalDiseaseKnown`/`maternalDiseaseKnown` truth table.
/// - [`comp_het_pair_outcome`]: the `COMP_HET` evaluation of one pair of components for any family
///   shape. It uses [`comp_het_duo_outcome`]/[`comp_het_trio_outcome`] and, for both, the one
///   known-disease rule [`comp_het_disease_known_satisfied`]. It works on prepared
///   [`FamilyEvidence`] of the two components. Gene grouping and the one-time lookup of each
///   variant's evidence are not MOI rules and stay in `Application/filter_engine/complex.rs`.
/// - [`GeneMoiStatus`]/[`gene_moi_status`]/[`apply_gene_moi_gate`]: the "Gene-MOI and Stringent"
///   section — a deliberately prepared checker that always returns `NotKnown` until a validated
///   gene-MOI source is connected (`STORY-003`), plus the `stringent` gate applied on top of
///   an already-accepted zygosity/family match.
///
/// # Documented interpretation choices
///
/// The contract's truth tables describe representative rows, not every cell. Where a case is
/// left implicit, this module resolves it conservatively and says so at the call site:
/// - `Indeterminate` (`unk`) evidence for any parent never yields a positive match — it is
///   treated the same as "cannot decide", not as `Wt` and not as a carrier.
/// - A `DOM` trio where both parents carry the variant is treated as `Parental` (the table only
///   states "exactly one carries"; the dominant condition is still satisfied when both do).
/// - `Hom`/`Loh` are always equivalent for zygosity purposes (LOH normalizes to `HOM`).
use crate::Domain::Annotation::Zygosity;
use crate::Domain::RawData::{ Chromosome, SimpleVariantRecord };

/// The four-field identity two SNVs are compared by (chromosome, position, reference allele,
/// alternate allele). CNV matching is out of scope.
///
/// The alleles are borrowed from the variant record, so building a key copies nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SnvKey<'a> {
    pub chromosome: Chromosome,
    pub position: i64,
    pub reference_allele: &'a str,
    pub alt_allele: &'a str,
}

impl<'a> SnvKey<'a> {
    pub fn from_variant(variant: &'a SimpleVariantRecord) -> Self {
        Self {
            chromosome: variant.chromosome,
            position: variant.start_position,
            reference_allele: &variant.reference_allele,
            alt_allele: &variant.alt_allele,
        }
    }
}

/// Two SNVs match only when chromosome, position, reference allele, and alternate allele are
/// equal.
pub fn snv_matches(a: &SimpleVariantRecord, b: &SimpleVariantRecord) -> bool {
    SnvKey::from_variant(a) == SnvKey::from_variant(b)
}

/// The effective zygosity of one SNV in one patient, for MOI purposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZygosityCall {
    /// No matching SNV was found for this patient. The data model stores variants, not wild
    /// types, so absence is treated as wild type.
    Wt,
    Het,
    /// Covers both `Hom` and `Loh` — LOH is treated as homozygous for this filter.
    Hom,
    /// The matching SNV exists but its zygosity annotation is `unk`. Ignored as a fallback
    /// case; never produces a positive MOI match.
    Indeterminate,
}

/// Classifies a patient's zygosity for one SNV. `None` means no matching occurrence was found
/// for that patient (wild type); `Some(zygosity)` is the annotation on the matching occurrence.
pub fn classify_presence(zygosity: Option<Zygosity>) -> ZygosityCall {
    match zygosity {
        None => ZygosityCall::Wt,
        Some(Zygosity::Het) => ZygosityCall::Het,
        Some(Zygosity::Hom) | Some(Zygosity::Loh) => ZygosityCall::Hom,
        Some(Zygosity::Unk) => ZygosityCall::Indeterminate,
    }
}

fn carries(call: ZygosityCall) -> bool {
    matches!(call, ZygosityCall::Het | ZygosityCall::Hom)
}

/// Zygosity evidence for one candidate SNV across Index-only/Duo/Trio: `father`/`mother` are
/// `None` when that parent was not selected (Index-only: both `None`; Duo: exactly one `Some`;
/// Trio: both `Some`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamilyEvidence {
    pub index: ZygosityCall,
    pub father: Option<ZygosityCall>,
    pub mother: Option<ZygosityCall>,
}

/// The classification of an accepted MOI match. `IndexCondition` is the Index-only case: no
/// parent evidence exists, only the index zygosity condition was evaluated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoiOutcome {
    IndexCondition,
    Parental,
    DeNovo,
}

/// The complex-filter options that gate a candidate beyond raw zygosity evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MoiOptions {
    pub check_for_denovo: bool,
    pub paternal_disease_known: bool,
    pub maternal_disease_known: bool,
}

/// `DOM` starts from an index heterozygous variant.
pub fn dom_outcome(evidence: &FamilyEvidence, options: &MoiOptions) -> Option<MoiOutcome> {
    if evidence.index != ZygosityCall::Het {
        return None;
    }
    match (evidence.father, evidence.mother) {
        (None, None) => Some(MoiOutcome::IndexCondition),
        (Some(father), None) => dom_duo(father, true, options),
        (None, Some(mother)) => dom_duo(mother, false, options),
        (Some(father), Some(mother)) => dom_trio(father, mother, options),
    }
}

fn dom_duo(parent: ZygosityCall, parent_is_father: bool, options: &MoiOptions) -> Option<MoiOutcome> {
    let disease_known = if parent_is_father {
        options.paternal_disease_known
    } else {
        options.maternal_disease_known
    };
    match parent {
        ZygosityCall::Indeterminate => None,
        // The known-disease dominant parent must carry the SNV as HET specifically.
        ZygosityCall::Hom if disease_known => None,
        ZygosityCall::Het | ZygosityCall::Hom => Some(MoiOutcome::Parental),
        ZygosityCall::Wt => {
            if disease_known || !options.check_for_denovo {
                None
            } else {
                Some(MoiOutcome::DeNovo)
            }
        }
    }
}

fn dom_trio(father: ZygosityCall, mother: ZygosityCall, options: &MoiOptions) -> Option<MoiOutcome> {
    if father == ZygosityCall::Indeterminate || mother == ZygosityCall::Indeterminate {
        return None;
    }

    // Both known-disease flags together are invalid for DOM (contract: "Both known-disease
    // flags are invalid for DOM and REC").
    if options.paternal_disease_known && options.maternal_disease_known {
        return None;
    }
    if options.paternal_disease_known || options.maternal_disease_known {
        let (required, other) = if options.paternal_disease_known {
            (father, mother)
        } else {
            (mother, father)
        };
        return if required == ZygosityCall::Het && other == ZygosityCall::Wt {
            Some(MoiOutcome::Parental)
        } else {
            None
        };
    }

    match (carries(father), carries(mother)) {
        (false, false) => {
            if options.check_for_denovo { Some(MoiOutcome::DeNovo) } else { None }
        }
        _ => Some(MoiOutcome::Parental),
    }
}

/// `REC` starts from an index homozygous variant (LOH counts as homozygous).
pub fn rec_outcome(evidence: &FamilyEvidence, options: &MoiOptions) -> Option<MoiOutcome> {
    if evidence.index != ZygosityCall::Hom {
        return None;
    }
    match (evidence.father, evidence.mother) {
        (None, None) => Some(MoiOutcome::IndexCondition),
        (Some(father), None) => rec_duo(father, true, options),
        (None, Some(mother)) => rec_duo(mother, false, options),
        (Some(father), Some(mother)) => rec_trio(father, mother, options),
    }
}

fn rec_duo(parent: ZygosityCall, parent_is_father: bool, options: &MoiOptions) -> Option<MoiOutcome> {
    let disease_known = if parent_is_father {
        options.paternal_disease_known
    } else {
        options.maternal_disease_known
    };
    match parent {
        ZygosityCall::Indeterminate => None,
        // The known-disease recessive parent must be HOM; HET is not sufficient.
        ZygosityCall::Het if disease_known => None,
        ZygosityCall::Het | ZygosityCall::Hom => Some(MoiOutcome::Parental),
        ZygosityCall::Wt => {
            if disease_known || !options.check_for_denovo {
                None
            } else {
                Some(MoiOutcome::DeNovo)
            }
        }
    }
}

fn rec_trio(father: ZygosityCall, mother: ZygosityCall, options: &MoiOptions) -> Option<MoiOutcome> {
    if father == ZygosityCall::Indeterminate || mother == ZygosityCall::Indeterminate {
        return None;
    }

    if options.paternal_disease_known && options.maternal_disease_known {
        return None;
    }
    if options.paternal_disease_known || options.maternal_disease_known {
        let (required, other) = if options.paternal_disease_known {
            (father, mother)
        } else {
            (mother, father)
        };
        // The affected parent must be HOM; the other may be HET but must not be HOM.
        return if required == ZygosityCall::Hom && other != ZygosityCall::Hom {
            Some(MoiOutcome::Parental)
        } else {
            None
        };
    }

    match (carries(father), carries(mother)) {
        (true, true) => Some(MoiOutcome::Parental),
        _ => {
            if options.check_for_denovo { Some(MoiOutcome::DeNovo) } else { None }
        }
    }
}

/// `COMP_HET` requires two distinct heterozygous index variants in the same gene; gene grouping
/// happens in `Application/filter_engine/complex.rs`. Index-only just needs that condition.
pub fn comp_het_index_only_outcome() -> MoiOutcome {
    MoiOutcome::IndexCondition
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ComponentEvidence {
    Sourced,
    DeNovoCandidate,
    Indeterminate,
}

fn duo_component_evidence(parent: ZygosityCall) -> ComponentEvidence {
    match parent {
        ZygosityCall::Het | ZygosityCall::Hom => ComponentEvidence::Sourced,
        ZygosityCall::Wt => ComponentEvidence::DeNovoCandidate,
        ZygosityCall::Indeterminate => ComponentEvidence::Indeterminate,
    }
}

/// Duo `COMP_HET`: each of the two heterozygous index components is independently HET/HOM or
/// WT in the selected parent. A pair with both components inherited is `Parental`; a pair with
/// at least one de-novo component is `DeNovo` (gated by `check_for_denovo`); an indeterminate
/// component (parent zygosity `unk`) always rejects the pair.
pub fn comp_het_duo_outcome(
    component_a_parent: ZygosityCall,
    component_b_parent: ZygosityCall,
    options: &MoiOptions
) -> Option<MoiOutcome> {
    let a = duo_component_evidence(component_a_parent);
    let b = duo_component_evidence(component_b_parent);
    if a == ComponentEvidence::Indeterminate || b == ComponentEvidence::Indeterminate {
        return None;
    }
    let any_de_novo =
        a == ComponentEvidence::DeNovoCandidate || b == ComponentEvidence::DeNovoCandidate;
    if any_de_novo {
        if options.check_for_denovo { Some(MoiOutcome::DeNovo) } else { None }
    } else {
        Some(MoiOutcome::Parental)
    }
}

/// Whether either parent is a source of one `COMP_HET` component: "a parent is a source of a
/// component if that parent has the same SNV as HET or HOM." Returns `None` when either
/// parent's zygosity is indeterminate (cannot decide).
fn trio_component_has_source(father: ZygosityCall, mother: ZygosityCall) -> Option<bool> {
    if father == ZygosityCall::Indeterminate || mother == ZygosityCall::Indeterminate {
        return None;
    }
    Some(carries(father) || carries(mother))
}

/// Trio `COMP_HET`: both components sourced by a parent (any of F/F, F/M, M/F, M/M) is fully
/// `Parental`; exactly one component sourced is a mixed inherited/de-novo pair (`DeNovo`,
/// gated); neither sourced is fully `DeNovo` (gated).
pub fn comp_het_trio_outcome(
    component_a: (ZygosityCall, ZygosityCall),
    component_b: (ZygosityCall, ZygosityCall),
    options: &MoiOptions
) -> Option<MoiOutcome> {
    let a_has_source = trio_component_has_source(component_a.0, component_a.1)?;
    let b_has_source = trio_component_has_source(component_b.0, component_b.1)?;

    match (a_has_source, b_has_source) {
        (true, true) => Some(MoiOutcome::Parental),
        _ => {
            if options.check_for_denovo { Some(MoiOutcome::DeNovo) } else { None }
        }
    }
}

/// A component is supplied by the father when the father carries it (HET/HOM) and the mother, if
/// she is part of the family, is wild type for it. In a duo there is no other parent to rule out.
fn supplied_by_father(evidence: &FamilyEvidence) -> bool {
    evidence.father.is_some_and(carries) &&
        evidence.mother.is_none_or(|mother| mother == ZygosityCall::Wt)
}

/// The mirror of [`supplied_by_father`].
fn supplied_by_mother(evidence: &FamilyEvidence) -> bool {
    evidence.mother.is_some_and(carries) &&
        evidence.father.is_none_or(|father| father == ZygosityCall::Wt)
}

/// The `paternalDiseaseKnown`/`maternalDiseaseKnown` constraint for `COMP_HET` (Duo and Trio):
/// each enabled known-disease parent must supply at least one distinct component; in a trio a
/// component used to meet paternal inheritance must be wild type in the mother, and vice versa.
/// Both flags together are only valid when father and mother each supply a different component.
/// A flag of a parent who is not part of the family (Index-only, or the other parent of a duo)
/// is not evaluated. `a` and `b` are the two components' family evidence. Call this in addition
/// to the zygosity/de-novo outcome (see [`comp_het_pair_outcome`]).
pub fn comp_het_disease_known_satisfied(
    a: &FamilyEvidence,
    b: &FamilyEvidence,
    options: &MoiOptions
) -> bool {
    let paternal = options.paternal_disease_known && a.father.is_some();
    let maternal = options.maternal_disease_known && a.mother.is_some();
    match (paternal, maternal) {
        (false, false) => true,
        (true, false) => supplied_by_father(a) || supplied_by_father(b),
        (false, true) => supplied_by_mother(a) || supplied_by_mother(b),
        (true, true) =>
            (supplied_by_father(a) && supplied_by_mother(b)) ||
                (supplied_by_father(b) && supplied_by_mother(a)),
    }
}

/// The `COMP_HET` outcome of one pair of components for any family shape (Index-only, Duo,
/// Trio): the zygosity/de-novo rule of that shape, then the known-disease constraint. `a` and
/// `b` are prepared evidence, so no lookup happens per pair; `index` of the evidence is not
/// read.
pub fn comp_het_pair_outcome(
    a: &FamilyEvidence,
    b: &FamilyEvidence,
    options: &MoiOptions
) -> Option<MoiOutcome> {
    let outcome = match (a.father.zip(b.father), a.mother.zip(b.mother)) {
        (None, None) => {
            return Some(comp_het_index_only_outcome());
        }
        (Some((father_a, father_b)), None) => comp_het_duo_outcome(father_a, father_b, options),
        (None, Some((mother_a, mother_b))) => comp_het_duo_outcome(mother_a, mother_b, options),
        (Some((father_a, father_b)), Some((mother_a, mother_b))) =>
            comp_het_trio_outcome((father_a, mother_a), (father_b, mother_b), options),
    };
    outcome.filter(|_| comp_het_disease_known_satisfied(a, b, options))
}

/// Gene-level MOI knowledge, separate from the zygosity-derived candidate mode evaluated above.
/// `STORY-003` replaces [`gene_moi_status`] with a real, validated source; that later change
/// must not alter this filter contract, so callers only ever see this enum and the gate below.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneMoiStatus {
    NotKnown,
}

/// Deliberately prepared but not yet connected to any gene-MOI source: every gene resolves to
/// `NotKnown` until `STORY-003` lands.
pub fn gene_moi_status(_gene: &str) -> GeneMoiStatus {
    GeneMoiStatus::NotKnown
}

/// Applies the `stringent` option to an already-accepted MOI outcome for one gene. Without
/// `stringent`, `NotKnown` does not remove a candidate. With `stringent`, `NotKnown` removes it
/// from the beginning — which, until a real gene-MOI source exists, means `stringent` rejects
/// every candidate (every gene is `NotKnown`). `outcome` is passed through unchanged (including
/// `None`) when the gate does not apply.
pub fn apply_gene_moi_gate(
    outcome: Option<MoiOutcome>,
    gene: &str,
    stringent: bool
) -> Option<MoiOutcome> {
    let outcome = outcome?;
    if stringent && gene_moi_status(gene) == GeneMoiStatus::NotKnown {
        return None;
    }
    Some(outcome)
}
