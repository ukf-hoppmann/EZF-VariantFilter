//! The filter traits and the types they work on.
//!
//! Every filter of the engine implements [`IFilter`]. A filter either decides one candidate on
//! its own ([`VariantFilter`]) or needs the whole candidate set ([`SetFilter`], today only
//! COMP_HET). `FilterMain` (`runner.rs`) bundles consecutive per-variant filters into one pass.
//! All traits are `Send + Sync` and hold no shared mutable state, so the per-variant pass can
//! run on several threads (`FilterTuning::threads`).
//!
//! A filter declares which annotation names and which patients (parents) it reads
//! ([`IFilter::required_annotations`], [`IFilter::required_patients`]); only these are prepared
//! for a run ([`FilterNeeds`]).
use super::{ parents::ParentIndex, projection::{ AnnotationProjection, ProjectedValue } };
use crate::Domain::{
    Annotation::{ TypedValueRef, Zygosity },
    Moi::{ ZygosityCall, classify_presence },
    RawData::SimpleVariantRecord,
    SnvClass,
};
use std::collections::BTreeSet;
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

/// A light view of one index variant: the occurrence, its variant, and its projected annotation
/// values. Derived values are computed on demand. Only the annotation names the active filters
/// declared are available; any other name gives no values.
#[derive(Debug, Clone, Copy)]
pub struct Candidate<'a> {
    pub occurrence_id: Uuid,
    pub variant: &'a SimpleVariantRecord,
    pub(super) class: SnvClass,
    pub(super) row: &'a [ProjectedValue<'a>],
    pub(super) projection: &'a AnnotationProjection<'a>,
}

impl<'a> Candidate<'a> {
    /// The projected values of `name`, ordered by annotation id.
    pub fn values(&self, name: &str) -> &'a [ProjectedValue<'a>] {
        self.projection.values_in(self.row, name)
    }

    pub fn genes(&self) -> impl Iterator<Item = &'a str> {
        self.values("hugo_symbol")
            .iter()
            .filter_map(|value| match value.typed {
                Some(TypedValueRef::Text(gene)) => Some(gene),
                _ => None,
            })
    }

    /// The zygosity of the first value; `None` when there is none or it cannot be interpreted.
    pub fn zygosity(&self) -> Option<Zygosity> {
        match self.values("zygosity").first()?.typed {
            Some(TypedValueRef::Zygosity(zygosity)) => Some(zygosity),
            _ => None,
        }
    }

    /// The identity of the SNV across patients (chromosome, position, alleles).
    pub fn key(&self) -> SnvClass {
        self.class
    }

    /// The integer of the first value of `name`.
    pub fn integer(&self, name: &str) -> Option<i64> {
        match self.values(name).first()?.typed {
            Some(TypedValueRef::Integer(number)) => Some(number),
            _ => None,
        }
    }

    pub fn sequence_ontology_terms(&self) -> impl Iterator<Item = &'a str> {
        self.values("sequence_ontology")
            .iter()
            .filter_map(|value| match value.typed {
                Some(TypedValueRef::Text(term)) => Some(term),
                _ => None,
            })
    }
}

/// Read-only data shared by all filters of one run.
#[derive(Debug, Clone, Copy)]
pub struct FilterContext<'a> {
    pub index_uuid: Uuid,
    pub projection: &'a AnnotationProjection<'a>,
    pub parents: &'a ParentIndex<'a>,
}

impl FilterContext<'_> {
    /// The zygosity of `key` in the declared parent `parent_id`. A parent without a matching
    /// occurrence is wild type ("the data model stores variants, not wild types"); a matching
    /// occurrence whose zygosity cannot be read is indeterminate, not wild type.
    pub fn parent_zygosity(&self, parent_id: Uuid, key: SnvClass) -> ZygosityCall {
        let Some(occurrence_id) = self.parents.occurrence(&parent_id, key) else {
            return ZygosityCall::Wt;
        };
        let zygosity = self.projection
            .values(&occurrence_id, "zygosity")
            .first()
            .and_then(|value| match value.typed {
                Some(TypedValueRef::Zygosity(zygosity)) => Some(zygosity),
                _ => None,
            });
        match zygosity {
            Some(zygosity) => classify_presence(Some(zygosity)),
            None => ZygosityCall::Indeterminate,
        }
    }
}

/// What the filters of one run read: annotation names and patients (parents).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilterNeeds {
    pub annotations: BTreeSet<String>,
    pub patients: BTreeSet<Uuid>,
}

impl FilterNeeds {
    pub fn add(&mut self, filter: &dyn IFilter) {
        self.annotations.extend(filter.required_annotations().into_iter().map(str::to_owned));
        self.patients.extend(filter.required_patients());
    }

    pub fn of<'f>(filters: impl IntoIterator<Item = &'f dyn IFilter>) -> Self {
        let mut needs = Self::default();
        for filter in filters {
            needs.add(filter);
        }
        needs
    }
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

    /// The annotation names the filter reads from a candidate (or from a parent's occurrence).
    fn required_annotations(&self) -> Vec<&str>;

    /// The patients (parents) whose variants the filter compares the index with.
    fn required_patients(&self) -> Vec<Uuid> {
        Vec::new()
    }
}
