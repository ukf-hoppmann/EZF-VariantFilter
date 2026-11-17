//! The lookup data one filter run needs, built from a cached dataset.
use super::filter::{ Candidate, FilterContext };
use crate::Domain::{
    Annotation::AnnotationValuesByName,
    Dataset::SnvDataset,
    Moi::SnvKey,
    RawData::SimpleVariantRecord,
};
use std::collections::HashMap;
use uuid::Uuid;

pub struct PreparedDataset<'a> {
    dataset: &'a SnvDataset,
    simple_variant_by_variant_id: HashMap<Uuid, &'a SimpleVariantRecord>,
    annotations_by_occurrence: HashMap<Uuid, AnnotationValuesByName>,
    patient_snv_index: HashMap<Uuid, HashMap<SnvKey<'a>, Uuid>>,
    no_annotations: AnnotationValuesByName,
}

impl<'a> PreparedDataset<'a> {
    pub fn new(dataset: &'a SnvDataset) -> Self {
        let simple_variant_by_variant_id: HashMap<Uuid, &SimpleVariantRecord> = dataset.raw_data.simple_variants
            .values()
            .map(|simple_variant| (simple_variant.variant_id, simple_variant))
            .collect();
        let annotations_by_occurrence = dataset.raw_data.annotations_by_occurrence();
        let patient_snv_index = build_patient_snv_index(dataset, &simple_variant_by_variant_id);
        Self {
            dataset,
            simple_variant_by_variant_id,
            annotations_by_occurrence,
            patient_snv_index,
            no_annotations: AnnotationValuesByName::new(),
        }
    }

    pub fn context(&self, index_uuid: Uuid) -> FilterContext<'_> {
        FilterContext {
            index_uuid,
            annotations_by_occurrence: &self.annotations_by_occurrence,
            patient_snv_index: &self.patient_snv_index,
        }
    }

    /// The first occurrence of every variant the index patient carries. Built one by one, so
    /// the first filter pass reads straight from the variant map.
    pub fn index_candidates<'s>(
        &'s self,
        index_uuid: &'s Uuid
    ) -> impl Iterator<Item = Candidate<'s>> + 's {
        self.dataset.variant_map.by_variant.iter().filter_map(move |(variant_id, patients)| {
            let occurrence_id = *patients.get(index_uuid)?.first()?;
            let variant = *self.simple_variant_by_variant_id.get(variant_id)?;
            let annotations = self.annotations_by_occurrence
                .get(&occurrence_id)
                .unwrap_or(&self.no_annotations);
            Some(Candidate { occurrence_id, variant, annotations })
        })
    }
}

/// `patient_id -> SnvKey -> representative occurrence_id`, built once so every parent zygosity
/// lookup is O(1) instead of rescanning the cache.
fn build_patient_snv_index<'a>(
    dataset: &'a SnvDataset,
    simple_variant_by_variant_id: &HashMap<Uuid, &'a SimpleVariantRecord>
) -> HashMap<Uuid, HashMap<SnvKey<'a>, Uuid>> {
    let mut index: HashMap<Uuid, HashMap<SnvKey<'a>, Uuid>> = HashMap::new();
    for (variant_id, patients) in &dataset.variant_map.by_variant {
        let Some(&simple_variant) = simple_variant_by_variant_id.get(variant_id) else {
            continue;
        };
        let key = SnvKey::from_variant(simple_variant);
        for (patient_id, occurrences) in patients {
            if let Some(&occurrence_id) = occurrences.first() {
                index.entry(*patient_id).or_default().insert(key, occurrence_id);
            }
        }
    }
    index
}
