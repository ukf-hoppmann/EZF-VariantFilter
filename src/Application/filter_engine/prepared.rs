//! The data one filter run needs, built from a cached dataset for the declared needs only.
use super::{
    filter::{ Candidate, FilterContext, FilterNeeds },
    parents::{ ParentIndex, simple_variants_by_variant_id },
    projection::AnnotationProjection,
};
use crate::Domain::{ Dataset::SnvDataset, RawData::SimpleVariantRecord };
use std::collections::HashMap;
use uuid::Uuid;

pub struct PreparedDataset<'a> {
    dataset: &'a SnvDataset,
    index_uuid: Uuid,
    simple_variants: HashMap<Uuid, &'a SimpleVariantRecord>,
    projection: AnnotationProjection<'a>,
    parents: ParentIndex<'a>,
}

impl<'a> PreparedDataset<'a> {
    /// Prepares `dataset` for a run for the index patient `index_uuid`: the annotation names of
    /// `needs` for the index candidates and for the variants of the declared parents.
    pub fn new(dataset: &'a SnvDataset, index_uuid: Uuid, needs: &FilterNeeds) -> Self {
        let simple_variants = simple_variants_by_variant_id(dataset);
        let parents = ParentIndex::build_with(dataset, &simple_variants, needs.patients.iter().copied());
        let index_occurrences = index_occurrences(dataset, &index_uuid, &simple_variants);
        let projection = AnnotationProjection::build(
            &dataset.raw_data,
            needs.annotations.iter().map(String::as_str),
            index_occurrences.into_iter().chain(parents.occurrences())
        );
        Self { dataset, index_uuid, simple_variants, projection, parents }
    }

    pub fn context(&self) -> FilterContext<'_> {
        FilterContext {
            index_uuid: self.index_uuid,
            projection: &self.projection,
            parents: &self.parents,
        }
    }

    /// The first occurrence of every variant the index patient carries. Built one by one, so
    /// the first filter pass reads straight from the variant map.
    pub fn index_candidates(&self) -> impl Iterator<Item = Candidate<'_>> + '_ {
        self.dataset.variant_map.by_variant.iter().filter_map(move |(variant_id, patients)| {
            let occurrence_id = *patients.get(&self.index_uuid)?.first()?;
            let variant = *self.simple_variants.get(variant_id)?;
            Some(Candidate {
                occurrence_id,
                variant,
                row: self.projection.row(&occurrence_id),
                projection: &self.projection,
            })
        })
    }
}

fn index_occurrences(
    dataset: &SnvDataset,
    index_uuid: &Uuid,
    simple_variants: &HashMap<Uuid, &SimpleVariantRecord>
) -> Vec<Uuid> {
    dataset.variant_map.by_variant
        .iter()
        .filter(|(variant_id, _)| simple_variants.contains_key(variant_id))
        .filter_map(|(_, patients)| patients.get(index_uuid)?.first().copied())
        .collect()
}
