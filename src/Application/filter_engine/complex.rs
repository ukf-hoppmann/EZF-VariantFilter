//! The complex (MOI) filters: DOM and REC decide each candidate on its own
//! (`MoiVariantFilter`), COMP_HET needs the whole candidate set (`CompHetFilter`). The
//! inheritance and zygosity rules live in `Domain::Moi`; this file wires them to candidates and
//! to the parents' variants.
use super::filter::{
    Candidate,
    Evaluation,
    FilterContext,
    IFilter,
    SetFilter,
    VariantFilter,
    complexity,
};
use crate::{
    Domain::{
        Moi::{ self, FamilyEvidence, MoiOptions, SnvKey, ZygosityCall, classify_presence },
    },
    Domain::SnvFilter::ComplexFilterParameter,
};
use std::collections::{ BTreeSet, HashMap };
use uuid::Uuid;

/// The annotation names the MOI filters read: the zygosity (index and parents) and the genes.
const MOI_ANNOTATIONS: [&str; 2] = ["zygosity", "hugo_symbol"];

/// One candidate prepared for the COMP_HET pairing.
struct PairCandidate<'a> {
    occurrence_id: Uuid,
    key: SnvKey<'a>,
    zygosity: ZygosityCall,
    genes: Vec<&'a str>,
}

/// Applies the `stringent` gene-MOI gate to a DOM/REC candidate's own genes: without
/// `stringent`, always passes through `outcome.is_some()`. With `stringent`, every one of the
/// candidate's genes must have known gene-MOI evidence (`Moi::gene_moi_status` != `NotKnown`);
/// a candidate with no gene annotation at all is rejected under `stringent` (nothing is known
/// about a gene that cannot even be named).
fn passes_gene_moi_gate(
    genes: &[&str],
    outcome: Option<Moi::MoiOutcome>,
    stringent: bool
) -> bool {
    if outcome.is_none() {
        return false;
    }
    if !stringent {
        return true;
    }
    !genes.is_empty() &&
        genes.iter().all(|gene| Moi::apply_gene_moi_gate(outcome, gene, stringent).is_some())
}

fn zygosity_call_of(candidate: &Candidate<'_>) -> ZygosityCall {
    match candidate.zygosity() {
        Some(zygosity) => classify_presence(Some(zygosity)),
        None => ZygosityCall::Indeterminate,
    }
}

fn moi_options(params: &ComplexFilterParameter) -> MoiOptions {
    MoiOptions {
        check_for_denovo: params.check_for_denovo,
        paternal_disease_known: params.paternal_disease_known,
        maternal_disease_known: params.maternal_disease_known,
    }
}

fn parents_of(father: Option<Uuid>, mother: Option<Uuid>) -> Vec<Uuid> {
    father.into_iter().chain(mother).collect()
}

/// DOM or REC: every candidate is decided on its own, from its own and its parents' zygosity and
/// the gene-MOI gate.
pub struct MoiVariantFilter {
    father: Option<Uuid>,
    mother: Option<Uuid>,
    stringent: bool,
    options: MoiOptions,
    outcome_of: fn(&FamilyEvidence, &MoiOptions) -> Option<Moi::MoiOutcome>,
}

impl MoiVariantFilter {
    pub fn dom(params: &ComplexFilterParameter) -> Self {
        Self::new(params, Moi::dom_outcome)
    }

    pub fn rec(params: &ComplexFilterParameter) -> Self {
        Self::new(params, Moi::rec_outcome)
    }

    fn new(
        params: &ComplexFilterParameter,
        outcome_of: fn(&FamilyEvidence, &MoiOptions) -> Option<Moi::MoiOutcome>
    ) -> Self {
        Self {
            father: params.paternal_uuid,
            mother: params.maternal_uuid,
            stringent: params.stringent,
            options: moi_options(params),
            outcome_of,
        }
    }
}

impl VariantFilter for MoiVariantFilter {
    fn keep(&self, ctx: &FilterContext<'_>, candidate: &Candidate<'_>) -> bool {
        let key = candidate.key();
        let evidence = FamilyEvidence {
            index: zygosity_call_of(candidate),
            father: self.father.map(|parent_id| ctx.parent_zygosity(parent_id, &key)),
            mother: self.mother.map(|parent_id| ctx.parent_zygosity(parent_id, &key)),
        };
        let outcome = (self.outcome_of)(&evidence, &self.options);
        let genes: Vec<&str> = candidate.genes().collect();
        passes_gene_moi_gate(&genes, outcome, self.stringent)
    }
}

