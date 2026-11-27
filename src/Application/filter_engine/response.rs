//! The response of a filter request, written from the cached dataset and the surviving
//! occurrence ids (R-CACHE-1).
//!
//! [`SurvivorsView`] borrows the records of the dataset that the surviving occurrences refer to
//! and serializes them with the shape of `SnvRawData` (same tables, same keys), without building
//! a trimmed copy or a JSON tree. Records shared by several occurrences (analysis, sequence,
//! sample, patient) are written once. A page of the result is the same view over a part of the
//! ids.
use crate::Domain::{
    Dataset::SnvDataset,
    RawData::{
        AnalysisRecord,
        AnalysisSpecificVariantRecord,
        AnnotationMapKey,
        AnnotationMapRecord,
        AnnotationRecord,
        PatientRecord,
        SampleRecord,
        SeqAnaMapKey,
        SeqAnaMapRecord,
        SequenceRecord,
        SimpleVariantRecord,
        VariantRecord,
    },
    SnvLookups,
    VariantFilterError,
};
use serde::{ Serialize, Serializer, ser::{ SerializeMap, SerializeStruct } };
use std::collections::BTreeMap;
use uuid::Uuid;
use crate::Application::table_view::TableSource;

/// The records the surviving occurrences refer to, borrowed from the dataset.
#[derive(Debug)]
pub struct SurvivorsView<'a> {
    patients: BTreeMap<Uuid, &'a PatientRecord>,
    samples: BTreeMap<Uuid, &'a SampleRecord>,
    sequences: BTreeMap<Uuid, &'a SequenceRecord>,
    seq_ana_maps: Vec<(&'a SeqAnaMapKey, &'a SeqAnaMapRecord)>,
    analyses: BTreeMap<Uuid, &'a AnalysisRecord>,
    variants: BTreeMap<Uuid, &'a VariantRecord>,
    simple_variants: BTreeMap<Uuid, &'a SimpleVariantRecord>,
    analysis_specific_variants: BTreeMap<Uuid, &'a AnalysisSpecificVariantRecord>,
    annotations: BTreeMap<Uuid, &'a AnnotationRecord>,
    annotation_maps: Vec<(&'a AnnotationMapKey, &'a AnnotationMapRecord)>,
}

impl<'a> SurvivorsView<'a> {
    /// Collects the records of `occurrence_ids` from `dataset`. An id that is not in the dataset
    /// is an error: the ids come from a filter run on the same dataset.
    pub fn new(
        dataset: &'a SnvDataset,
        lookups: &SnvLookups,
        occurrence_ids: &[Uuid]
    ) -> Result<Self, VariantFilterError> {
        let raw = &dataset.raw_data;
        let mut view = Self {
            patients: BTreeMap::new(),
            samples: BTreeMap::new(),
            sequences: BTreeMap::new(),
            seq_ana_maps: Vec::new(),
            analyses: BTreeMap::new(),
            variants: BTreeMap::new(),
            simple_variants: BTreeMap::new(),
            analysis_specific_variants: BTreeMap::new(),
            annotations: BTreeMap::new(),
            annotation_maps: Vec::new(),
        };

        for occurrence_id in occurrence_ids {
            let occurrence = raw.analysis_specific_variants.get(occurrence_id).ok_or_else(||
                VariantFilterError::ResponseSerializationFailed {
                    detail: format!("occurrence {occurrence_id} is not part of the cached dataset"),
                }
            )?;
            view.analysis_specific_variants.insert(*occurrence_id, occurrence);
            if let Some(variant) = raw.variants.get(&occurrence.variant_id) {
                view.variants.entry(occurrence.variant_id).or_insert(variant);
            }
            if
                let Some(simple_variant) = lookups
                    .simple_variant_id(&occurrence.variant_id)
                    .and_then(|simple_variant_id| raw.simple_variants.get(&simple_variant_id))
            {
                view.simple_variants.entry(simple_variant.id).or_insert(simple_variant);
            }
            if let Some(analysis) = raw.analyses.get(&occurrence.analysis_id) {
                view.analyses.entry(occurrence.analysis_id).or_insert(analysis);
            }
        }

        for (key, seq_ana_map) in &raw.seq_ana_maps {
            if !view.analyses.contains_key(&seq_ana_map.analysis_id) {
                continue;
            }
            view.seq_ana_maps.push((key, seq_ana_map));
            if let Some(sequence) = raw.sequences.get(&seq_ana_map.sequence_id) {
                view.sequences.entry(sequence.id).or_insert(sequence);
                if let Some(sample) = raw.samples.get(&sequence.sample_id) {
                    view.samples.entry(sample.id).or_insert(sample);
                    if let Some(patient) = raw.patients.get(&sample.patient_id) {
                        view.patients.entry(patient.id).or_insert(patient);
                    }
                }
            }
        }

        // The annotations of an occurrence are found through the occurrence index of the lookups,
        // so the work is proportional to the survivors and not to the whole annotation map.
        let unique_occurrences: Vec<Uuid> = view.analysis_specific_variants.keys().copied().collect();
        for occurrence_id in &unique_occurrences {
            for annotation_id in lookups.annotation_ids(occurrence_id) {
                let key = AnnotationMapKey {
                    annotation_id,
                    analysis_specific_variant_id: *occurrence_id,
                };
                let Some((key, annotation_map)) = raw.annotation_maps.get_key_value(&key) else {
                    continue;
                };
                view.annotation_maps.push((key, annotation_map));
                if let Some(annotation) = raw.annotations.get(&annotation_map.annotation_id) {
                    view.annotations.entry(annotation.id).or_insert(annotation);
                }
            }
        }
        Ok(view)
    }
}

/// Writes a list of key/record pairs as a JSON object.
struct Entries<'v, K, V>(&'v [(&'v K, &'v V)]);

impl<K: Serialize, V: Serialize> Serialize for Entries<'_, K, V> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

impl Serialize for SurvivorsView<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut raw = serializer.serialize_struct("SnvRawData", 10)?;
        raw.serialize_field("patients", &self.patients)?;
        raw.serialize_field("samples", &self.samples)?;
        raw.serialize_field("sequences", &self.sequences)?;
        raw.serialize_field("seq_ana_maps", &Entries(&self.seq_ana_maps))?;
        raw.serialize_field("analyses", &self.analyses)?;
        raw.serialize_field("variants", &self.variants)?;
        raw.serialize_field("simple_variants", &self.simple_variants)?;
        raw.serialize_field("analysis_specific_variants", &self.analysis_specific_variants)?;
        raw.serialize_field("annotations", &self.annotations)?;
        raw.serialize_field("annotation_maps", &Entries(&self.annotation_maps))?;
        raw.end()
    }
}

/// The response of `POST /filterSnvData`: the number of surviving variants and their records
/// (same fields as `Domain::SnvFilter::FilterResultResponse`).
#[derive(Debug, Serialize)]
pub struct FilterResponseView<'a> {
    /// Where the answer comes from: `filtered` after a filter run, `loaded` after the reset.
    pub source: TableSource,
    pub kept_variant_count: usize,
    pub raw_data: SurvivorsView<'a>,
}

impl<'a> FilterResponseView<'a> {
    pub fn new(
        dataset: &'a SnvDataset,
        lookups: &SnvLookups,
        source: TableSource,
        occurrence_ids: &[Uuid]
    ) -> Result<Self, VariantFilterError> {
        Ok(Self {
            source,
            kept_variant_count: occurrence_ids.len(),
            raw_data: SurvivorsView::new(dataset, lookups, occurrence_ids)?,
        })
    }
}
