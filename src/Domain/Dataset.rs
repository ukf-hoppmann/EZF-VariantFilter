use crate::Domain::{ Error::SnvModelError, RawData::SnvRawData };
use serde::{ Deserialize, Serialize };
use std::collections::{ BTreeSet, HashMap };
use uuid::Uuid;

/// Filter index `variant_id -> patient_id -> [analysis_specific_variant_id]`.
///
/// It holds IDs only, no copied records; every occurrence ID resolves against
/// `SnvRawData::analysis_specific_variants`, which keeps the analysis, tool, and variant IDs.
/// An analysis belongs to exactly one patient (`SnvDataset::try_from_raw_data` rejects the
/// data otherwise), and one variant may have occurrences from several analyses and callers;
/// the occurrence lists are sorted and free of duplicates. The map can always be rebuilt from the raw data.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariantMap {
    pub by_variant: HashMap<Uuid, HashMap<Uuid, Vec<Uuid>>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnvDataset {
    pub raw_data: SnvRawData,
    pub variant_map: VariantMap,
}

impl SnvDataset {
    /// Validates the raw data and builds the variant map from it. Returns the complete pair or
    /// an error, never a partly built dataset. Every occurrence's analysis must resolve to a
    /// patient through `seq_ana_maps -> sequences -> samples`, and no analysis in the data may
    /// belong to more than one patient (`AnalysisSharedByPatients`, checked on the loaded data
    /// only; the smallest offending analysis id is reported).
    pub fn try_from_raw_data(raw_data: SnvRawData) -> Result<Self, SnvModelError> {
        raw_data.validate()?;

        let mut patients_by_analysis: HashMap<Uuid, BTreeSet<Uuid>> = HashMap::new();
        for mapping in raw_data.seq_ana_maps.values() {
            let sequence = &raw_data.sequences[&mapping.sequence_id];
            let sample = &raw_data.samples[&sequence.sample_id];
            patients_by_analysis.entry(mapping.analysis_id).or_default().insert(sample.patient_id);
        }

        let shared = patients_by_analysis
            .iter()
            .filter(|(_, patients)| patients.len() > 1)
            .min_by_key(|(analysis_id, _)| **analysis_id);
        if let Some((analysis_id, patients)) = shared {
            return Err(SnvModelError::AnalysisSharedByPatients {
                analysis_id: *analysis_id,
                patient_ids: patients.iter().copied().collect(),
            });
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
}
