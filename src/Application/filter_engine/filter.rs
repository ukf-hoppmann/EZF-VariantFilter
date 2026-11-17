//! The filter traits and the types they work on.
//!
//! Every filter of the engine implements [`IFilter`]. A filter either decides one candidate on
//! its own ([`VariantFilter`]) or needs the whole candidate set ([`SetFilter`], today only
//! COMP_HET). `FilterMain` (`runner.rs`) bundles consecutive per-variant filters into one pass.
//! All traits are `Send + Sync` and hold no shared mutable state, so the per-variant pass can
//! later run on several threads.
use super::annotation_access::{
    annotation_integer,
    extract_genes,
    extract_zygosity,
    sequence_ontology_terms,
};
use crate::Domain::{
    Annotation::{ AnnotationValuesByName, Zygosity },
    Moi::SnvKey,
    RawData::SimpleVariantRecord,
};
use std::collections::HashMap;
use uuid::Uuid;

/// Complexity values of the built-in filters. Only their order matters: cheap filters run first
/// and shrink the set before the expensive ones. MOI stays after every simple and custom filter
/// because the evaluation order of the filter contract requires it.
pub mod complexity {
    pub const READ_DEPTH: u32 = 10;
    pub const PANEL_GENES: u32 = 20;
    pub const LOOKUP_GENES: u32 = 20;
    pub const IMPACT: u32 = 30;
    pub const CUSTOM_COLUMN: u32 = 40;
    pub const MOI: u32 = 100;
}

/// A light view of one index variant: the occurrence, its variant, and its annotations. Derived
/// values are computed on demand.
#[derive(Debug, Clone, Copy)]
pub struct Candidate<'a> {
    pub occurrence_id: Uuid,
    pub variant: &'a SimpleVariantRecord,
    pub annotations: &'a AnnotationValuesByName,
}

impl<'a> Candidate<'a> {
    pub fn genes(&self) -> Vec<String> {
        extract_genes(self.annotations)
    }

    pub fn zygosity(&self) -> Option<Zygosity> {
        extract_zygosity(self.annotations)
    }

    pub fn key(&self) -> SnvKey<'a> {
        SnvKey::from_variant(self.variant)
    }

    pub fn integer(&self, name: &str) -> Option<i64> {
        annotation_integer(self.annotations, name)
    }

    pub fn sequence_ontology_terms(&self) -> impl Iterator<Item = &'a str> {
        sequence_ontology_terms(self.annotations)
    }
}

/// Read-only data shared by all filters of one run.
#[derive(Debug, Clone, Copy)]
pub struct FilterContext<'a> {
    pub index_uuid: Uuid,
    pub annotations_by_occurrence: &'a HashMap<Uuid, AnnotationValuesByName>,
    /// `patient_id -> SnvKey -> representative occurrence_id`.
    pub patient_snv_index: &'a HashMap<Uuid, HashMap<SnvKey<'a>, Uuid>>,
}

/// Decides one candidate on its own.
pub trait VariantFilter: Send + Sync {
    fn keep(&self, ctx: &FilterContext<'_>, candidate: &Candidate<'_>) -> bool;
}

/// Needs the whole candidate set (for example pairs of variants in the same gene).
pub trait SetFilter: Send + Sync {
    fn apply<'a>(&self, ctx: &FilterContext<'a>, set: Vec<Candidate<'a>>) -> Vec<Candidate<'a>>;
}

/// How a filter is evaluated.
pub enum Evaluation<'f> {
    PerVariant(&'f dyn VariantFilter),
    WholeSet(&'f dyn SetFilter),
}

/// What every filter of the engine implements.
pub trait IFilter: Send + Sync {
    /// Low = cheap, runs first. Equal values keep the order of the list.
    fn complexity(&self) -> u32;
    fn evaluation(&self) -> Evaluation<'_>;
}
