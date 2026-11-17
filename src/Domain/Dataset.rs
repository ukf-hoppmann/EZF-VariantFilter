use crate::Domain::{ Error::SnvModelError, RawData::SnvRawData };
use serde::{ Deserialize, Serialize };
use std::collections::{ BTreeSet, HashMap };
use uuid::Uuid;

/// Filter index `variant_id -> patient_id -> [analysis_specific_variant_id]`.
///
/// It holds IDs only, no copied records; every occurrence ID resolves against
/// `SnvRawData::analysis_specific_variants`, which keeps the analysis, tool, and variant IDs.
/// One analysis may belong to several patients (through its sequences), and one variant may
/// have occurrences from several analyses and callers; the occurrence lists are sorted and
/// free of duplicates. The map can always be rebuilt from the raw data.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariantMap {
    pub by_variant: HashMap<Uuid, HashMap<Uuid, Vec<Uuid>>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerializedFootprint {
    pub raw_data_bytes: usize,
    pub variant_map_bytes: usize,
    pub combined_bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnvDataset {
    pub raw_data: SnvRawData,
    pub variant_map: VariantMap,
}

impl SnvDataset {
    /// Validates the raw data and builds the variant map from it. Returns the complete pair or
    /// an error, never a partly built dataset. Every occurrence's analysis must resolve to at
    /// least one patient through `seq_ana_maps -> sequences -> samples`.
    pub fn try_from_raw_data(raw_data: SnvRawData) -> Result<Self, SnvModelError> {
        raw_data.validate()?;

        let mut patients_by_analysis: HashMap<Uuid, BTreeSet<Uuid>> = HashMap::new();
        for mapping in raw_data.seq_ana_maps.values() {
            let sequence = &raw_data.sequences[&mapping.sequence_id];
            let sample = &raw_data.samples[&sequence.sample_id];
            patients_by_analysis.entry(mapping.analysis_id).or_default().insert(sample.patient_id);
        }

        let mut variant_map = VariantMap::default();
        for occurrence in raw_data.analysis_specific_variants.values() {
            let patient_ids = patients_by_analysis
                .get(&occurrence.analysis_id)
                .ok_or(SnvModelError::AnalysisWithoutPatient {
                    analysis_id: occurrence.analysis_id,
                })?;
            for patient_id in patient_ids {
                variant_map.by_variant
                    .entry(occurrence.variant_id)
                    .or_default()
                    .entry(*patient_id)
                    .or_default()
                    .push(occurrence.id);
            }
        }
        for patients in variant_map.by_variant.values_mut() {
            for occurrences in patients.values_mut() {
                occurrences.sort_unstable();
                occurrences.dedup();
            }
        }

        Ok(Self {
            raw_data,
            variant_map,
        })
    }

    pub fn serialized_footprint(&self) -> Result<SerializedFootprint, serde_json::Error> {
        let raw_data_bytes = serde_json::to_vec(&self.raw_data)?.len();
        let variant_map_bytes = serde_json::to_vec(&self.variant_map)?.len();
        let combined_bytes = serde_json::to_vec(self)?.len();
        Ok(SerializedFootprint {
            raw_data_bytes,
            variant_map_bytes,
            combined_bytes,
        })
    }
}