impl IFilter for MoiVariantFilter {
    fn complexity(&self) -> u32 {
        complexity::MOI
    }

    fn evaluation(&self) -> Evaluation<'_> {
        Evaluation::PerVariant(self)
    }

    fn required_annotations(&self) -> Vec<&str> {
        MOI_ANNOTATIONS.to_vec()
    }

    fn required_patients(&self) -> Vec<Uuid> {
        parents_of(self.father, self.mother)
    }
}

/// COMP_HET: pairs of distinct heterozygous candidates in the same gene are evaluated together;
/// both candidates of a matching pair are kept.
pub struct CompHetFilter {
    father: Option<Uuid>,
    mother: Option<Uuid>,
    stringent: bool,
    options: MoiOptions,
}

impl CompHetFilter {
    pub fn new(params: &ComplexFilterParameter) -> Self {
        Self {
            father: params.paternal_uuid,
            mother: params.maternal_uuid,
            stringent: params.stringent,
            options: moi_options(params),
        }
    }
}

impl SetFilter for CompHetFilter {
    fn apply<'a>(&self, ctx: &FilterContext<'a>, mut set: Vec<Candidate<'a>>) -> Vec<Candidate<'a>> {
        let candidates: Vec<PairCandidate<'a>> = set
            .iter()
            .map(|candidate| PairCandidate {
                occurrence_id: candidate.occurrence_id,
                key: candidate.key(),
                zygosity: zygosity_call_of(candidate),
                genes: candidate.genes().collect(),
            })
            .collect();
        let kept = self.matching_occurrences(ctx, &candidates);
        set.retain(|candidate| kept.contains(&candidate.occurrence_id));
        set
    }
}

impl CompHetFilter {
    /// Pairs of distinct heterozygous candidates within the same gene; both occurrences of a
    /// matching pair are kept.
    fn matching_occurrences(
        &self,
        ctx: &FilterContext<'_>,
        candidates: &[PairCandidate<'_>]
    ) -> BTreeSet<Uuid> {
        let mut by_gene: HashMap<String, Vec<usize>> = HashMap::new();
        for (index, candidate) in candidates.iter().enumerate() {
            if candidate.zygosity != ZygosityCall::Het {
                continue;
            }
            for gene in &candidate.genes {
                by_gene.entry(gene.to_ascii_uppercase()).or_default().push(index);
            }
        }

        let mut kept = BTreeSet::new();
        for (gene, indices) in &mut by_gene {
            indices.sort_unstable();
            indices.dedup();

            for (position, &first) in indices.iter().enumerate() {
                for &second in &indices[position + 1..] {
                    let a = &candidates[first];
                    let b = &candidates[second];
                    if a.key == b.key {
                        continue;
                    }
                    let outcome = self.pair_outcome(ctx, &a.key, &b.key);
                    if Moi::apply_gene_moi_gate(outcome, gene, self.stringent).is_some() {
                        kept.insert(a.occurrence_id);
                        kept.insert(b.occurrence_id);
                    }
                }
            }
        }
        kept
    }

    fn pair_outcome(
        &self,
        ctx: &FilterContext<'_>,
        a: &SnvKey<'_>,
        b: &SnvKey<'_>
    ) -> Option<Moi::MoiOutcome> {
        match (self.father, self.mother) {
            (None, None) => Some(Moi::comp_het_index_only_outcome()),
            (Some(parent_id), None) | (None, Some(parent_id)) =>
                Moi::comp_het_duo_outcome(
                    ctx.parent_zygosity(parent_id, a),
                    ctx.parent_zygosity(parent_id, b),
                    &self.options
                ),
            (Some(father_id), Some(mother_id)) => {
                let component_a = (
                    ctx.parent_zygosity(father_id, a),
                    ctx.parent_zygosity(mother_id, a),
                );
                let component_b = (
                    ctx.parent_zygosity(father_id, b),
                    ctx.parent_zygosity(mother_id, b),
                );
                Moi::comp_het_trio_outcome(component_a, component_b, &self.options).filter(|_| {
                    Moi::comp_het_disease_known_satisfied(component_a, component_b, &self.options)
                })
            }
        }
    }
}

impl IFilter for CompHetFilter {
    fn complexity(&self) -> u32 {
        complexity::MOI
    }

    fn evaluation(&self) -> Evaluation<'_> {
        Evaluation::WholeSet(self)
    }

    fn required_annotations(&self) -> Vec<&str> {
        MOI_ANNOTATIONS.to_vec()
    }

    fn required_patients(&self) -> Vec<Uuid> {
        parents_of(self.father, self.mother)
    }
}
