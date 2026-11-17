use crate::{
    Domain::{
        Annotation::AnnotationValuesByName,
        Moi::{ self, FamilyEvidence, MoiOptions, SnvKey, ZygosityCall, classify_presence },
    },
    Domain::SnvFilter::ComplexFilterParameter,
};
use super::{
    annotation_access::extract_zygosity,
    filter::{ Candidate, Evaluation, FilterContext, IFilter, SetFilter, VariantFilter, complexity },
};
use std::collections::{ BTreeSet, HashMap };
use uuid::Uuid;

/// One index variant surviving simple+custom reduction, ready for MOI evaluation.
pub(super) struct ReducedVariant<'a> {
    pub(super) occurrence_id: Uuid,
    pub(super) key: SnvKey<'a>,
    pub(super) zygosity: ZygosityCall,
    pub(super) genes: Vec<String>,
}

/// Applies the `stringent` gene-MOI gate to a DOM/REC candidate's own genes: without
/// `stringent`, always passes through `outcome.is_some()`. With `stringent`, every one of the
/// candidate's genes must have known gene-MOI evidence (`Moi::gene_moi_status` != `NotKnown`);
/// a candidate with no gene annotation at all is rejected under `stringent` (nothing is known
/// about a gene that cannot even be named).
fn passes_gene_moi_gate(
    genes: &[String],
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

/// A patient with no matching occurrence is wild type per the contract ("the data model stores
/// variants, not wild types"). A matching occurrence whose zygosity cannot be read is
/// indeterminate, not wild type.
fn parent_zygosity_call(
    patient_snv_index: &HashMap<Uuid, HashMap<SnvKey<'_>, Uuid>>,
    annotations_by_occurrence: &HashMap<Uuid, AnnotationValuesByName>,
    parent_id: Uuid,
    key: &SnvKey<'_>
) -> ZygosityCall {
    let Some(&occurrence_id) = patient_snv_index
        .get(&parent_id)
        .and_then(|index| index.get(key)) else {
        return ZygosityCall::Wt;
    };
    match annotations_by_occurrence.get(&occurrence_id).and_then(extract_zygosity) {
        Some(zygosity) => classify_presence(Some(zygosity)),
        None => ZygosityCall::Indeterminate,
    }
}

struct Family<'a> {
    father: Option<Uuid>,
    mother: Option<Uuid>,
    stringent: bool,
    options: &'a MoiOptions,
}

/// COMP_HET: pairs of distinct heterozygous candidates within the same gene are evaluated
/// together; both occurrences of a matching pair are kept.
fn evaluate_comp_het(
    reduced: &[ReducedVariant<'_>],
    family: &Family,
    zygosity_of: &impl Fn(Uuid, &SnvKey<'_>) -> ZygosityCall
) -> BTreeSet<Uuid> {
    let mut by_gene: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, candidate) in reduced.iter().enumerate() {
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
                let a = &reduced[first];
                let b = &reduced[second];
                if a.key == b.key {
                    continue;
                }
                let outcome = comp_het_pair_outcome(&a.key, &b.key, family, zygosity_of);
                if Moi::apply_gene_moi_gate(outcome, gene, family.stringent).is_some() {
                    kept.insert(a.occurrence_id);
                    kept.insert(b.occurrence_id);
                }
            }
        }
    }
    kept
}

fn comp_het_pair_outcome(
    a: &SnvKey<'_>,
    b: &SnvKey<'_>,
    family: &Family,
    zygosity_of: &impl Fn(Uuid, &SnvKey<'_>) -> ZygosityCall
) -> Option<Moi::MoiOutcome> {
    match (family.father, family.mother) {
        (None, None) => Some(Moi::comp_het_index_only_outcome()),
        (Some(parent_id), None) | (None, Some(parent_id)) =>
            Moi::comp_het_duo_outcome(zygosity_of(parent_id, a), zygosity_of(parent_id, b), family.options),
        (Some(father_id), Some(mother_id)) => {
            let component_a = (zygosity_of(father_id, a), zygosity_of(mother_id, a));
            let component_b = (zygosity_of(father_id, b), zygosity_of(mother_id, b));
            Moi::comp_het_trio_outcome(component_a, component_b, family.options).filter(|_| {
                Moi::comp_het_disease_known_satisfied(component_a, component_b, family.options)
            })
        }
    }
}

fn zygosity_call_of(candidate: &Candidate<'_>) -> ZygosityCall {
    match candidate.zygosity() {
        Some(zygosity) => classify_presence(Some(zygosity)),
        None => ZygosityCall::Indeterminate,
    }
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
        let zygosity_of = |parent_id: Uuid| {
            parent_zygosity_call(
                ctx.patient_snv_index,
                ctx.annotations_by_occurrence,
                parent_id,
                &key
            )
        };
        let evidence = FamilyEvidence {
            index: zygosity_call_of(candidate),
            father: self.father.map(|parent_id| zygosity_of(parent_id)),
            mother: self.mother.map(|parent_id| zygosity_of(parent_id)),
        };
        let outcome = (self.outcome_of)(&evidence, &self.options);
        passes_gene_moi_gate(&candidate.genes(), outcome, self.stringent)
    }
}

impl IFilter for MoiVariantFilter {
    fn complexity(&self) -> u32 {
        complexity::MOI
    }

    fn evaluation(&self) -> Evaluation<'_> {
        Evaluation::PerVariant(self)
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
        let reduced: Vec<ReducedVariant> = set
            .iter()
            .map(|candidate| ReducedVariant {
                occurrence_id: candidate.occurrence_id,
                key: candidate.key(),
                zygosity: zygosity_call_of(candidate),
                genes: candidate.genes(),
            })
            .collect();
        let zygosity_of = |parent_id: Uuid, key: &SnvKey<'_>| {
            parent_zygosity_call(ctx.patient_snv_index, ctx.annotations_by_occurrence, parent_id, key)
        };
        let family = Family {
            father: self.father,
            mother: self.mother,
            stringent: self.stringent,
            options: &self.options,
        };
        let kept = evaluate_comp_het(&reduced, &family, &zygosity_of);
        set.retain(|candidate| kept.contains(&candidate.occurrence_id));
        set
    }
}

impl IFilter for CompHetFilter {
    fn complexity(&self) -> u32 {
        complexity::MOI
    }

    fn evaluation(&self) -> Evaluation<'_> {
        Evaluation::WholeSet(self)
    }
}

pub(super) fn moi_options(params: &ComplexFilterParameter) -> MoiOptions {
    MoiOptions {
        check_for_denovo: params.check_for_denovo,
        paternal_disease_known: params.paternal_disease_known,
        maternal_disease_known: params.maternal_disease_known,
    }
}
