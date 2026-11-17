//! Genotype building blocks: the three states a person can have for a variant, the
//! topologies (which parents are selected) and the small datasets built from them.

use crate::common::FixtureBuilder;
use uuid::Uuid;
use VariantFilter::Domain::{ Chromosome, SnvDataset };

/// Zygosity of one person for one variant. `Wt` means "variant not present" (the data model
/// stores variants, not wild types).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Z {
    Wt,
    Het,
    Hom,
}

impl Z {
    pub const ALL: [Z; 3] = [Z::Het, Z::Hom, Z::Wt];

    pub fn label(self) -> &'static str {
        match self {
            Z::Wt => "-",
            Z::Het => "het",
            Z::Hom => "hom",
        }
    }

    fn annotation(self) -> Option<&'static str> {
        match self {
            Z::Wt => None,
            Z::Het => Some("het"),
            Z::Hom => Some("hom"),
        }
    }

    pub fn carries(self) -> bool {
        self != Z::Wt
    }
}

/// Which parents are selected in the filter settings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Topology {
    Index,
    DuoFather,
    DuoMother,
    Trio,
}

impl Topology {
    pub const ALL: [Topology; 4] = [
        Topology::Index,
        Topology::DuoFather,
        Topology::DuoMother,
        Topology::Trio,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Topology::Index => "index-only",
            Topology::DuoFather => "duo-father",
            Topology::DuoMother => "duo-mother",
            Topology::Trio => "trio",
        }
    }

    pub fn has_father(self) -> bool {
        matches!(self, Topology::DuoFather | Topology::Trio)
    }

    pub fn has_mother(self) -> bool {
        matches!(self, Topology::DuoMother | Topology::Trio)
    }
}

/// The patient ids of one built dataset.
#[derive(Clone, Copy)]
pub struct Family {
    pub index: Uuid,
    pub father: Uuid,
    pub mother: Uuid,
}

const GENE: &str = "GENE1";

/// One variant, carried by index/father/mother as given. `None` if nobody carries it (then the
/// variant does not exist in the data).
pub fn build_single(index: Z, father: Z, mother: Z) -> Option<(SnvDataset, Family)> {
    if ![index, father, mother].iter().any(|z| z.carries()) {
        return None;
    }
    let mut builder = FixtureBuilder::default();
    let (index_id, index_analysis) = builder.add_patient_with_analysis();
    let (father_id, father_analysis) = builder.add_patient_with_analysis();
    let (mother_id, mother_analysis) = builder.add_patient_with_analysis();
    let variant = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    for (zygosity, analysis) in [
        (index, index_analysis),
        (father, father_analysis),
        (mother, mother_analysis),
    ] {
        if let Some(annotation) = zygosity.annotation() {
            builder.add_occurrence(variant, analysis, annotation, &[("hugo_symbol", GENE)]);
        }
    }
    Some((builder.build(), Family { index: index_id, father: father_id, mother: mother_id }))
}

/// Two different variants in the same gene, both heterozygous in the index. Each component is
/// `(father, mother)`.
pub fn build_pair(a: (Z, Z), b: (Z, Z)) -> (SnvDataset, Family) {
    let mut builder = FixtureBuilder::default();
    let (index_id, index_analysis) = builder.add_patient_with_analysis();
    let (father_id, father_analysis) = builder.add_patient_with_analysis();
    let (mother_id, mother_analysis) = builder.add_patient_with_analysis();
    let variant_a = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    let variant_b = builder.add_variant(Chromosome::Seven, 200, "C", "T");
    for (variant, (father, mother)) in [(variant_a, a), (variant_b, b)] {
        builder.add_occurrence(variant, index_analysis, "het", &[("hugo_symbol", GENE)]);
        if let Some(annotation) = father.annotation() {
            builder.add_occurrence(variant, father_analysis, annotation, &[]);
        }
        if let Some(annotation) = mother.annotation() {
            builder.add_occurrence(variant, mother_analysis, annotation, &[]);
        }
    }
    (builder.build(), Family { index: index_id, father: father_id, mother: mother_id })
}
