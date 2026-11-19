//! The data one filter run needs, built from a cached dataset for the declared needs only.
//!
//! The structures that depend on the dataset alone come from the lookups built at load time
//! (`Domain::SnvLookups`, R-CACHE-4). What is built here depends on the filter: the annotation
//! projection for the declared names and the occurrences the filters look at.
use super::{
    filter::{ Candidate, FilterContext, FilterNeeds },
    parents::ParentIndex,
    projection::AnnotationProjection,
};
use crate::Domain::{ Dataset::SnvDataset, SnvLookups };
use uuid::Uuid;

pub struct PreparedDataset<'a> {
    dataset: &'a SnvDataset,
    lookups: &'a SnvLookups,
    index_uuid: Uuid,
    projection: AnnotationProjection<'a>,
    parents: ParentIndex<'a>,
}

impl<'a> PreparedDataset<'a> {
    /// Prepares `dataset` for a run for the index patient `index_uuid`: the annotation names of
    /// `needs` for the index candidates and for the variants of the declared parents.
    pub fn new(
        dataset: &'a SnvDataset,
        lookups: &'a SnvLookups,
        index_uuid: Uuid,
        needs: &FilterNeeds
    ) -> Self {
        let parents = ParentIndex::new(lookups, needs.patients.iter().copied());
        let index_occurrences = lookups
            .carried_by(&index_uuid)
            .iter()
            .map(|(_, occurrence_id)| *occurrence_id);
        let projection = AnnotationProjection::build(
            &dataset.raw_data,
            lookups,
            needs.annotations.iter().map(String::as_str),
            index_occurrences.chain(parents.occurrences())
        );
        Self { dataset, lookups, index_uuid, projection, parents }
    }

    pub fn context(&self) -> FilterContext<'_> {
        FilterContext {
            index_uuid: self.index_uuid,
            projection: &self.projection,
            parents: &self.parents,
        }
    }

    /// The first occurrence of every variant the index patient carries. Built one by one, so
    /// the first filter pass reads straight from the lookups.
    pub fn index_candidates(&self) -> impl Iterator<Item = Candidate<'_>> + '_ {
        self.lookups.carried_by(&self.index_uuid).iter().filter_map(move |(variant_id, occurrence_id)| {
            let simple_variant_id = self.lookups.simple_variant_id(variant_id)?;
            let variant = self.dataset.raw_data.simple_variants.get(&simple_variant_id)?;
            Some(Candidate {
                occurrence_id: *occurrence_id,
                variant,
                class: self.lookups.class_of(variant_id)?,
                row: self.projection.row(occurrence_id),
                projection: &self.projection,
            })
        })
    }
}
